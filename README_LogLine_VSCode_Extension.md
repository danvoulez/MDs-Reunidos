# 🧩 LogLine VSCode Extension

A powerful Visual Studio Code extension for developing interfaces and contracts using the [LogLineOS](https://github.com/loglineos/logline) declarative runtime.  
Supports linting, syntax highlighting, simulation, validation, and visual span exploration — all within `.logline` files.

---

## ✨ Features

✅ Syntax highlighting for `.logline` files  
✅ Linting and validation based on LogLine schema  
✅ On-hover documentation for core fields (`type`, `component`, `operation`, etc)  
✅ Autocomplete for standard components and action types  
✅ Span Explorer: Navigate spans visually via TreeView  
✅ Simulation mode: Run `assert_`, `set_state`, `navigate`, etc  
✅ CLI integration with `logline validate` (if available on PATH)

---

## 📂 File Support

This extension activates on files with the `.logline` extension, supporting:

- `span` files (UI, contracts, observers, wasm runners, etc)
- `test` spans with assertions and conditions
- `theme` files with token definitions
- `env` and `config` files using LogLine structure

---

## 🚀 Quickstart

### 1. Install the extension

#### Option A: From VSCode Marketplace  
Coming soon…

#### Option B: Manually via `.vsix`
```bash
code --install-extension logline-0.3.0.vsix
```

### 2. Open any `.logline` file  
You’ll get syntax highlighting, linting, and span navigation automatically.

---

## 💻 Commands

Access via `Cmd+Shift+P` (Mac) or `Ctrl+Shift+P` (Windows/Linux):

- `LogLine: Validate Current File`
- `LogLine: Run Span Simulation`
- `LogLine: Reload Span Explorer`
- `LogLine: Open Theme Viewer` (soon)

---

## 🌈 Span Explorer

Click on the LogLine icon in the Activity Bar to:

- Navigate all spans in your workspace
- Run test spans (`assert_*`)
- View state transitions

---

## 🧠 Requirements

- [LogLine CLI](https://github.com/loglineos/logline) (optional for validation)
  - Install via: `brew install logline`
- `.logline` files in your workspace

---

## 📦 Development

Clone and install dependencies:

```bash
git clone https://github.com/loglineos/vscode-logline
cd vscode-logline
npm install
```

Run and test:

```bash
npm run watch
```

Package `.vsix`:

```bash
vsce package
```

---

## 📜 License

MIT — Maintained by [VoulezVous / LogLine Foundation](https://voulezvous.ai)