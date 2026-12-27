# AERO Studio — Official VS Code Extension Specification (`v0.2.0`)

Location: `aero-studio/`  
VS Code Extension Package & Batch Installer: `aero-studio/aero-studio-0.2.0.vsix`, `aero-studio/install-aero-studio.bat`, `aero-studio/uninstall-aero-studio.bat`, `aero-studio/package-vsix.ps1`  
Windows NSIS Installer: `installer/aero-setup.nsi` -> `installer/dist/AERO-0.2.0-Setup-x64.exe` (rebuild via `installer/build-installer.bat`)

## Supported File Types
- `.ar` (`aero`) — AERO source files
- `.arc` (`aero-arc`) — ARC build configurations
- `.arh` (`aero-hw`) — Reserved for future hardware modules

## Implemented Features (`v0.2.0`)
- TextMate syntax highlighting grammars for `.ar` (including `for`, `in`, `match`, `??`, `..`, `=>`, `$"..."`) and `.arc` (including `lto`)
- Language configuration (auto-closing pairs, comments, indentation, folding)
- Snippets for AERO (`main`, `fn`, `exportfn`, `loop`, `uiwindow`, `module`) and ARC (`arc-exe`, `arc-gui`, `arc-dll`)
- IntelliSense autocomplete for AERO keywords, primitive types, all **20 stdlib namespaces & members**, and ARC keys/values
- Hover documentation for AERO types, all 20 stdlib namespaces, and ARC keys
- **Signature Help** (`SignatureHelpProvider`) for stdlib and user-defined functions
- **Document Formatter** (`DocumentFormattingEditProvider`) with brace-aware indentation
- **Go to Definition**, **Find All References** (`ReferenceProvider`), and **Rename Symbol** (`RenameProvider`)
- **Semantic Highlighting** (`DocumentSemanticTokensProvider`)
- Real-time Problems panel diagnostics via `aero check` on open & save
- Document symbols outline & AERO Project Explorer sidebar view
- Command Palette actions: Build, Run, Check, Clean, Create New Project

## Branding Integration
Once the user provides the official AERO logo in `assets/branding/logo-original.png`, generate `assets/branding/logo.png` and add `"icon": "../assets/branding/logo.png"` to `aero-studio/package.json` without modifying the logo design.
