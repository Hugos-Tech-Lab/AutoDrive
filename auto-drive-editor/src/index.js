// auto-drive-editor/src/index.js
import './styles.css';

import * as monaco from 'monaco-editor';
import editorWorker from 'monaco-editor/esm/vs/editor/editor.worker?worker';
import tsWorker from 'monaco-editor/esm/vs/language/typescript/ts.worker?worker';

import cythScriptUrl from './assets/cyth.js?url';
import cythWasmUrl from './assets/cyth.wasm?url';
import { setupEditor } from './editor.js';

window.monaco = monaco;

let cythLoaded = false;

const EDITOR_HTML = `
  <div id="wrapper">
    <div id="editor-wrapper">
      <div id="editor-tabs">
        <div id="editor-tabs-list"></div>
        <div id="editor-tabs-buttons">
          <button id="editor-tabs-add-button" type="button" aria-label="Add tab">
            <svg xmlns="http://www.w3.org/2000/svg" width="20" height="20" viewBox="0 0 24 24" fill="none"
              stroke="#f63b3bff" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">
              <circle cx="12" cy="12" r="10"></circle>
              <line x1="12" y1="8" x2="12" y2="16"></line>
              <line x1="8" y1="12" x2="16" y2="12"></line>
            </svg>
          </button>
        </div>
      </div>
      <div id="editor"></div>
    </div>
    <div id="dragger"></div>
    <div id="console">
      <div id="console-topbar">
        <div id="console-topbar-left">
          <button id="console-action" type="button">
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24"
              id="console-action-start-icon">
              <path fill="#fff" d="M3 22v-20l18 10-18 10z" />
            </svg>
            <svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 24 24"
              id="console-action-stop-icon" style="display: none">
              <path fill="#fff" d="M2 2h20v20h-20z" />
            </svg>
            <span id="console-action-text">Run</span>
          </button>
          <p id="console-status">Press 'Run' to start a program.</p>
        </div>
      </div>
      <div id="console-canvas"></div>
      <div id="console-output"></div>
    </div>
  </div>
`;

export async function mountEditor(containerElement) {
  if (!containerElement) {
    throw new Error('mountEditor requires a valid DOM container element.');
  }

  // 1. Inject HTML into the DOM before creating the Editor instance
  containerElement.innerHTML = EDITOR_HTML;

  // 2. Configure Monaco workers
  window.MonacoEnvironment = {
    getWorker(_, label) {
      if (label === 'typescript' || label === 'javascript') {
        return new tsWorker();
      }
      return new editorWorker();
    }
  };

  // 3. Configure Emscripten Module
  window.Module = {
    ...(window.Module || {}),
    locateFile(path) {
      if (path.endsWith('.wasm')) return cythWasmUrl;
      return path;
    },
    printErr(error) {
      console.error(error);
      if (window.Module?.editor?.editorConsole) {
        window.Module.editor.editorConsole.stderr += `${error}\n`;
      }
    },
    async onRuntimeInitialized() {
      window.Module.editor.init();
    }
  };

  // 4. Instantiate Editor against the mounted DOM
  const editorInstance = setupEditor();

  // 5. Load cyth.js once, or re-init if WASM runtime has already booted
  if (!cythLoaded) {
    cythLoaded = true;
    const scriptEl = document.createElement('script');
    scriptEl.src = cythScriptUrl;
    scriptEl.defer = true;
    document.body.appendChild(scriptEl);
  } else if (window.Module?.calledRun) {
    editorInstance.init();
  }

  return () => {
    editorInstance.dispose();
    containerElement.innerHTML = '';
  };
}