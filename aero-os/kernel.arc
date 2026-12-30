// AERO-OS v0.2 — Frutiger Aero 8 MB Eco Graphical Operating System
// Produces a real 64-bit Long Mode VBE 800x600x32bpp bootable ISO 9660 / El Torito image.

source = "src/kernel.ar"
output = "build/AeroOS.iso"
file_type = "iso"
mode = "kernel_gui"
optimization = "size"
target = "x86_64-unknown-none-elf"
volume_label = "AERO_OS_V5"
