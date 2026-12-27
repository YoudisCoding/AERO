# AERO Feature Status (Honest Implementation Matrix — `v0.2.0`)

Every entry below reflects **verified, compiled, and tested** capabilities only.

| Feature | Status | Verification |
|---|---|---|
| Rust 16-crate Compiler Workspace (zero external crates) | **Implemented** | `cargo build --release --workspace` (0 warnings, 0 errors) |
| Custom Lexer & Parser (`.ar`, `for..in`, `match`, `??`, `$"..."`) | **Implemented** | Unit tests + `V2MegaTest.exe` |
| Static Type Checker, Inference & Compile-Time Generics (`<T>`) | **Implemented** | Monomorphization unit tests + `Box<int64>`, `Box<float64>`, `max_of<T>` |
| True Optional (`T?`), `??`, `is_null`, `has_value` | **Implemented** | Verified `opt_none ?? 777 == 777` & `opt_zero ?? 777 == 0` |
| First-Class Function Types & Indirect Native Calls | **Implemented** | Verified `apply_op(fn_ref, 19, 23) == 42` |
| Typed SSA AERO IR + Custom Optimizer | **Implemented** | Const/branch folding, algebraic & shift strength reduction, DCE tests |
| LLVM 23.1.7 IR Codegen, ThinLTO (`lto = true`) & x86_64 `.obj` | **Implemented** | Disassembled `add` = 2 x86_64 instructions; ThinLTO flag wired |
| Windows PE32+ Console `.exe` | **Implemented** | Verified PE32+ x64 (`HelloAero.exe`, `FullTest.exe`, `V2MegaTest.exe`) |
| Windows PE32+ GUI `.exe` (`/SUBSYSTEM:WINDOWS`) | **Implemented** | Verified Subsystem `2` via `dumpbin /HEADERS` (`GuiApp.exe`, `GuiV2.exe`) |
| Windows PE32+ `.dll` (`dllexport` C ABI) | **Implemented** | Verified `dumpbin /EXPORTS` + C++ `LoadLibraryA`/`GetProcAddress` interop |
| `.ico` Resource Embedding (`llvm-rc`/`rc.exe`) | **Implemented** | Validated ICO magic header + resource compiler integration |
| ARC Build System + `include` Module Paths + Incremental Cache | **Implemented** | Unit tests + `5.10 ms` FNV-1a cache hit verified |
| Multi-Module `connect(...)` & Cycle Detection | **Implemented** | Tested (`modules/calculator.ar`, ARC `include` `math_extra.ar`) |
| All 20 Standard Library Namespaces | **Implemented** | `math`, `time`, `random`, `string`, `filesystem`, `system`, `memory`, `process`, `ui`, `collections`, `json`, `thread`, `network`, `database`, `graphics`, `keyboard`, `mouse`, `hardware`, `audio`, `debug` — all verified in `V2MegaTest.exe` |
| Full DPI-Aware Native Win32 UI (`ui` namespace) | **Implemented** | Window, Menu, Tabs, Panel, Row/Column layout, Text, Button callback, Input, Checkbox, Slider, Progress, Dropdown, BMP Image, live value getters/setters (`GuiV2.exe`) |
| `add file to: (...)` Safe File Creation | **Implemented** | Tested non-destructive creation |
| C++ vs AERO Real Benchmarks (1-Thread & 4-Thread) | **Measured** | 4 single-thread benchmarks + 4-thread parallel benchmark (`27.82 ms` vs `30.94 ms`) |
| AERO Studio VS Code Extension (`aero-studio/` `v0.2.0` + `.vsix` + `install-aero-studio.bat`) | **Implemented** | Syntax, snippets, IntelliSense (20 namespaces), Hover, Signature Help, Formatter, Go to Def, Find References, Rename, Semantic Tokens, Problems, Explorer; verified `aero-studio-0.2.0.vsix` via VS Code CLI & isolated `.bat` tests |
| Windows NSIS Installer (`installer/aero-setup.nsi` -> `AERO-0.2.0-Setup-x64.exe`) | **Implemented** | Compiled with NSIS v3.13 (0 warnings, 3.46 MB LZMA GUI Setup EXE): compiler/runtime, safe PATH updater, non-blocking VS Code extension install, `.ar`/`.arc` HKCU associations, Start Menu & Uninstaller |
| Automatic Deterministic RAII `drop` & Borrow/Move Checker | **Planned** | Currently GC-free stack-first + explicit `unsafe` checks; automatic borrow/drop checker planned next |
| Native Debugger (DAP) & Visual Drag-and-Drop UI Designer | **Planned** | Phase 9 |
| `.obj`, `.sys`, `.arh`, Linux x86_64 ELF target | **Planned** | Phase 10 |
| Official AERO Logo (`assets/branding/`) | **Awaiting User Asset** | Folder prepared; no synthetic logo generated |
