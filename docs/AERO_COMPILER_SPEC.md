# AERO Compiler Architecture Specification

## Crate Responsibilities
| Crate | Responsibility |
|---|---|
| `aero_diagnostics` | Structured error reporting (`E001..E899`) with file, line, column, description, suggestion |
| `aero_lexer` | Custom character-by-character scanner for `.ar` files |
| `aero_ast` | Typed Abstract Syntax Tree representation |
| `aero_parser` | Recursive descent + Pratt precedence expression parser |
| `aero_types` | Static type definitions, assignability rules, LLVM type mapping |
| `aero_semantic` | Recursive module loader (with ARC `include` dirs), cycle detector, compile-time generic monomorphizer, symbol resolver, static type checker (20 stdlib namespaces) |
| `aero_ir` | Typed SSA/CFG AERO IR + AST lowering (optionals, indirect calls, `match`, `for..in`, string interpolation, map structs, UI callbacks) |
| `aero_optimizer` | AERO IR passes: constant folding, algebraic & power-of-2 shift strength reduction, constant branch folding, unreachable block & dead instruction elimination |
| `aero_codegen` | Verified LLVM 23 IR emitter (`.ll`) + invocation of LLVM backend (`clang -x ir -c`, optional ThinLTO) -> COFF `.obj` |
| `aero_linker` | Auto-discovery of `lld-link` / `rust-lld` / MSVC `link.exe`, SDK/CRT/comctl32 libpaths, `.ico` resource compilation via `llvm-rc`/`rc.exe`, and binary PE32+ verification |
| `aero_runtime` | Modular native static library (`aero_runtime.lib`) exporting C-ABI runtime helpers for all 20 stdlib namespaces & DPI-aware Win32 UI |
| `arc_*` | Dedicated `.arc` build config lexer, parser, validator, ThinLTO/include config, and FNV-1a incremental cache build orchestrator |
| `aero_cli` | `aero.exe` command-line driver (`build`, `run`, `check`, `clean`, `version`, `help`) |

## Zero-Interpreter Guarantee
Even `aero run file.ar` runs the complete compiler pipeline to emit a native Windows PE32+ `.exe` in the OS temp cache and executes the native binary directly.
