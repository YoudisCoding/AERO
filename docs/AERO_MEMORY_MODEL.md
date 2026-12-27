# AERO Memory Model

## Design Principles
- **No Garbage Collector**: AERO has zero GC pauses and zero tracing collector runtime overhead.
- **Stack by Default**: Primitive values, structs, and map literals allocate on the stack (`alloca`), promoted into registers by LLVM.
- **Explicit Heap Buffers**: Dynamic arrays (`%aero.array`) manage a contiguous heap buffer (`{ ptr data, i64 len, i64 cap }`) with doubling growth.
- **Safe Default + Explicit `unsafe`**: Raw pointer dereferencing (`*ptr`) is rejected at compile time with `E307` unless enclosed inside an explicit `unsafe { ... }` block.

## Current Status & Next Steps
- Implemented in `v0.1`: Stack locals/structs, zero-GC execution, contiguous arrays, pointer types (`*T`) & address-of (`&x`), compile-time `unsafe` enforcement for raw dereference.
- Planned for Phase 4/9: Deterministic RAII `drop` hooks for owned heap buffers and compile-time move/borrow tracking.
