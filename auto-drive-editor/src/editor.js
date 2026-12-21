import {
  ENQUEUE_URL,
  CANCEL_URL,
  BUILTIN_CODE,
  HOST_FUNCTIONS,
} from "./api.js";
import { accessToken, SIGN_IN_URL } from "./auth.js";

class EditorConsole {
  constructor(model, editorTabs, editor) {
    Module._cyth_wasm_set_result_callback(
      Module.addFunction(this.upload.bind(this), "viiii")
    );

    this.model = model;
    this.editor = editor;
    this.editorTabs = editorTabs;
    this.stderr = "";
    this.running = false;
    this.abortController = undefined;
    this.runUuid = undefined;

    this.consoleDragger = document.getElementById("dragger");
    this.consoleLeftPanel = document.getElementById("editor-wrapper");
    this.consoleRightPanel = document.getElementById("console");
    this.consoleTopbar = document.getElementById("console-topbar-left");
    this.consoleStatus = document.getElementById("console-status");
    this.consoleCanvas = document.getElementById("console-canvas");
    this.consoleOutput = document.getElementById("console-output");
    this.consoleButton = document.getElementById("console-action");
    this.consoleButtonText = document.getElementById("console-action-text");
    this.consoleButtonStartIcon = document.getElementById(
      "console-action-start-icon"
    );
    this.consoleButtonStopIcon = document.getElementById(
      "console-action-stop-icon"
    );

    this.consoleTopbar.style.visibility = "visible";
    this.consoleTopbar.style.opacity = "1";

    this.consoleButton.onclick = (event) => this.onClick(event);
    this.draggingDelta = 0;

    this.consoleDragger.addEventListener("pointerdown", (event) => {
      this.draggingDelta = event.clientX - event.target.offsetLeft;
      this.consoleDragger.setPointerCapture(event.pointerId);
    });

    this.consoleDragger.addEventListener("pointermove", (event) => {
      if (!this.consoleDragger.hasPointerCapture(event.pointerId))
        return;

      const leftRatio = (event.clientX - this.draggingDelta) / document.body.clientWidth * 100;
      const rightRatio = (event.clientX - this.draggingDelta + this.consoleDragger.clientWidth) / document.body.clientWidth * 100;

      if (leftRatio < 10 || rightRatio > 90)
        return;

      this.consoleLeftPanel.style.width = leftRatio + "%";
      this.consoleRightPanel.style.width = (100 - rightRatio) + "%";
    });

    this.consoleDragger.addEventListener("pointerup", () => {
      this.consoleDragger.releasePointerCapture(event.pointerId);
    });
  }

  upload(size, data, sourceMapSize, sourceMap) {
    this.clear();

    if (!size) {
      this.error("Internal compiler error:\n\n" + this.stderr);
      this.stderr = "";

      return;
    }

    const bytecode = Module.HEAPU8.slice(data, data + size);
    WebAssembly.compile(bytecode).then(); 

    Module._free(data);
    Module._free(sourceMap);

    this.running = true;

    this.consoleButtonText.innerText = "Stop";
    this.consoleButtonStopIcon.style.display = "";
    this.consoleButtonStartIcon.style.display = "none";

    this.executionStartTime = performance.now();
    this.executionTime = 0;

    if (this.abortController) {
      this.abortController.abort();
    }

    const controller = new AbortController();
    this.abortController = controller;
    this.runUuid = undefined;

    this.setStatus("Uploading...");
    this.enqueueAndStream(bytecode, controller);
  }

  async enqueueAndStream(bytecode, controller) {
    const formData = new FormData();
    formData.append("file", new Blob([bytecode], { type: "application/wasm" }), "upload.wasm");
    formData.append("args", "");

    try {
      const token = await accessToken();
      if (!token) {
        this.print(
          `<span style='color:red'>error: </span>Sign in on <a href='${SIGN_IN_URL}' target='_blank' rel='noopener noreferrer'>AutoDrive</a> before running a script.\n`
        );
        return;
      }

      const response = await fetch(ENQUEUE_URL, {
        method: "POST",
        headers: { Authorization: `Bearer ${token}` },
        body: formData,
        signal: controller.signal,
      });

      if (!response.ok) {
        const body = (await response.text().catch(() => "")).trim();
        const status = `${response.status}${response.statusText ? ` ${response.statusText}` : ""}`;
        this.error(`Server returned HTTP ${status}${body ? `\n${body}` : ""}`);
        return;
      }

      if (!response.body) {
        this.error("Server returned an empty response stream.");
        return;
      }

      this.onStart();

      const reader = response.body.pipeThrough(new TextDecoderStream()).getReader();
      let buffer = "";
      while (true) {
        const { done, value } = await reader.read();
        if (value) {
          buffer += value.replaceAll("\r\n", "\n");
          const frames = buffer.split("\n\n");
          buffer = frames.pop();
          for (const frame of frames) {
            this.handleSseFrame(frame);
          }
        }
        if (done) {
          break;
        }
      }
      if (buffer.trim()) {
        this.handleSseFrame(buffer);
      }
    } catch (error) {
      if (error?.name !== "AbortError") {
        this.error(`Connection error: ${error?.message ?? error}`);
      }
    } finally {
      if (this.abortController === controller) {
        this.stop(false);
      }
    }
  }

  static escapeHtml(text) {
    return String(text ?? "")
      .replaceAll("&", "&amp;")
      .replaceAll("<", "&lt;")
      .replaceAll(">", "&gt;")
      .replaceAll('"', "&quot;");
  }

  static SSE_RENDERERS = {
    run_uuid({ uuid }) {
      const safeUuid = EditorConsole.escapeHtml(uuid);
      return `
        <div class="log-run">
          <span class="log-run-pill">RUN</span>
          <span class="log-run-id">${safeUuid}</span>
          <button class="log-run-copy" data-copy="${safeUuid}"
            onclick="navigator.clipboard?.writeText(this.dataset.copy); this.textContent='Copied!'; setTimeout(() => this.textContent='Copy ID', 1200)">
            Copy ID
          </button>
        </div>
      `.trim();
    },

    log({ level = "info", origin = "", message = "" }) {
      const lvl = ["error", "warn", "info", "debug", "trace"].find((k) =>
        String(level).toLowerCase().startsWith(k)
      ) || "info";

      const originKey = origin
        ? ["cloud", "edge", "core", "runner"].find((k) => String(origin).toLowerCase().includes(k))
        : null;
      const originHtml = origin
        ? `<span class="log-origin log-origin-${originKey || "other"}">${EditorConsole.escapeHtml((originKey || origin).toUpperCase())}</span>`
        : "";

      const time = new Date().toTimeString().slice(0, 8);
      return `
        <div class="log-row log-row-${lvl}">
          <span class="log-time">${time}</span>
          <span class="log-badge log-level-${lvl}">${lvl}</span>
          ${originHtml}
          <span class="log-msg">${EditorConsole.escapeHtml(message)}</span>
        </div>
      `.trim();
    },

    default({ type, data }) {
      return EditorConsole.SSE_RENDERERS.log({
        level: "info",
        origin: type === "message" ? "" : type,
        message: data,
      });
    },
  };

  parseSsePacket(event, data, json) {
    if (event === "run_uuid") {
      return { type: "run_uuid", uuid: data };
    }
    if (json?.run_uuid && json.message === undefined) {
      return { type: "run_uuid", uuid: json.run_uuid };
    }
    if (event === "cloud") {
      return { type: "log", level: "info", origin: "cloud", message: data };
    }
    if (json?.message !== undefined) {
      return {
        type: "log",
        level: json.level,
        origin: json.component_origin,
        message: json.message,
      };
    }

    const bracketed = data.match(/^\[([A-Za-z]+)\]\s+\[([^\]]+)\]\s*([\s\S]*)$/);
    if (bracketed) {
      return {
        type: "log",
        level: bracketed[1],
        origin: bracketed[2],
        message: bracketed[3],
      };
    }

    if (event !== "log" && event !== "message") {
      return { type: event, data, ...(json && typeof json === "object" ? json : {}) };
    }
    return { type: "log", level: "info", origin: "", message: data };
  }

  handleSseFrame(frame) {
    let event = "message";
    const dataLines = [];
    for (const line of frame.split("\n")) {
      if (line.startsWith("event:")) {
        event = line.slice(6).trim();
      } else if (line.startsWith("data:")) {
        dataLines.push(line.slice(5).replace(/^ /, ""));
      }
    }

    const data = dataLines.join("\n").trim();
    if (!data) {
      return;
    }

    let json = null;
    if (data[0] === "{" || data[0] === "[") {
      try {
        json = JSON.parse(data);
      } catch {
      }
    }

    const packet = this.parseSsePacket(event, data, json);
    const render = EditorConsole.SSE_RENDERERS[packet.type] || EditorConsole.SSE_RENDERERS.default;
    const html = render(packet)?.trim();
    if (!html) {
      return;
    }

    if (packet.type === "run_uuid") {
      this.runUuid = packet.uuid;
      this.consoleOutput.insertAdjacentHTML("afterbegin", html);
    } else {
      this.print(html);
    }
  }

  async cancelRun(runUuid) {
    try {
      const token = await accessToken();
      if (!token) {
        return;
      }

      const response = await fetch(CANCEL_URL, {
        method: "POST",
        headers: {
          "Content-Type": "application/json",
          Authorization: `Bearer ${token}`,
        },
        body: JSON.stringify({ run_uuid: runUuid }),
      });

      if (!response.ok) {
        const body = (await response.text().catch(() => "")).trim();
        this.print(
          EditorConsole.SSE_RENDERERS.log({
            level: "error",
            origin: "cloud",
            message: `Failed to cancel run (${response.status}${body ? `: ${body}` : ""})`,
          })
        );
      }
    } catch (error) {
      this.print(
        EditorConsole.SSE_RENDERERS.log({
          level: "error",
          origin: "cloud",
          message: `Cancel error: ${error?.message ?? error}`,
        })
      );
    }
  }

  start() {
    if (this.editor.errors.length) {
      let buffer = "";

      for (const error of this.editor.errors) {
        if (error.startLineNumber && error.startColumn)
          buffer += `<a onclick='Module.editor.goto(${error.startLineNumber}, ${error.startColumn})' href='#'>` +
            this.editorTabs.getTabName() +
            ".cy:" +
            error.startLineNumber +
            ":" + error.startColumn + "</a>: ";

        buffer +=
          "<span style='color:red'>error: </span>" +
          error.message.replaceAll("<", "&lt;").replaceAll(">", "&gt;") +
          "\n";
      }

      this.clear();
      this.print(buffer);

      return;
    }

    if (this.running) {
      throw new Error("program is already running");
    }

    try {
      this.editor.compile(true);
    }
    catch (error) {
      this.clear();
      this.error("Internal compiler error:\n\n" + this.stderr + error.stack);
      this.stderr = "";

      console.error(error);
    }
  }

  stop(terminate) {
    if (!this.running) {
      return;
    }

    this.running = false;

    this.consoleButtonText.innerText = "Upload";
    this.consoleButtonStopIcon.style.display = "none";
    this.consoleButtonStartIcon.style.display = "";

    const runUuid = this.runUuid;
    this.runUuid = undefined;

    if (terminate && this.abortController) {
      this.abortController.abort();
    }

    if (terminate && runUuid) {
      this.cancelRun(runUuid);
    }

    this.abortController = undefined;

    this.executionTime = (performance.now() - this.executionStartTime) / 1000;

    this.setStatus(
      `Click 'Upload' to compile and upload your program. <br><span>(Program ran for ${this.executionTime.toFixed(
        3
      )} seconds.)</span>`
    );
  }

  clear() {
    this.consoleCanvas.innerHTML = "";
    this.consoleOutput.innerHTML = "";
  }

  error(text) {
    const escaped = String(text).replaceAll("<", "&lt;").replaceAll(">", "&gt;");
    this.print("<span style='color:red'>error: </span>" + escaped + "\n");
  }

  print(text, isTextOnly) {
    const shouldScrollToBottom =
      this.consoleOutput.scrollTop +
      this.consoleOutput.clientHeight -
      this.consoleOutput.scrollHeight >=
      -5;

    if (isTextOnly) this.consoleOutput.appendChild(document.createTextNode(text));
    else this.consoleOutput.insertAdjacentHTML("beforeend", text);

    if (shouldScrollToBottom) {
      this.consoleOutput.scrollTo(0, this.consoleOutput.scrollHeight);
    }
  }

  onClick(event) {
    event.currentTarget.blur();

    if (!this.running) {
      this.start();
    } else {
      this.stop(true);
      this.print(
        EditorConsole.SSE_RENDERERS.log({
          level: "warn",
          origin: "",
          message: "Program was terminated.",
        })
      );
    }
  }

  onStart() {
    this.setStatus(`Uploaded — streaming logs...`);
  }

  setStatus(status) {
    this.consoleStatus.innerHTML = status;
  }
}

class EditorTabs {
  #LOCAL_STORAGE_KEY = "racer";

  constructor(editor) {
    this.editor = editor;

    this.tabIndex = 0;
    this.tabs = [];

    this.tabElements = document.getElementById("editor-tabs-list");
    this.tabElements.onwheel = (event) => {
      event.preventDefault();
      this.tabElements.scrollLeft += event.deltaY;
    };

    this.addTabButton = document.getElementById("editor-tabs-add-button");
    this.addTabButton.onclick = () => this.addTab();
  }

  load() {
    const json = JSON.parse(
      window.localStorage.getItem(this.#LOCAL_STORAGE_KEY)
    );

    if (!json) {
      this.tabIndex = 0;
      this.tabs.push({
        name: "levels",
        text: `int[] levels = [10, 20, 30, 40, 50, 60, 70, 80, 90, 100]\n\nfor int level in levels\n  print("Setting left motor PWM to: " + level)\n\n  setLeftMotorPwm(level)\n  delay(1000)`,
      });
    } else {
      this.tabs = json.tabs;
      this.tabIndex = json.tabIndex;
    }

    this.selectTab(this.tabIndex);
  }

  save() {
    const json = JSON.stringify({ tabIndex: this.tabIndex, tabs: this.tabs });

    window.localStorage.setItem(this.#LOCAL_STORAGE_KEY, json);
  }

  render() {
    this.tabElements.innerHTML = "";

    let activeTab;

    for (let index = 0; index < this.tabs.length; index++) {
      const tab = this.tabs[index];

      const tabElement = document.createElement("div");
      tabElement.onclick = () => this.selectTab(index);
      tabElement.className = "editor-tab";
      tabElement.innerHTML = `
                <div class="editor-tab-icon">CY</div>
                ${tab.name}
            `;

      if (this.tabIndex == index) {
        const removeTabElement = document.createElement("div");
        removeTabElement.onclick = (event) => {
          event.stopPropagation();
          this.removeTab();
        };
        removeTabElement.className = "editor-tab-delete";
        removeTabElement.innerHTML = `
                    <svg class="editor-tab-delete" xmlns="http://www.w3.org/2000/svg" fill="#fff" xmlns:xlink="http://www.w3.org/1999/xlink" version="1.1" x="0px" y="0px" 
                        viewBox="0 0 357 357" xml:space="preserve">
                        <polygon points="357,35.7 321.3,0 178.5,142.8 35.7,0 0,35.7 142.8,178.5 0,321.3 35.7,357 178.5,214.2 321.3,357 357,321.3 214.2,178.5 "/>     
                    </svg>
                `;

        tabElement.className += " editor-tab-active";
        tabElement.appendChild(removeTabElement);

        activeTab = tabElement;
      }

      this.tabElements.appendChild(tabElement);
    }

    if (activeTab) {
      activeTab.scrollIntoView();
    }
  }

  addTab() {
    const name = prompt("Please enter a name:");

    if (name) {
      this.tabs.push({ name, text: "" });

      this.save();
      this.selectTab(this.tabs.length - 1);
    }
  }

  removeTab() {
    if (
      confirm(
        `Are you sure you want to delete '${this.tabs[this.tabIndex].name}'?`
      )
    ) {
      this.tabs.splice(this.tabIndex, 1);
      this.save();

      if (this.tabIndex == this.tabs.length) {
        this.selectTab(this.tabIndex - 1);
      } else {
        this.selectTab(this.tabIndex);
      }
    }
  }

  selectTab(index) {
    if (index < 0 || index >= this.tabs.length) {
      this.tabIndex = 0;
    } else {
      this.tabIndex = index;
    }

    if (this.tabs.length) {
      this.editor.setText(this.tabs[this.tabIndex].text);
      this.editor.setReadOnly(false);
    } else {
      this.editor.setText("");
      this.editor.setReadOnly(true);
    }

    this.render();
  }

  getTabName() {
    if (this.tabIndex < 0 || this.tabIndex >= this.tabs.length) {
      return "<unkown>";
    }

    return this.tabs[this.tabIndex].name;
  }

  setText(text) {
    if (this.tabIndex < 0 || this.tabIndex >= this.tabs.length) {
      return;
    }

    this.tabs[this.tabIndex].text = text;
    this.save();
  }
}

class EditorLanguageService {
  static KEYWORDS = [
    "import", "return", "for", "while", "break", "continue",
    "if", "else", "in", "is", "default", "match", "case",
    "class", "alias", "any", "and", "or", "not",
    "true", "false", "null", "inf", "nan",
  ];
  static TYPES = ["int", "float", "bool", "char", "string", "void"];
  static KW = new Set([...EditorLanguageService.KEYWORDS, "this"]);
  static T = "[a-zA-Z_]\\w*(?:<(?:[^<>\\n]|<[^<>\\n]*>)+>)?(?:\\[\\]|\\((?:[^()\\n]|\\([^()\\n]*\\))*\\))*";
  static RE = {
    func: new RegExp(`^(${EditorLanguageService.T})\\s+([a-zA-Z_]\\w*)\\s*\\((.*)\\)\\s*$`),
    var: new RegExp(`^(${EditorLanguageService.T})\\s+([a-zA-Z_]\\w*)(?:\\s*=.*)?$`),
    param: new RegExp(`^(${EditorLanguageService.T})\\s+([a-zA-Z_]\\w*)$`),
    cls: /^class\s+([a-zA-Z_]\w*)(?:\s*<([^>\n]+)>)?\s*$/,
    alias: new RegExp(`^alias\\s+([a-zA-Z_]\\w*)\\s*=\\s*(${EditorLanguageService.T})\\s*$`),
    any: /^any\s+([a-zA-Z_]\w*)\s*=/,
    forHead: /^for(?:\s+|\s*\()/,
    forIn: new RegExp(`^for\\s*\\(?\\s*(${EditorLanguageService.T})\\s+([a-zA-Z_]\\w*)\\s+in\\b`),
    caseVar: new RegExp(`^case\\s+(${EditorLanguageService.T})(?:\\s+([a-zA-Z_]\\w*))?\\s*$`),
    block: /^(?:for|if|else(?:\s+if)?|while|match|case|default)\b/,
  };
  static BUILTINS = {
    string: [
      "int length",
      "string trim()",
      "string[] split(string separator)",
      "string replace(string from, string to)",
      "bool startsWith(string prefix)",
      "bool endsWith(string suffix)",
      "int indexOf(string value)",
      "bool contains(string value)",
      "int count(string value)",
      "int hash()",
    ],
    float: ["float sqrt()", "int hash()"],
    int: ["int hash()"],
    bool: ["int hash()"],
    char: ["int hash()"],
  };

  constructor(hostFunctions, builtinCode) {
    this.hostFuncs = hostFunctions
      .map((fn) => this.parseFunc(fn.signature))
      .filter(Boolean);
    this.builtinDoc = this.parseDoc(builtinCode.split("\n"), 2);
    this.builtinFuncs = this.builtinDoc.globalFuncs;
    this.builtins = Object.fromEntries(
      Object.entries(EditorLanguageService.BUILTINS).map(([type, list]) => [
        type,
        list.map((sig) => this.parseMember(sig)),
      ])
    );
    this.cache = null;

    monaco.languages.registerCompletionItemProvider("cyth", {
      triggerCharacters: ["."],
      provideCompletionItems: (model, pos) => this.provideCompletion(model, pos),
    });
    monaco.languages.registerHoverProvider("cyth", {
      provideHover: (model, pos) => this.provideHover(model, pos),
    });
  }

  indentOf(line, tabSize) {
    let n = 0;
    for (const c of line) {
      if (c === " ") {
        n++;
      } else if (c === "\t") {
        n += tabSize;
      } else {
        break;
      }
    }
    return n;
  }

  scanLine(line) {
    let quote = null;
    for (let i = 0; i < line.length; i++) {
      const c = line[i];
      if (quote) {
        if (c === "\\") {
          i++;
        } else if (c === quote) {
          quote = null;
        }
      } else if (c === "#") {
        return { code: line.slice(0, i), blocked: true };
      } else if (c === '"' || c === "'") {
        quote = c;
      }
    }
    return { code: line, blocked: quote !== null };
  }

  splitTop(str) {
    const out = [];
    let depth = 0;
    let start = 0;
    for (let i = 0; i <= str.length; i++) {
      const c = str[i];
      if (c === "<" || c === "(" || c === "[") {
        depth++;
      } else if (c === ">" || c === ")" || c === "]") {
        depth--;
      } else if (i === str.length || (c === "," && depth === 0)) {
        const part = str.slice(start, i).trim();
        if (part) {
          out.push(part);
        }
        start = i + 1;
      }
    }
    return out;
  }

  isKw(str) {
    return EditorLanguageService.KW.has(str.replace(/[<(\[].*$/, ""));
  }

  parseFunc(line) {
    const m = line.match(EditorLanguageService.RE.func);
    if (!m || this.isKw(m[1]) || this.isKw(m[2])) {
      return null;
    }
    const params = m[3].trim();
    return {
      name: m[2],
      returnType: m[1],
      params,
      detail: `${m[1]} ${m[2]}(${params})`,
    };
  }

  parseVar(line) {
    const m = line.match(EditorLanguageService.RE.var);
    if (!m || m[1] === "void" || this.isKw(m[1]) || this.isKw(m[2])) {
      return null;
    }
    return { name: m[2], type: m[1] };
  }

  parseMember(sig) {
    return this.parseFunc(sig) || { ...this.parseVar(sig), field: true };
  }

  parseParams(str) {
    return this.splitTop(str)
      .map((part) => part.match(EditorLanguageService.RE.param))
      .filter(Boolean)
      .map((m) => [m[2], { name: m[2], type: m[1] }]);
  }

  blockVars(line, partial = false) {
    const { forHead, forIn, caseVar } = EditorLanguageService.RE;
    let m;
    if ((m = line.match(forIn))) {
      return !this.isKw(m[2]) ? [[m[2], { name: m[2], type: m[1] }]] : [];
    }
    if (forHead.test(line)) {
      const rest = line.replace(/^for\s*\(?\s*/, "");
      const semi = rest.indexOf(";");
      const init = semi >= 0 ? rest.slice(0, semi) : partial ? rest : "";
      if (!init) {
        return [];
      }
      const parts = this.splitTop(init);
      if (semi < 0 && partial && !/,\s*$/.test(init)) {
        parts.pop();
      }
      const vars = [];
      for (const part of parts) {
        const v = this.parseVar(part);
        if (v) {
          vars.push([v.name, v]);
        }
      }
      return vars;
    }
    if ((m = line.match(caseVar)) && m[2] && !this.isKw(m[2])) {
      return [[m[2], { name: m[2], type: m[1] }]];
    }
    return [];
  }

  parseDoc(lines, tabSize) {
    const { RE } = EditorLanguageService;
    const classes = new Map();
    const aliases = new Map();
    const typeNames = new Set();
    const globalVars = new Map();
    const globalFuncs = [];
    const entries = [];
    let cls = null;
    let memberIndent = null;

    for (let i = 0; i < lines.length; i++) {
      const code = this.scanLine(lines[i]).code;
      const trimmed = code.trim();
      if (!trimmed) {
        continue;
      }

      const ln = i + 1;
      const indent = this.indentOf(code, tabSize);
      const entry = { ln, indent };
      if (indent === 0) {
        cls = null;
        memberIndent = null;
      }

      let m;
      if (indent === 0) {
        if ((m = trimmed.match(RE.cls))) {
          cls = {
            name: m[1],
            typeParams: m[2] ? this.splitTop(m[2]) : [],
            fields: [],
            methods: [],
          };
          classes.set(m[1], cls);
          typeNames.add(m[1]);
          entry.push = { indent: 0, isFunc: false, className: m[1], initVars: [] };
        } else if ((m = trimmed.match(RE.alias))) {
          aliases.set(m[1], m[2]);
          typeNames.add(m[1]);
        } else if ((m = trimmed.match(RE.any))) {
          typeNames.add(m[1]);
        } else if ((m = this.parseFunc(trimmed))) {
          globalFuncs.push(m);
          entry.push = {
            indent: 0,
            isFunc: true,
            className: null,
            initVars: this.parseParams(m.params),
          };
        } else if (RE.block.test(trimmed)) {
          entry.push = {
            indent: 0,
            isFunc: false,
            className: null,
            initVars: this.blockVars(trimmed),
          };
        } else if ((m = this.parseVar(trimmed))) {
          globalVars.set(m.name, m);
        }
      } else if (cls && (memberIndent === null || indent === memberIndent)) {
        memberIndent = indent;
        if ((m = this.parseFunc(trimmed))) {
          cls.methods.push(m);
          entry.push = {
            indent,
            isFunc: true,
            className: cls.name,
            initVars: [...this.parseParams(m.params), ["this", { name: "this", type: cls.name }]],
          };
        } else if ((m = this.parseVar(trimmed))) {
          cls.fields.push(m);
        }
      } else if ((m = this.parseFunc(trimmed))) {
        entry.localFunc = m;
        entry.push = {
          indent,
          isFunc: true,
          className: null,
          initVars: this.parseParams(m.params),
        };
      } else if (RE.block.test(trimmed)) {
        entry.push = {
          indent,
          isFunc: false,
          className: null,
          initVars: this.blockVars(trimmed),
        };
      } else {
        entry.localVar = this.parseVar(trimmed);
      }

      entries.push(entry);
    }

    return { classes, aliases, typeNames, globalVars, globalFuncs, entries };
  }

  contextAt(model, cursorLine, cursorIndent, lineBefore, tabSize) {
    const ver = model.getVersionId?.();
    const cacheHit =
      ver !== undefined &&
      this.cache?.model === model &&
      this.cache.ver === ver &&
      this.cache.tabSize === tabSize;
    const doc = cacheHit ? this.cache.doc : this.parseDoc(model.getLinesContent(), tabSize);
    if (ver !== undefined) {
      this.cache = { model, ver, tabSize, doc };
    }

    const scopes = [];
    for (const e of doc.entries) {
      if (e.ln >= cursorLine) {
        break;
      }
      while (scopes.length && scopes[scopes.length - 1].indent >= e.indent) {
        scopes.pop();
      }
      if (e.localFunc && scopes.length) {
        scopes[scopes.length - 1].funcs.push(e.localFunc);
      }
      if (e.push) {
        scopes.push({ ...e.push, vars: new Map(e.push.initVars), funcs: [] });
      } else if (e.localVar && scopes.length) {
        scopes[scopes.length - 1].vars.set(e.localVar.name, e.localVar);
      }
    }

    while (scopes.length && scopes[scopes.length - 1].indent >= cursorIndent) {
      scopes.pop();
    }
    const lineVars = this.blockVars(lineBefore.trim(), true);
    if (lineVars.length) {
      scopes.push({
        indent: cursorIndent,
        isFunc: false,
        className: null,
        vars: new Map(lineVars),
        funcs: [],
      });
    }

    const localVars = new Map();
    const localFuncs = [];
    let enclosingClass = null;
    for (let i = scopes.length - 1; i >= 0; i--) {
      const s = scopes[i];
      for (const [k, v] of s.vars) {
        if (!localVars.has(k)) {
          localVars.set(k, v);
        }
      }
      localFuncs.push(...s.funcs);
      if (s.isFunc) {
        enclosingClass = s.className ? doc.classes.get(s.className) || null : null;
        break;
      }
    }

    const classes = new Map([...this.builtinDoc.classes, ...doc.classes]);
    const aliases = new Map([...this.builtinDoc.aliases, ...doc.aliases]);
    const typeNames = new Set([...this.builtinDoc.typeNames, ...doc.typeNames]);
    const globalVars = new Map([...this.builtinDoc.globalVars, ...doc.globalVars]);

    return { ...doc, classes, aliases, typeNames, globalVars, localVars, localFuncs, enclosingClass };
  }

  skipBack(src, i, open, close) {
    let depth = 0;
    for (; i >= 0; i--) {
      if (src[i] === close) {
        depth++;
      } else if (src[i] === open) {
        depth--;
        if (depth === 0) {
          return i - 1;
        }
      }
    }
    return -2;
  }

  parseChain(src) {
    const segs = [];
    let i = src.length - 1;
    while (i >= 0) {
      while (i >= 0 && /\s/.test(src[i])) {
        i--;
      }

      let indexCount = 0;
      let isCall = false;
      let typeArgs = "";
      while (i >= 0 && (src[i] === "]" || src[i] === ")")) {
        const isIdx = src[i] === "]";
        i = this.skipBack(src, i, isIdx ? "[" : "(", src[i]);
        if (i < -1) {
          return [];
        }
        while (i >= 0 && /\s/.test(src[i])) {
          i--;
        }
        if (isIdx) {
          indexCount++;
        } else {
          isCall = true;
        }
      }

      if (i >= 0 && src[i] === '"') {
        segs.unshift({ literal: "string", indexCount, isCall });
        break;
      }

      if (isCall && i >= 0 && src[i] === ">") {
        const end = i + 1;
        i = this.skipBack(src, i, "<", ">");
        if (i < -1) {
          return [];
        }
        typeArgs = src.slice(i + 1, end);
      }

      const end = i + 1;
      while (i >= 0 && /\w/.test(src[i])) {
        i--;
      }
      const name = src.slice(i + 1, end);
      if (!name || /^\d/.test(name)) {
        return [];
      }
      segs.unshift({ name, typeArgs, isCall, indexCount });

      while (i >= 0 && /\s/.test(src[i])) {
        i--;
      }
      if (i >= 0 && src[i] === ".") {
        i--;
      } else {
        break;
      }
    }
    return segs;
  }

  resolveAlias(type, ctx) {
    for (let i = 0; i < 8 && type && ctx.aliases.has(type); i++) {
      type = ctx.aliases.get(type);
    }
    return type;
  }

  findVar(name, ctx) {
    return (
      ctx.localVars.get(name) ||
      ctx.enclosingClass?.fields.find((f) => f.name === name) ||
      ctx.globalVars.get(name)
    );
  }

  getMembers(rawType, ctx) {
    const type = this.resolveAlias(rawType, ctx);
    if (!type) {
      return [];
    }

    if (type.endsWith("[]")) {
      const el = type.slice(0, -2);
      const sigs = [
        "int length",
        "int capacity",
        `void push(${el} value)`,
        `${el} pop()`,
        `${el} remove(int index)`,
        "void clear()",
        "void reserve(int count)",
      ];
      if (el === "string") {
        sigs.push("string join(string separator)");
      }
      return sigs.map((s) => this.parseMember(s));
    }

    if (this.builtins[type]) {
      return this.builtins[type];
    }

    const gm = type.match(/^([a-zA-Z_]\w*)(?:<(.+)>)?$/);
    const cls = gm && ctx.classes.get(gm[1]);
    if (!cls) {
      return [];
    }

    const map = {};
    if (gm[2]) {
      this.splitTop(gm[2]).forEach((arg, idx) => {
        if (cls.typeParams[idx]) {
          map[cls.typeParams[idx]] = arg;
        }
      });
    }
    const sub = (t) => (gm[2] ? t.replace(/\b[a-zA-Z_]\w*\b/g, (id) => map[id] || id) : t);

    return [
      ...cls.fields.map((f) => ({ name: f.name, type: sub(f.type), field: true })),
      ...cls.methods
        .filter((m) => m.name !== "__init__")
        .map((m) => ({
          name: m.name,
          returnType: sub(m.returnType),
          params: sub(m.params),
        })),
    ];
  }

  unwrapIndex(rawType, count, ctx) {
    let type = this.resolveAlias(rawType, ctx);
    for (let i = 0; i < count && type; i++) {
      if (type.endsWith("[]")) {
        type = type.slice(0, -2);
      } else if (type === "string") {
        type = "char";
      } else {
        const getter = this.getMembers(type, ctx).find((m) => !m.field && m.name === "__get__");
        type = getter ? getter.returnType : null;
      }
      type = this.resolveAlias(type, ctx);
    }
    return type;
  }

  fnReturnType(rawType, ctx) {
    const type = this.resolveAlias(rawType, ctx);
    if (!type?.endsWith(")")) {
      return null;
    }
    const i = this.skipBack(type, type.length - 1, "(", ")");
    return i >= 0 ? type.slice(0, i + 1) : null;
  }

  resolveChain(segs, ctx) {
    if (!segs.length) {
      return null;
    }
    const [first, ...rest] = segs;
    let type = first.literal || null;

    if (!type) {
      if (first.isCall) {
        if (ctx.classes.has(first.name)) {
          type = first.name + first.typeArgs;
        } else {
          const fns = [
            ...ctx.localFuncs,
            ...(ctx.enclosingClass?.methods || []),
            ...ctx.globalFuncs,
            ...this.builtinFuncs,
            ...this.hostFuncs,
          ];
          const fn = fns.find((f) => f.name === first.name);
          type = fn ? fn.returnType : this.fnReturnType(this.findVar(first.name, ctx)?.type, ctx);
        }
      } else {
        type = this.findVar(first.name, ctx)?.type || null;
      }
    }

    type = this.unwrapIndex(type, first.indexCount, ctx);
    for (const seg of rest) {
      if (!type) {
        return null;
      }
      const members = this.getMembers(type, ctx);
      let next = null;
      if (seg.isCall) {
        const method = members.find((x) => !x.field && x.name === seg.name);
        if (method) {
          next = method.returnType;
        } else {
          const field = members.find((x) => x.field && x.name === seg.name);
          next = this.fnReturnType(field?.type, ctx);
        }
      } else {
        const field = members.find((x) => x.field && x.name === seg.name);
        next = field ? field.type : null;
      }
      type = next ? this.unwrapIndex(next, seg.indexCount, ctx) : null;
    }
    return type;
  }

  resolveDot(beforeWord, ctx) {
    if (!/\.\s*$/.test(beforeWord)) {
      return null;
    }
    const beforeDot = beforeWord.slice(0, beforeWord.lastIndexOf("."));
    if (/(?:^|[^\w$])\d+\s*$/.test(beforeDot)) {
      return { owner: null, members: [] };
    }

    const segs = this.parseChain(beforeDot);
    const isUnboundClass =
      segs.length === 1 &&
      !segs[0].isCall &&
      !segs[0].indexCount &&
      ctx.classes.has(segs[0].name) &&
      !this.findVar(segs[0].name, ctx);

    if (isUnboundClass) {
      const cls = ctx.classes.get(segs[0].name);
      return {
        owner: cls.name,
        unbound: true,
        members: cls.methods
          .filter((m) => m.name !== "__init__")
          .map((m) => ({
            name: m.name,
            detail: `${m.returnType}(${cls.name}${m.params ? ", " + m.params : ""})`,
          })),
      };
    }

    const owner = this.resolveChain(segs, ctx);
    return {
      owner,
      unbound: false,
      members: owner ? this.getMembers(owner, ctx) : [],
    };
  }

  fnItem(fn, kind, range, sort) {
    return {
      label: fn.name,
      kind,
      range,
      sortText: sort + fn.name,
      detail: fn.detail || `${fn.returnType} ${fn.name}(${fn.params})`,
      insertText: fn.params ? `${fn.name}($0)` : `${fn.name}()`,
      insertTextRules: monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet,
    };
  }

  provideCompletion(model, pos) {
    const lineText = model.getLineContent(pos.lineNumber);
    const lineBefore = lineText.slice(0, pos.column - 1);
    if (this.scanLine(lineBefore).blocked) {
      return { suggestions: [] };
    }

    const word = model.getWordUntilPosition(pos);
    const range = {
      startLineNumber: pos.lineNumber,
      endLineNumber: pos.lineNumber,
      startColumn: word.startColumn,
      endColumn: word.endColumn,
    };
    const tabSize = model.getOptions().tabSize || 2;
    const cursorIndent = /^\s*$/.test(lineBefore)
      ? this.indentOf(lineBefore, tabSize)
      : this.indentOf(lineText, tabSize);
    const ctx = this.contextAt(model, pos.lineNumber, cursorIndent, lineBefore, tabSize);
    const K = monaco.languages.CompletionItemKind;
    const item = (label, kind, sort, detail) => ({
      label,
      kind,
      detail,
      insertText: label,
      sortText: sort + label,
      range,
    });

    const dot = this.resolveDot(lineBefore.slice(0, word.startColumn - 1), ctx);
    if (dot) {
      return {
        suggestions: dot.members.map((m) => {
          if (dot.unbound) {
            return item(m.name, K.Method, "0_", m.detail);
          }
          if (m.field) {
            return item(m.name, K.Field, "0_", m.type);
          }
          return this.fnItem(m, K.Method, range, "1_");
        }),
      };
    }

    const suggestions = [];
    const seen = new Set();
    const add = (key, entry) => {
      if (!seen.has(key)) {
        seen.add(key);
        suggestions.push(entry);
      }
    };

    for (const v of ctx.localVars.values()) {
      add(`v:${v.name}`, item(v.name, K.Variable, "0_", v.type));
    }
    if (ctx.enclosingClass) {
      for (const f of ctx.enclosingClass.fields) {
        add(`v:${f.name}`, item(f.name, K.Field, "1_", f.type));
      }
      for (const m of ctx.enclosingClass.methods) {
        if (m.name !== "__init__") {
          add(`f:${m.detail}`, this.fnItem(m, K.Method, range, "1_"));
        }
      }
    }
    for (const v of ctx.globalVars.values()) {
      add(`v:${v.name}`, item(v.name, K.Variable, "2_", v.type));
    }
    for (const fn of [...ctx.localFuncs, ...ctx.globalFuncs, ...this.builtinFuncs, ...this.hostFuncs]) {
      add(`f:${fn.detail}`, this.fnItem(fn, K.Function, range, "2_"));
    }
    for (const name of ctx.typeNames) {
      add(`t:${name}`, item(name, K.Class, "2_"));
    }
    for (const t of EditorLanguageService.TYPES) {
      add(`t:${t}`, item(t, K.Keyword, "3_"));
    }
    for (const kw of EditorLanguageService.KEYWORDS) {
      add(`k:${kw}`, item(kw, K.Keyword, "3_"));
    }

    return { suggestions };
  }

  provideHover(model, pos) {
    const word = model.getWordAtPosition(pos);
    if (!word) {
      return null;
    }

    const lineText = model.getLineContent(pos.lineNumber);
    const beforeWord = lineText.slice(0, word.startColumn - 1);
    if (this.scanLine(beforeWord).blocked) {
      return null;
    }

    const range = new monaco.Range(pos.lineNumber, word.startColumn, pos.lineNumber, word.endColumn);
    const tabSize = model.getOptions().tabSize || 2;
    const ctx = this.contextAt(model, pos.lineNumber, this.indentOf(lineText, tabSize), beforeWord, tabSize);
    const name = word.word;
    const hover = (lines, sub) => ({
      range,
      contents: [
        { value: "```cyth\n" + lines.join("\n") + "\n```" },
        ...(sub ? [{ value: sub }] : []),
      ],
    });

    const dot = this.resolveDot(beforeWord, ctx);
    if (dot) {
      const matches = dot.members.filter((m) => m.name === name);
      if (!matches.length) {
        return null;
      }
      if (dot.unbound) {
        return hover(
          matches.map((m) => `${m.detail} ${dot.owner}.${m.name}`),
          `Unbound method of \`${dot.owner}\``
        );
      }
      const lines = matches.map((m) =>
        m.field ? `${m.type} ${m.name}` : `${m.returnType} ${m.name}(${m.params})`
      );
      return hover(lines, `${matches[0].field ? "Field" : "Method"} of \`${dot.owner}\``);
    }

    const fnGroups = [
      [ctx.localFuncs, "Local function"],
      [ctx.enclosingClass?.methods || [], ctx.enclosingClass ? `Method of \`${ctx.enclosingClass.name}\`` : "Method"],
      [ctx.globalFuncs, "Function"],
      [this.builtinFuncs, "Builtin function"],
      [this.hostFuncs, "Host function"],
    ];
    const fnLines = [];
    const tags = new Set();
    const seen = new Set();
    for (const [list, tag] of fnGroups) {
      for (const fn of list) {
        if (fn.name === name && !seen.has(fn.detail)) {
          seen.add(fn.detail);
          fnLines.push(fn.detail);
          tags.add(tag);
        }
      }
    }

    const decl = !fnLines.length && this.parseFunc(this.scanLine(lineText).code.trim());
    if (decl?.name === name) {
      fnLines.push(decl.detail);
    }
    if (fnLines.length) {
      return hover(fnLines, [...tags].join(" / "));
    }

    const v = this.findVar(name, ctx);
    if (v) {
      return hover([`${v.type} ${v.name}`]);
    }

    const cls = ctx.classes.get(name);
    if (cls) {
      const head = `class ${cls.name}${cls.typeParams.length ? `<${cls.typeParams.join(", ")}>` : ""}`;
      const ctors = cls.methods
        .filter((m) => m.name === "__init__")
        .map((m) => `${cls.name}(${m.params})`);
      return hover([head, ...ctors]);
    }

    if (ctx.aliases.has(name)) {
      return hover([`alias ${name} = ${ctx.aliases.get(name)}`]);
    }

    return null;
  }
}

class Editor {
  constructor() {
    monaco.languages.register({ id: "cyth" });
    monaco.editor.defineTheme("cyth", {
      base: "vs-dark",
      inherit: true,
      rules: [
        { token: "keyword", foreground: "f7a8ff" },
        { token: "types", foreground: "00c4ff" },
        { token: "identifier", foreground: "9cdcfe" },
        { token: "number", foreground: "adfd84" },
        { token: "function", foreground: "fde3a1" },
        { token: "comment", foreground: "00af1b" },
        { token: "operator", foreground: "c0c0c0" },
        { token: "class", foreground: "92ffc7" },
        { token: "default", foreground: "909090" },
        { token: "string.escape", foreground: "f9c684" },
      ],
      colors: {
        "editor.background": "#000000",
        "editorLineNumber.foreground": "#858585",
        "scrollbar.shadow": "#00000000",
      },
    });

    this.errors = [];
    this.links = [];
    this.lastValidLinks = [];
    this.linkSorted = false;
    this.encoder = new TextEncoder();
    this.model = monaco.editor.createModel("", "cyth");
    this.editorDeltaDecorationsList = [];
    this.editorElement = document.getElementById("editor");
    this.editor = monaco.editor.create(this.editorElement, {
      theme: "cyth",
      lineNumbers: "on",
      model: this.model,
      automaticLayout: true,
      scrollBeyondLastLine: true,
      minimap: { enabled: false },
      fixedOverflowWidgets: true,
      accessibilitySupport: "off",
      tabSize: 2,
    });

    this.editor.addCommand(
      monaco.KeyMod.CtrlCmd | monaco.KeyCode.KEY_S,
      () => { }
    );

    this.editorTabs = new EditorTabs(this);
    this.editorTabs.load();
  }

  init() {
    Module._cyth_wasm_set_error_callback(
      Module.addFunction(this.onError.bind(this), "viiiiii")
    );

    Module._cyth_wasm_set_link_callback(
      Module.addFunction(this.onLink.bind(this), "viiiiiii")
    );

    monaco.languages.setLanguageConfiguration("cyth", {
      comments: { lineComment: "#" },
      brackets: [
        ["{", "}"],
        ["(", ")"],
        ["[", "]"],
      ],
      autoClosingPairs: [
        { open: "{", close: "}" },
        { open: "(", close: ")" },
        { open: "[", close: "]" },
      ],
      surroundingPairs: [
        { open: "{", close: "}" },
        { open: "[", close: "]" },
        { open: "(", close: ")" },
        { open: '"', close: '"' },
        { open: "'", close: "'" },
      ],
      onEnterRules: [
        {
          beforeText: /^\s*(return|break|continue)\b.*$/,
          action: { indentAction: monaco.languages.IndentAction.None },
        },
        {
          beforeText: /^\s*[a-zA-Z_][a-zA-Z_0-9]*\s+[a-zA-Z_][a-zA-Z_0-9]*\(.*\)\s*$/,
          action: { indentAction: monaco.languages.IndentAction.Indent },
        },
        {
          beforeText: /^\s*(class|for|while|if|match|case)\s+.*$/,
          action: { indentAction: monaco.languages.IndentAction.Indent },
        },
        {
          beforeText: /^\s*(default)\s*$/,
          action: { indentAction: monaco.languages.IndentAction.Indent },
        },
        {
          beforeText: /^\s*(else\s*|else\s+if(\s+|\().*)$/,
          action: { indentAction: monaco.languages.IndentAction.Indent },
        },
      ],
    });

    monaco.languages.setMonarchTokensProvider("cyth", {
      types: [
        "class",
        "alias",
        "string",
        "int",
        "any",
        "float",
        "bool",
        "char",
        "void",
        "null",
        "true",
        "false",
        "this",
        "and",
        "or",
        "not",
        "inf",
        "nan",
      ],
      keywords: ["import", "return", "for", "while", "break", "continue", "if", "else", "in", "is", "default", "match", "case"],
      operators: [
        "=",
        ">",
        "<",
        "!",
        "~",
        "?",
        ":",
        "==",
        "<=",
        ">=",
        "!=",
        "&&",
        "||",
        "++",
        "--",
        "+",
        "-",
        "*",
        "/",
        "&",
        "|",
        "^",
        "%",
        "<<",
        ">>",
        ">>>",
        "+=",
        "-=",
        "*=",
        "/=",
        "&=",
        "|=",
        "^=",
        "%=",
        "<<=",
        ">>=",
        ">>>=",
      ],
      symbols: /[=><!~?:&|+\-*\/\^%]+/,
      escapes: /\\(?:[abfnrt0\\"']|x[0-9A-Fa-f]{1,2})/,

      tokenizer: {
        root: [
          [/#.*/, "comment"],
          [/\d+\.[fF]/, "number"],
          [/\d*\.\d+([eE][\-+]?\d+)?[Ff]?/, "number"],
          [/0[xX]([0-9a-fA-F]_?)+[uU]/, "number"],
          [/0[xX]([0-9a-fA-F]_?)+/, "number"],
          [/(\d_?)+[uU]/, "number"],
          [/(\d_?)+/, "number"],
          [/[A-Z][a-zA-Z_]*[\w$]*/, "class"],
          [
            /([a-zA-Z_][a-zA-Z_0-9]*)(\s*\()/,
            [
              {
                cases: {
                  "@keywords": "keyword",
                  "@types": "types",
                  "@default": "function",
                },
              },
              "default",
            ],
          ],
          [
            /([a-zA-Z_][a-zA-Z_0-9]*)(\s*<.+>\s*)(\()/,
            [
              {
                cases: {
                  "@types": "types",
                  "@default": "function",
                },
              },
              { token: "@rematch" },
              { token: "@rematch" },
            ],
          ],
          [
            /[a-zA-Z_$][\w$]*/,
            {
              cases: {
                "@keywords": "keyword",
                "@types": "types",
                "@default": "identifier",
              },
            },
          ],
          [/[{}()\[\]]/, "default"],
          [/[;,.]/, "default"],
          [
            /@symbols/,
            {
              cases: {
                "@operators": "operator",
                "@default": "",
              },
            },
          ],
          { include: "@whitespace" },

          [/"/, { token: "string.quote", bracket: "@open", next: "@string" }],
          [/'[^\\']'/, "string"],
          [/(')(@escapes)(')/, ["string", "string.escape", "string"]],
          [/'/, "string.invalid"],
        ],

        string: [
          [/[^\\"]+/, "string"],
          [/@escapes/, "string.escape"],
          [/\\./, "string.escape.invalid"],
          [/"/, { token: "string.quote", bracket: "@close", next: "@pop" }],
        ],

        whitespace: [[/[ \t\r\n]+/, "white"]],
      },
    });

    monaco.languages.registerDefinitionProvider("cyth", {
      provideDefinition: (model, position) => {
        const link = this.findLinkAt(position, false);
        if (link) {
          return {
            uri: model.uri,
            range: new monaco.Range(
              link.defLineNumber,
              link.defColumn,
              link.defLineNumber,
              link.defColumn
            )
          }
        }
      }
    });

    this.languageService = new EditorLanguageService(HOST_FUNCTIONS, BUILTIN_CODE);
    this.editorConsole = new EditorConsole(this.model, this.editorTabs, this);
    this.editor.onDidChangeModelContent(() => this.onInput());
    this.onInput();
  }

  getHostFunctions() {
    return HOST_FUNCTIONS;
  }

  getBuiltinCode() {
    return BUILTIN_CODE;
  }

  findLinkAt(position, useCache) {
    const links = this.links.length ? this.links : (useCache ? this.lastValidLinks : []);
    if (!links.length) return null;

    if (links === this.links && !this.linkSorted) {
      this.linkSorted = true;
      this.links.sort((a, b) => {
        if (a.refLineNumber !== b.refLineNumber)
          return a.refLineNumber - b.refLineNumber;
        return a.refColumn - b.refColumn;
      });
    }

    let low = 0;
    let high = links.length - 1;

    while (low <= high) {
      const mid = Math.floor((low + high) / 2);
      const link = links[mid];

      if (position.lineNumber < link.refLineNumber) {
        high = mid - 1;
      } else if (position.lineNumber > link.refLineNumber) {
        low = mid + 1;
      } else {
        if (position.column < link.refColumn)
          high = mid - 1;
        else if (position.column > link.refColumn + link.length)
          low = mid + 1;
        else
          return link;
      }
    }

    return null;
  }

  encodeText(text) {
    const data = this.encoder.encode(text);
    const offset = Module._memory_alloc(data.byteLength + 1);
    Module.HEAPU8.set(data, offset);
    Module.HEAPU8[offset + data.byteLength] = 0;

    return offset;
  }

  compile(generate) {
    const text = this.encodeText(this.editor.getValue());
    const module = this.encodeText("host");

    Module._cyth_wasm_init();
    Module._cyth_wasm_set_entry_point_name(this.encodeText("main"));
    Module._cyth_wasm_set_export_functions(false);

    for (const hostFunction of HOST_FUNCTIONS) {
      Module._cyth_wasm_load_function_with_name(
        this.encodeText(hostFunction.signature), module, this.encodeText(hostFunction.importName)
      );
    }

    Module._cyth_wasm_load_string(this.encodeText("builtin.cy"), this.encodeText(BUILTIN_CODE));
    Module._cyth_wasm_load_string(0, text);
    Module._cyth_wasm_compile(generate, false);
  }

  goto(lineNumber, column) {
    this.editor.focus();
    this.editor.revealLineInCenter(lineNumber);
    this.editor.setPosition({ column, lineNumber });
  }

  setText(text) {
    this.editor.setValue(text);
    this.editor.setScrollPosition({ scrollTop: 0 });
  }

  setReadOnly(value) {
    this.editor.updateOptions({ readOnly: value });
  }

  onLink(refFilename, refLineNumber, refColumn, defFilename, defLineNumber, defColumn, length) {
    if (Module.HEAPU8[defFilename])
      return;

    this.links.push({
      refLineNumber,
      refColumn,
      defLineNumber,
      defColumn,
      length,
    });
  }

  onError(filename, startLineNumber, startColumn, endLineNumber, endColumn, message) {
    this.errors.push({
      startLineNumber,
      startColumn,
      endLineNumber,
      endColumn,
      message: Module.UTF8ToString(message),
    });
  }

  onInput() {
    this.errors.length = 0;
    this.links.length = 0;
    this.linkSorted = false;

    try {
      this.compile(false);
    }
    catch (error) {
      this.errors.push({
        startLineNumber: 0,
        startColumn: 0,
        endLineNumber: Infinity,
        endColumn: Infinity,
        message: "Internal compiler error:\n\n" + this.editorConsole.stderr + error.stack,
      });
      this.editorConsole.stderr = "";

      console.error(error);
    }

    if (this.links.length) {
      this.links.sort((a, b) => {
        if (a.refLineNumber !== b.refLineNumber)
          return a.refLineNumber - b.refLineNumber;
        return a.refColumn - b.refColumn;
      });
      this.linkSorted = true;
      this.lastValidLinks = this.links.slice();
    }

    this.editorTabs.setText(this.editor.getValue());
    monaco.editor.setModelMarkers(this.model, "owner", this.errors);
  }
}

window.Module.editor = new Editor();
