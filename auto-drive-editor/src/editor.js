import { HOST_FUNCTIONS } from "./host_functions.js";
import { ENQUEUE_URL, AUTH_TOKEN, BUILTIN_CODE } from "./api.js";

class EditorConsole {
  constructor(model, editorTabs, editor) {
    Module._cyth_wasm_set_result_callback(
      Module.addFunction(this.upload.bind(this), "viiii"),
    );

    this.model = model;
    this.editor = editor;
    this.editorTabs = editorTabs;
    this.stderr = "";
    this.running = false;
    this.abortController = undefined;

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
      "console-action-start-icon",
    );
    this.consoleButtonStopIcon = document.getElementById(
      "console-action-stop-icon",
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
      if (!this.consoleDragger.hasPointerCapture(event.pointerId)) return;

      const leftRatio =
        ((event.clientX - this.draggingDelta) / document.body.clientWidth) *
        100;
      const rightRatio =
        ((event.clientX -
          this.draggingDelta +
          this.consoleDragger.clientWidth) /
          document.body.clientWidth) *
        100;

      if (leftRatio < 10 || rightRatio > 90) return;

      this.consoleLeftPanel.style.width = leftRatio + "%";
      this.consoleRightPanel.style.width = 100 - rightRatio + "%";
    });

    this.consoleDragger.addEventListener("pointerup", (event) => {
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

    this.setStatus("Uploading...");
    this.enqueueAndStream(bytecode, controller);
  }

  async enqueueAndStream(bytecode, controller) {
    const formData = new FormData();
    formData.append(
      "file",
      new Blob([bytecode], { type: "application/wasm" }),
      "upload.wasm",
    );
    formData.append("args", "");

    try {
      const response = await fetch(ENQUEUE_URL, {
        method: "POST",
        headers: { Authorization: `Bearer ${AUTH_TOKEN}` },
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

      const reader = response.body
        .pipeThrough(new TextDecoderStream())
        .getReader();
      while (true) {
        const { done, value } = await reader.read();
        if (done) break;
        if (value) this.print(value, true);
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

  start() {
    if (this.editor.errors.length) {
      let buffer = "";

      for (const error of this.editor.errors) {
        if (error.startLineNumber && error.startColumn)
          buffer +=
            `<a onclick='Module.editor.goto(${error.startLineNumber}, ${error.startColumn})' href='#'>` +
            this.editorTabs.getTabName() +
            ".cy:" +
            error.startLineNumber +
            ":" +
            error.startColumn +
            "</a>: ";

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
    } catch (error) {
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

    this.consoleButtonText.innerText = "Run";
    this.consoleButtonStopIcon.style.display = "none";
    this.consoleButtonStartIcon.style.display = "";

    if (terminate && this.abortController) {
      this.abortController.abort();
    }

    this.abortController = undefined;

    this.executionTime = (performance.now() - this.executionStartTime) / 1000;

    this.setStatus(
      `Press "Run" to start a program. <br><span>(Program ran for ${this.executionTime.toFixed(
        3,
      )} seconds.)</span>`,
    );
  }

  clear() {
    this.consoleCanvas.innerHTML = "";
    this.consoleOutput.innerHTML = "";
  }

  error(text) {
    const escaped = String(text)
      .replaceAll("<", "&lt;")
      .replaceAll(">", "&gt;");
    this.print("<span style='color:red'>error: </span>" + escaped + "\n");
  }

  print(text, isTextOnly) {
    const shouldScrollToBottom =
      this.consoleOutput.scrollTop +
        this.consoleOutput.clientHeight -
        this.consoleOutput.scrollHeight >=
      -5;

    if (isTextOnly)
      this.consoleOutput.appendChild(document.createTextNode(text));
    else this.consoleOutput.innerHTML += text;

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
      this.print("Program was terminated.\n");
    }
  }

  onStart() {
    this.setStatus(`Program is running...`);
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
      window.localStorage.getItem(this.#LOCAL_STORAGE_KEY),
    );

    if (!json) {
      this.tabIndex = 0;
      this.tabs.push({
        name: "levels",
        text: `int[] levels = [10, 20, 30, 40, 50, 60, 70, 80, 90, 100]\n\nfor int level in levels\n  print("Setting left motor PWM to: " + level)\n\n  setLeftMotorPWM(level)\n  delay(1000)`,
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
        `Are you sure you want to delete '${this.tabs[this.tabIndex].name}'?`,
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
      () => {},
    );

    this.editorTabs = new EditorTabs(this);
    this.editorTabs.load();
  }

  init() {
    Module._cyth_wasm_set_error_callback(
      Module.addFunction(this.onError.bind(this), "viiiiii"),
    );

    Module._cyth_wasm_set_link_callback(
      Module.addFunction(this.onLink.bind(this), "viiiiiii"),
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
          beforeText:
            /^\s*[a-zA-Z_][a-zA-Z_0-9]*\s+[a-zA-Z_][a-zA-Z_0-9]*\(.*\)\s*$/,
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
      keywords: [
        "import",
        "return",
        "for",
        "while",
        "break",
        "continue",
        "if",
        "else",
        "in",
        "is",
        "default",
        "match",
        "case",
      ],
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
              link.defColumn,
            ),
          };
        }
      },
    });

    monaco.languages.registerCompletionItemProvider("cyth", {
      provideCompletionItems: (model, position) => {
        const word = model.getWordUntilPosition(position);
        const range = {
          startLineNumber: position.lineNumber,
          endLineNumber: position.lineNumber,
          startColumn: word.startColumn,
          endColumn: word.endColumn,
        };

        const suggestions = [];
        const seen = new Set();

        for (const fn of HOST_FUNCTIONS) {
          const match = fn.signature.match(/\b([a-zA-Z_]\w*)\s*\(([^)]*)\)/);
          const name = match ? match[1] : fn.importName;
          const params = match ? match[2].trim() : "";

          if (!seen.has(name)) {
            seen.add(name);
            suggestions.push({
              label: name,
              kind: monaco.languages.CompletionItemKind.Function,
              detail: fn.signature,
              insertText: params ? `${name}($0)` : `${name}()`,
              insertTextRules:
                monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet,
              range,
            });
          }
        }

        const fnRegex =
          /^[ \t]*[a-zA-Z_][\w<>\[\]]*\s+([a-zA-Z_]\w*)\s*\(([^)]*)\)/gm;

        for (const match of BUILTIN_CODE.matchAll(fnRegex)) {
          const [fullSig, name, params] = match;
          if (!seen.has(name)) {
            seen.add(name);
            suggestions.push({
              label: name,
              kind: monaco.languages.CompletionItemKind.Function,
              detail: fullSig.trim(),
              insertText: params.trim() ? `${name}($0)` : `${name}()`,
              insertTextRules:
                monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet,
              range,
            });
          }
        }

        for (const match of model.getValue().matchAll(fnRegex)) {
          const [fullSig, name, params] = match;
          if (!seen.has(name)) {
            seen.add(name);
            suggestions.push({
              label: name,
              kind: monaco.languages.CompletionItemKind.Function,
              detail: fullSig.trim(),
              insertText: params.trim() ? `${name}($0)` : `${name}()`,
              insertTextRules:
                monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet,
              range,
            });
          }
        }

        const keywords = [
          "import",
          "return",
          "for",
          "while",
          "break",
          "continue",
          "if",
          "else",
          "in",
          "is",
          "default",
          "match",
          "case",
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
        ];

        for (const kw of keywords) {
          if (!seen.has(kw)) {
            seen.add(kw);
            suggestions.push({
              label: kw,
              kind: monaco.languages.CompletionItemKind.Keyword,
              insertText: kw,
              range,
            });
          }
        }

        return { suggestions };
      },
    });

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
    const links = this.links.length
      ? this.links
      : useCache
        ? this.lastValidLinks
        : [];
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
        if (position.column < link.refColumn) high = mid - 1;
        else if (position.column > link.refColumn + link.length) low = mid + 1;
        else return link;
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

    for (const hostFunction of HOST_FUNCTIONS) {
      Module._cyth_wasm_load_function_with_name(
        this.encodeText(hostFunction.signature),
        module,
        this.encodeText(hostFunction.importName),
      );
    }

    Module._cyth_wasm_load_string(
      this.encodeText("builtin.cy"),
      this.encodeText(BUILTIN_CODE),
    );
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

  onLink(
    refFilename,
    refLineNumber,
    refColumn,
    defFilename,
    defLineNumber,
    defColumn,
    length,
  ) {
    if (Module.HEAPU8[defFilename]) return;

    this.links.push({
      refLineNumber,
      refColumn,
      defLineNumber,
      defColumn,
      length,
    });
  }

  onError(
    filename,
    startLineNumber,
    startColumn,
    endLineNumber,
    endColumn,
    message,
  ) {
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
    } catch (error) {
      this.errors.push({
        startLineNumber: 0,
        startColumn: 0,
        endLineNumber: Infinity,
        endColumn: Infinity,
        message:
          "Internal compiler error:\n\n" +
          this.editorConsole.stderr +
          error.stack,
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
