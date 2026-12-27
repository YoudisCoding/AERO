# AERO Optimization Guide (`v0.2.0`)

## Compilation Modes
| ARC Mode | AERO IR Passes | LLVM Backend Flags | Linker Flags |
|---|---|---|---|
| `debug` | Disabled | `-O0 -g` | `/DEBUG` |
| `release` | Constant Folding + Branch Simplification + Algebraic (`x * 0 -> 0`) + Power-of-2 Shift Strength Reduction (`x * 2/4/8/16 -> x << k`) + Unreachable Block Removal + DCE | `-O3 -fvectorize -fslp-vectorize` (+ `-flto=thin` when `lto = true`) | `/OPT:REF /OPT:ICF` |
| `size` | All AERO IR Passes | `-Oz` | `/OPT:REF /OPT:ICF` |

## Zero-Cost Lowering Patterns
1. **Compile-Time Monomorphization**: Generic structs (`Box<T>`) and functions (`max_of<T>`) specialize into concrete typed definitions before LLVM lowering—zero dynamic dispatch or boxing overhead.
2. **Register-Promoted Locals**: All `set` declarations emit `alloca` in the function entry block so LLVM `mem2reg` promotes variables cleanly into x86_64 general-purpose and XMM/YMM registers.
3. **Inline Contiguous Arrays**: `arr[i]` and `for item in arr` compile directly to LLVM `getelementptr inbounds %aero.array` + `load`/`store` with zero call overhead, enabling LLVM auto-vectorization (SIMD).
4. **Stack-Allocated Structs, Maps & Optionals**: Structs, map literals, and `T?` optionals (`{ i1, T }`) live on the stack with compile-time offsets.
5. **C-ABI Pure Functions**: Exported pure functions (e.g., `export function add(a: int32, b: int32) -> int32`) compile down to 2 machine instructions (`leal (%rcx,%rdx), %eax; retq`).
6. **Incremental Build Cache**: Unchanged projects short-circuit via FNV-1a fingerprinting (`192.45 ms` full compile → `5.10 ms` cache hit).

## Verified Real Benchmarks (`tests/benchmarks/`)
Measured on Windows x64 (`x86_64-pc-windows-msvc`, LLVM 23.1.7, MSVC 14.51):
- `loop_math(200M)` (1 thread): AERO `101.95 ms` vs Clang++ `-O3` `91.27 ms` vs MSVC `/O2` `84.94 ms` (`25500000000`)
- `fib_rec(40)` (1 thread): AERO `332.26 ms` vs Clang++ `-O3` `311.40 ms` vs MSVC `/O2` `523.94 ms` (`102334155`)
- `array_sum(5M x 10)` (1 thread): AERO **`29.00 ms`** vs Clang++ `-O3` `32.09 ms` vs MSVC `/O2` `34.65 ms` (`25574847680`)
- `mandelbrot(800x800)` (1 thread): AERO `50.19 ms` vs Clang++ `-O3` `47.43 ms` vs MSVC `/O2` `50.70 ms` (`16487481`)
- `mt_bench(200M, 4 OS threads)`: AERO **`27.82 ms`** vs Clang++ `-O3` `30.94 ms` (`25500000000`, binary `305,664 B`)
