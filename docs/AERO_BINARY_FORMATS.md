# AERO Binary Formats Specification

## Supported in `v0.1` (Windows x86_64 PE32+)

### 1. Native Windows PE Executable (`.exe`)
- Machine: `0x8664` (`IMAGE_FILE_MACHINE_AMD64`)
- Magic: `0x020B` (PE32+ 64-bit)
- **Console Mode** (`mode = "console"`): `/SUBSYSTEM:CONSOLE` (subsystem `3`), entry `@main`.
- **GUI Mode** (`mode = "gui"`): `/SUBSYSTEM:WINDOWS` (subsystem `2`), entry `@WinMain` — spawns zero console window.
- **Icon Resource**: Optional `.ico` compiled to `.res` via `llvm-rc.exe` / Windows SDK `rc.exe` and linked into `.rsrc`.

### 2. Native Windows PE Dynamic-Link Library (`.dll`)
- Characteristics: `IMAGE_FILE_DLL` (`0x2000`)
- Linked with `/DLL` and emits companion import library (`.lib`).
- Every `export function` uses LLVM `dllexport` and standard Win64 C ABI, verified via `dumpbin /EXPORTS` and live C++ `LoadLibraryA` + `GetProcAddress` interop tests.

## Post-Link Binary Verification
`aero_linker::verify_pe_binary` parses raw `MZ` / `PE\0\0` / COFF / OptionalHeader bytes after every link to guarantee authentic x86_64 PE binaries.

## Reserved Future Formats
- `.obj` standalone object emission (Phase 10)
- `.sys` kernel driver target (Phase 10)
- `.arh` hardware module format (Phase 10)
