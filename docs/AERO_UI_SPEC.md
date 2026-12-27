# AERO UI Specification (`v0.2.0`)

AERO's `ui` standard library compiles declarative UI blocks directly to native **DPI-aware Win32 API** calls (`user32.dll`, `gdi32.dll`, `comctl32.dll`) inside `aero_runtime.lib`, running under `/SUBSYSTEM:WINDOWS` with zero console window.

## Syntax Example
```aero
use ui
use graphics

function main() {
    ui.window("AERO Native Win32 UI v0.2") {
        ui.size(640, 480)
        ui.background("#1E222A")
        ui.menu("File")
        ui.menu("Help")
        ui.tabs("General, Settings, About")

        set lbl = ui.text("AERO Native Controls (DPI-Aware Win32)")
        ui.row()
        set inp = ui.input("Alex")
        ui.button("Apply") {
            print("Apply clicked")
        }
        ui.column()
        set chk = ui.checkbox("Enable Turbo Mode")
        set sld = ui.slider(0, 100, 65)
        set prg = ui.progress(75)
        set dd = ui.dropdown("Release (-O3), Debug (-O0), Size (-Oz)")
        set img = ui.image("build/banner.bmp", 96, 48)
        set pnl = ui.panel("Status Panel", 260, 60)
    }
}
```

## Implemented Controls & APIs (`v0.2.0`)
- **Window & Chrome**:
  - `ui.window(title) { ... }`: Calls `SetProcessDPIAware()` + `InitCommonControlsEx`, creates `WS_OVERLAPPEDWINDOW`, runs Win32 `GetMessageW`/`DispatchMessageW` event loop.
  - `ui.size(width, height)`: Sets window dimensions.
  - `ui.background("#RRGGBB")`: Creates native `GDI` solid brush and adapts static label text contrast automatically.
  - `ui.menu(label)`: Adds top-level native Win32 menu bar items (`CreateMenu` / `AppendMenuW`).
- **Layout**:
  - `ui.row()`: Switches flow layout to horizontal placement.
  - `ui.column()`: Switches flow layout back to vertical stacking.
- **Widgets (each returns an `int64` handle)**:
  - `ui.text(label)` (`STATIC`), `ui.button(label) { ... }` (compiled native `extern "C"` callback bound to `WM_COMMAND`).
  - `ui.input(placeholder)` (`EDIT`), `ui.checkbox(label)` (`BS_AUTOCHECKBOX`).
  - `ui.slider(min, max, initial)` (`msctls_trackbar32`), `ui.progress(percent)` (`msctls_progress32`).
  - `ui.dropdown(csv_items)` (`COMBOBOX` dropdown list), `ui.panel(title, w, h)` (`BS_GROUPBOX`).
  - `ui.tabs(csv_tabs)` (`SysTabControl32`), `ui.image(bmp_path, w, h)` (`SS_BITMAP` via `LoadImageW`).
- **Live State Getters & Setters**:
  - `ui.input_value(id) -> string`, `ui.slider_value(id) -> int64`, `ui.checkbox_value(id) -> bool`.
  - `ui.set_text(id, text)`, `ui.set_progress(id, percent)`.

## Planned (Phase 9)
Scroll View container, custom theme stylesheets, and Visual Drag-and-Drop UI Designer in AERO Studio.
