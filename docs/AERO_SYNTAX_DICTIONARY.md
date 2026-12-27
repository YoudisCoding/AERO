# AERO Syntax Dictionary (`v0.4.0`)

Complete English quick-reference for every syntax construct supported natively by the AERO LLVM 23 compiler. (See [AERO_TAM_SOZLUK.md](AERO_TAM_SOZLUK.md) for the full Turkish master dictionary.)

## Declarations & Modules
- Variables & Constants: `set x = 10`, `set x: int32 = 10`, `const MAX: int64 = 100`
- Type Aliases: `type Score = int64`, `export type Meter = float64`
- Functions: `function add(a: int, b: int) -> int { return a + b }`, `fn sq(x: int) -> int => x * x`
- Default Parameters: `fn greet(name: string = "AERO") { print(name) }`
- Structs & Generics: `struct Box<T> { value: T }`
- Struct Methods (`impl` or dot-syntax):
  ```aero
  impl Player {
      fn is_alive(self) -> bool => self.hp > 0
      fn heal(self, n: int32 = 10) -> Player { return Player { name: self.name, hp: self.hp + n } }
  }
  ```
- Enums: `enum State { Idle, Active, Done }`
- Multi-Namespace Import: `use math, string, crypto, ai`
- External Modules: `module calc = connect("modules/calc.ar")`
- DLL Export / C Extern: `export fn add(a: int32, b: int32) -> int32 => a + b` / `extern fn puts(s: string) -> int32`

## Control Flow & Ergonomics
- Conditionals: `if c { ... } elif c2 { ... } else if c3 { ... } else { ... }`
- Inline Expressions: `cond ? a : b` and `if c { a } elif c2 { b } else { d }`
- Natural Query Expressions (`is`):
  - Equality / Comparison: `is 2 * 2 = 4`, `is 2 * 2 not = 5`, `is 10 > 5`
  - Process / File / Value Predicates: `is ("chrome.exe") alive`, `is (task) running`, `is (task) dead`, `is ("a.txt") exists`, `is (x) even`, `is (x) odd`, `is (x) positive`, `is (arr) empty`, `is (opt) not null`, `is (x) int`
  - Custom Struct Predicates: `is (hero) alive` automatically invokes `Hero.alive(self)`, `Hero.is_alive(self)`, or reads `hero.alive`!
  - Standalone `is ...` statements automatically print `true` or `false`; inside `set`/`if`/`assert`/`print`, they evaluate to `bool`.
- Early-Exit Guard: `guard x > 0 else { return -1 }`
- LIFO Cleanup Defer: `defer { ai.gpt_free(gpt) }` or `defer graphics.close(win)`
- Pattern Matching: `match x { 1 | 2 | 3 => ..., 10..=20 => ..., Enum.Var => ..., _ => ... }`
- Loops:
  - `for i in 0..10 { ... }` (exclusive)
  - `for i in 1..=10 { ... }` (inclusive)
  - `for i in 10..=0 step -2 { ... }` (positive or negative step)
  - `for item in arr { ... }`
  - `loop (N) as i { ... }` and infinite `loop { ... break }`
  - `repeat N { ... }` and `repeat N as i { ... }`
  - `while cond { ... }` and `until cond { ... }`
- Pipe Operator: `val |> fn1() |> fn2(arg)` (desugars to `fn2(fn1(val), arg)`)
- Null Coalescing: `opt ?? fallback`
- Safe File Creation: `add file to: ("path/to/file.ar")`
- Unsafe Pointer Dereference: `unsafe { set v = *ptr }`

## Operators & Literals
- Arithmetic & Power: `+`, `-`, `*`, `/`, `%`, `**` (right-associative exact int & float power)
- Bitwise: `&`, `|`, `^`, `~`, `<<`, `>>`
- Logical: `and` / `&&`, `or` / `||`, `not` / `!`
- Compound & Inc/Dec: `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `|=`, `^=`, `<<=`, `>>=`, `x++`, `x--`
- Literals: `1_000`, `0xFF`, `0b1010_0101`, `0o755`, `2.5e3`, `"text"`, `$"interp {x}"`, `"""multi-line"""`, `'c'`, `true`, `false`, `null`

- Built-in Global Functions (Zero Import Needed):
  - `print(...)`, `input(prompt?) -> string`, `typeof(expr) -> string`, `sizeof(Type) -> int64`, `assert(cond, msg?)`
  - `min(a, b)`, `max(a, b)`, `abs(x)`, `len(x)`, `array_new(n)`, `is_null(x)`, `has_value(x)`
  - Volatile Bare-Metal MMIO: `poke8/16/32/64(addr, val)` and `peek8/16/32/64(addr)`

## Bare-Metal OS & Kernel Driver Syntax (`v0.4.0`)
- Bare-Metal Kernel Entry (`.iso`): `kernel fn main() { ... }`
- Windows Native Kernel Driver Entry (`.sys`): `driver fn DriverEntry(drv: *void, reg: *void) -> int32 { return 0 }`
- Interrupt Handler: `interrupt fn irq_handler() { ... }`
- Zero-Padding Hardware Structs: `packed struct IdtGate { ... }` (emits LLVM `<{ ... }>`)
- Inline x86_64 Assembly: `asm("cli")`, `asm("hlt")`, `asm("pause")`
- Freestanding Namespaces (Zero Runtime): `use cpu, vga, serial, ps2`
- ARC Targets: `file_type = "exe" | "dll" | "sys" | "obj" | "iso"` (+ `volume_label = "AERO_OS"`)
