# AERO Error Code Reference

All diagnostics follow the standard format:
```text
AERO ERROR E###

File: <path>
Line: <line>
Column: <column>

Description:
<reason>

Suggestion:
<fix>
```

| Code | Category | Meaning |
|---|---|---|
| `E001` | Semantic | Undefined variable or symbol |
| `E002` | Semantic | Forbidden `show` usage (use `print`) |
| `E101`–`E106` | Lexer | Unexpected character, unterminated comment/string/char, invalid numeric literal |
| `E201`–`E206` | Parser | Syntax errors, invalid `export` target, invalid trailing block, unexpected token |
| `E301` | Type | Type mismatch in declaration, assignment, or call argument |
| `E302` | Type | Wrong argument count in function call |
| `E303` | Type | Return type mismatch or missing return value |
| `E304` | Semantic | Duplicate function definition |
| `E305` | Semantic | Circular module `connect(...)` dependency |
| `E306` | Semantic | Accessing non-exported symbol or unreadable module file |
| `E307` | Semantic | Raw pointer dereference outside `unsafe { ... }` block |
| `E308`–`E318` | Type/Semantic | Unknown namespace, unknown type, non-bool condition, invalid `break`/`continue`, unknown field/std call |
| `E401`–`E403` | Codegen | Unresolved call target, invalid field lowering, unimplemented stdlib call |
| `E501`–`E505` | Codegen | LLVM IR write error, missing LLVM backend (`clang.exe`), LLVM backend compilation failure |
| `E601`–`E610` | Linker | Missing resource compiler / linker, icon resource failure, link error, PE verification failure |
| `E701`–`E704` | Runtime | `add file to:` empty path, existing file protection, directory/file creation failure |
| `E800`–`E820` | Build (ARC) | ARC syntax error, missing required key, duplicate/unknown key, invalid `file_type`/`mode`/`optimization`/`target`, extension mismatch, invalid `.ico` header, missing source/include dir |
