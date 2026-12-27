# ARC — AERO Build Configuration Specification (`v0.2.0`)

ARC (`.arc`) is AERO's dedicated build configuration language, parsed independently from `.ar` source code (`arc_lexer`, `arc_parser`, `arc_validator`, `arc_builder`).

## Keys
| Key | Required | Values / Type | Default |
|---|---|---|---|
| `source` | Yes | String path to entry `.ar` file | — |
| `output` | Yes | String path ending in `.exe` or `.dll` | — |
| `file_type` | Yes | `"exe"` \| `"dll"` (`"obj"` and `"sys"` reserved) | — |
| `mode` | No | `"console"` \| `"gui"` \| `"library"` | `"console"` for exe, `"library"` for dll |
| `icon` | No | Path to valid Windows `.ico` file (magic bytes verified) | None |
| `optimization` | No | `"debug"` \| `"release"` \| `"size"` | `"release"` |
| `lto` | No | `true` \| `false` (LLVM ThinLTO) | `false` |
| `target` | No | `"x86_64-pc-windows-msvc"` | `"x86_64-pc-windows-msvc"` |
| `include` | No | String or `["dir1", "dir2"]` (module search paths for `connect(...)`) | `[]` |
| `link` | No | String or `["lib1.lib", ...]` | `[]` |
| `debug_info` | No | `true` \| `false` | `true` in debug, `false` otherwise |
| `static_runtime` | No | `true` \| `false` | `true` |

## Incremental Build Cache (`v0.2.0`)
`arc_builder` computes a 64-bit FNV-1a fingerprint over the entry source, all connected module files, build flags (`optimization`, `lto`, `mode`, `file_type`, `icon`, `link`), and output existence, storing it in `.aero_intermediate/<output_stem>.cache`. When unchanged, rebuilds complete in **~5 ms** (`incremental cache hit`) without re-running LLVM codegen or linking.

## Validation Rules (`arc_validator`)
All errors report exact file, line, and column (`E800..E820`):
- Source file must exist.
- Output extension must match `file_type` (`.exe` vs `.dll`).
- `mode` must match `file_type` (`dll` requires `library`; `exe` requires `console` or `gui`).
- If `icon` is provided, file must exist, end with `.ico`, and contain valid ICO magic header `00 00 01 00`.
