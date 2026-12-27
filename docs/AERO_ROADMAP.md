# AERO Development Roadmap (`v0.2.0`)

- **Phase 1 — Compiler Foundation**: Complete (`aero_diagnostics`, `aero_lexer`, `aero_ast`, `aero_parser`, `aero_types`, `aero_semantic` with compile-time generic monomorphization, optionals `T?`, function types, `for..in`, `match`, `$"..."`).
- **Phase 2 — Native Code Generation**: Complete (`aero_ir`, `aero_optimizer`, `aero_codegen` emitting LLVM 23 IR -> x86_64 COFF `.obj`).
- **Phase 3 — Native Binary**: Complete (`aero_linker` producing verified Windows PE32+ Console EXE, GUI EXE, and C-ABI DLL + `.ico` resource embedding).
- **Phase 4 — Performance**: Complete for `v0.2.0` (`-O3`, vectorization, inline contiguous arrays, algebraic/strength-reduction passes, ThinLTO `lto = true`, single-thread + 4-thread parallel C++ benchmarks). Next: automatic RAII deterministic `drop` & borrow/move checker, explicit SIMD intrinsics.
- **Phase 5 — Standard Library**: Complete (`20/20` namespaces implemented and tested: `math`, `time`, `random`, `string`, `filesystem`, `system`, `memory`, `process`, `ui`, `collections`, `json`, `thread`, `network`, `database`, `graphics`, `keyboard`, `mouse`, `hardware`, `audio`, `debug`).
- **Phase 6 — ARC Build System**: Complete (`arc_lexer`, `arc_parser`, `arc_validator`, `arc_builder`, `include` directory resolution, `lto`, and FNV-1a incremental build cache).
- **Phase 7 — Native UI**: Complete for `v0.2.0` (DPI-aware Win32 window, menu, tabs, panel, row/column layout, text, button callbacks, input, checkbox, slider, progress bar, dropdown, BMP image, and live getters/setters).
- **Phase 8 — AERO Studio & Installer**: Complete for `v0.2.0` (VS Code extension with formatter, signature help, find references, rename, semantic tokens + `installer/install-aero.ps1`). Awaiting user-supplied official logo for `assets/branding/`.
- **Phase 9 — Advanced Features**: Native Debugger (CodeLLDB/DAP) and Visual Drag-and-Drop UI Designer.
- **Phase 10 — Future**: Standalone `.obj`, `.sys`, `.arh` hardware modules, and Linux x86_64 ELF target.
