# AERO AI & Contributor Reference

Quick technical summary for tools and contributors working on the AERO compiler:

- **Workspace Root**: `AERO/Cargo.toml` (16 Rust crates, zero external crate dependencies, Rust edition 2021).
- **Build Compiler & Runtime**:
  - Ensure MSVC `bin/Hostx64/x64`, `lib/x64`, Windows SDK `um/x64` + `ucrt/x64`, and LLVM `C:\Program Files\LLVM\bin` are available.
  - Run `cargo build --release --workspace` -> produces `target/release/aero.exe` and `target/release/aero_runtime.lib`.
- **Compilation Pipeline**:
  1. `aero_lexer::Lexer::tokenize`
  2. `aero_parser::Parser::parse_program`
  3. `aero_semantic::SemanticAnalyzer::analyze_file` (loads connected modules, checks cycles, checks types)
  4. `aero_ir::IrLowerer::lower`
  5. `aero_optimizer::optimize_module`
  6. `aero_codegen::LlvmEmitter::emit` + `compile_llvm_ir_to_object` (LLVM 23 backend via `clang -x ir -c`)
  7. `aero_linker::link_pe_binary` (`lld-link` / `rust-lld` / `link.exe` + PE32+ verification)
- **Strict Rules**:
  - Never add an interpreter fallback.
  - Never fabricate logos (`assets/branding/` awaits user-supplied master image).
  - Never document unimplemented functions as implemented; update `AERO_FEATURE_STATUS.md` after every change.
