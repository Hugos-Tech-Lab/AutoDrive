<script lang="ts">
  const srcdoc = `<!DOCTYPE html>
<html>
<head>
  <meta charset="utf-8" />
  <base href="/" />
  <link rel="preconnect" href="https://fonts.googleapis.com">
  <link rel="preconnect" href="https://fonts.gstatic.com" crossorigin>
  <link rel="preload" href="worker.js" as="fetch" type="text/javascript" crossorigin="anonymous" />
  <link rel="preload"
    href="https://fonts.googleapis.com/css2?family=Open+Sans:ital,wght@0,300..800;1,300..800&display=swap" as="style"
    onload="this.onload=null;this.rel='stylesheet'">

  <style>
    :root {
      color-scheme: dark;
    }

    body {
      margin: 0;
      padding: 0;
      font-family: "Open Sans", sans-serif;
      background: black;
    }

    .monaco-aria-container {
      display: none;
    }

    .editor-tab {
      font-size: 15px;
      display: flex;
      flex-direction: row;
      text-align: center;
      color: rgb(205, 205, 205);
      user-select: none;
      cursor: pointer;
      border-radius: 21px;
      padding: 5px 11px;
      height: 22px;
      margin-right: 6px;
    }

    .editor-tab:hover {
      background-color: #151515;
    }

    .editor-tab-active {
      background: #4d1c1c;
      color: white;
    }

    .editor-tab-active:hover {
      background: #6b2626;
    }

    .editor-tab-icon {
      margin: 0;
      font-size: 12px;
      margin-bottom: -1px;
      margin-right: 6px;
      font-weight: bold;
      color: rgb(255 255 255);
      display: flex;
      align-items: center;
      justify-content: center;
    }

    .editor-tab-delete {
      height: 9px;
      width: 9px;
      margin-left: 4px;
      margin-right: 4px;
      cursor: pointer;
    }

    .editor-tab-delete:hover {
      opacity: 0.8;
    }

    #dragger {
      height: 100vh;
      width: 5px;
      min-width: 5px;
      user-select: none;
      cursor: col-resize;
      background: #151515;
      border-left: 1px solid #232323;
      transition: background 0.2s;
    }

    #dragger:hover,
    #dragger:active {
      background: #f73b3b;
    }

    #wrapper {
      display: flex;
      flex-direction: row;
    }

    #editor-wrapper {
      display: flex;
      flex-direction: column;
      width: 50%;
    }

    #editor-tabs {
      display: flex;
      flex-direction: row;
      align-items: center;
      padding-left: 10px;
      height: 50px;
    }

    #editor-tabs-list {
      display: flex;
      flex-direction: row;
      align-items: center;
      width: 100%;
      height: 100%;
      overflow-x: hidden;
      scrollbar-width: none;
    }

    #editor-tabs-list:hover {
      overflow-x: auto;
    }

    #editor-tabs-buttons {
      display: flex;
      flex-direction: row;
      justify-content: center;
      align-items: center;
      height: 100%;
    }

    #editor-tabs-add-button {
      display: flex;
      align-items: center;
      justify-content: center;
      outline: 0;
      cursor: pointer;
      border: none;
      background: transparent;
      height: 32px;
      margin-right: 7px;
      border-radius: 5px;
    }

    #editor-tabs-add-button:hover {
      background-color: #212121;
    }

    #editor {
      height: calc(100vh - 51px);
      width: 100%;
    }

    #console {
      height: calc(100vh);
      overflow: auto;
      display: flex;
      flex-direction: column;
      width: 50%;
      box-sizing: border-box;
      background: #151515;
    }

    #console-topbar {
      display: flex;
      border-bottom: 1px solid #232323;
      padding: 0px 15px;
      margin-top: 15px;
      align-items: center;
      padding-bottom: 15px;
    }

    #console-topbar-left {
      flex: 1;
      display: flex;
      align-items: center;
      visibility: hidden;
      transition: opacity 0.1s;
      opacity: 0;
    }

    #console-action {
      font-family: "Open Sans", sans-serif;
      outline: none;
      align-items: center;
      justify-items: center;
      border: none;
      flex-direction: row;
      display: flex;
      padding: 10px 15px;
      background: #de3535;
      font-weight: 600;
      color: white;
      border-radius: 999px;
      cursor: pointer;
    }

    #console-action:hover {
      background: #f73b3b;
    }

    #console-action:disabled {
      background: #f65b5b;
    }

    #console-action span {
      margin-left: 8px;
    }

    #console-status {
      margin: 0;
      font-weight: 450;
      color: #e5e5e5;
      margin-left: 14px;
      line-height: 18px;
    }

    #console-output {
      white-space: pre-wrap;
      padding: 15px 20px;
      font-size: 15px;
      font-family: monospace;
      color: #d8d8d8;
      line-height: 23px;
      overflow: auto;
    }

    #console-output h1 {
      margin: 0;
    }

    #console-output a {
      color: #eaeaea;
      text-underline-offset: 5px;
    }

    #console-canvas {
      display: flex;
    }

    #console-canvas canvas {
      touch-action: none;
    }

    #console-canvas:has(canvas[height]:not([height="0"]):not([height="1"])) {
      padding: 20px;
      border-bottom: 1px solid #232323;
    }
  </style>
</head>
<body>
  <div id="wrapper">
    <div id="editor-wrapper">
      <div id="editor-tabs">
        <div id="editor-tabs-list"></div>
        <div id="editor-tabs-buttons">
          <button id="editor-tabs-add-button">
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
          <button id="console-action">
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

  <script>
    var Module = {
      printErr: function (error) {
        console.error(error);
        Module.editor.editorConsole.stderr += error + "\\n";
      },
      onRuntimeInitialized: async function () {
        const response = await fetch("worker.js");
        const code = await response.blob();
        const blobUrl = URL.createObjectURL(code);
        Module.editor.init(blobUrl);
      },
    };
  <\/script>
  <script type="text/javascript" src="cyth.js" defer><\/script>
</body>
</html>`;
</script>

<iframe title="Autodrive Playground" {srcdoc} class="playground-frame"></iframe>

<style>
  .playground-frame {
    width: 100%;
    height: 100%;
    min-height: 500px;
    border: none;
    display: block;
    background: black;
  }
</style>
