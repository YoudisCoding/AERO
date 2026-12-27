# AERO Language Specification (`v0.2.0`)

## 1. Philosophy
**Less Code. More Possibilities.** AERO combines concise, readable English-based syntax with strict compile-time static typing, compile-time generic monomorphization, and zero-interpreter LLVM native machine code generation.

## 2. Lexical Rules
- File extension: `.ar`
- Line comments: `// ...`
- Block comments: `/* ... */`
- Identifiers: `[A-Za-z_][A-Za-z0-9_]*`
- Reserved keywords: `set`, `function`, `export`, `extern`, `return`, `if`, `else`, `while`, `loop`, `for`, `in`, `match`, `as`, `break`, `continue`, `struct`, `enum`, `module`, `use`, `true`, `false`, `null`, `unsafe`, `and`, `or`, `not`.
- Contextual keywords (usable as normal identifiers elsewhere): `add`, `file`, `to`, `connect`.
- Operators & Tokens: `=>`, `..`, `??`, `$"..."` (interpolated string).
- Forbidden legacy identifier: `show` (rejected with `E002`; always use `print`).

## 3. Types
| AERO Type | Bit Width / Layout | LLVM IR Type |
|---|---|---|
| `int` / `int64` | 64-bit signed | `i64` |
| `int8` / `int16` / `int32` | 8 / 16 / 32-bit signed | `i8` / `i16` / `i32` |
| `uint8` (`byte`) / `uint16` / `uint32` / `uint64` | 8 / 16 / 32 / 64-bit unsigned | `i8` / `i16` / `i32` / `i64` |
| `float32` / `float64` | 32 / 64-bit IEEE-754 | `float` / `double` |
| `bool` | 1-bit boolean | `i1` |
| `char` | 32-bit Unicode scalar | `i32` |
| `string` | Null-terminated UTF-8 pointer | `ptr` |
| `void` | Unit return | `void` |
| `T[]`, `struct`, `enum`, `*T`, `&T` | Composite / pointer types | `%aero.array` / `%struct.*` / `i32` / `ptr` |
| `T?` (Optional) | Stack-allocated `{ i1 has_val, T val }` | `ptr` to `{ i1, T }` |
| `function(A, B) -> R` | First-class native function pointer | `ptr` (indirect `call`) |
| `Box<T>`, `fn<T>(...)` | Monomorphized at compile time | Concrete `%struct.Box__T` / `define ... @fn__T` |

## 4. Program Structure
Programs may define an explicit `function main()` or top-level statements (lowered into an implicit `aero_user_main` entry point). DLL targets export C-ABI symbols using `export function name(...) -> type`. Modules are linked at compile time with `module alias = connect("path.ar")`, searching both relative paths and ARC `include` directories.
