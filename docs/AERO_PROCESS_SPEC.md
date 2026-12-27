# AERO Process & Memory Inspection Specification

AERO provides safe, read-only process metadata APIs under the `memory` and `process` namespaces (`runtime/core/src/lib.rs`).

## Security Policy
- Uses standard documented Win32 `CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS)` + `Process32FirstW` / `Process32NextW`.
- Strictly read-only process discovery and metadata inspection.
- No unauthorized memory tampering, code injection, or privilege/access-control bypasses are permitted or implemented.

## Implemented APIs (`v0.2.0`)
- `memory.get(process_name: string) -> bool`: Searches active processes by executable filename and records its PID.
- `memory.pid() -> int64`: Returns matched PID or `-1` if not found.
- `memory.is_running() -> bool`: Returns `true` if a running process was matched.
- `memory.status() -> string`: Returns `"running"` or `"not_found"`.
- `memory.info() -> string`: Returns `"process=<name> pid=<id>"`.
- `process.exists(name: string) -> bool`
- `process.current_pid() -> int64`
- `process.list() -> string`: Returns newline-separated `pid:exe_name` entries.
- `process.start(program: string, args: string) -> int64`: Safely launches a child process using standard OS APIs and returns its PID (or `-1` on failure).
