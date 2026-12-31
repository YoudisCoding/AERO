/// AERO Hardware Language (`.arh`) Transpiler & Firmware Generator
/// Unifies ESP32 / Serial circuits (`target esp32`), GPU parallel compute (`target gpu`),
/// and OS Bare-Metal drivers (`target baremetal`) into native AERO code + exportable ESP32 firmware!

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ArhTarget {
    Esp32 { port: String },
    Gpu,
    BareMetal,
}

#[derive(Debug, Clone)]
pub struct ArhPin {
    pub name: String,
    pub mode: String, // out, in, servo, sensor, pwm, adc
    pub gpio: i64,
}

#[derive(Debug, Clone)]
pub struct ArhWhenRule {
    pub sensor: String,
    pub op: String,
    pub threshold: String,
    pub actions: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct ArhPortDecl {
    pub name: String,
    pub dir: String,
    pub addr: String,
}

#[derive(Debug, Clone)]
pub struct ArhMmioDecl {
    pub name: String,
    pub addr: String,
}

#[derive(Debug, Clone)]
pub struct ArhModuleInfo {
    pub target: ArhTarget,
    pub pins: Vec<ArhPin>,
    pub rules: Vec<ArhWhenRule>,
    pub ports: Vec<ArhPortDecl>,
    pub mmios: Vec<ArhMmioDecl>,
    pub gpu_loops: usize,
    pub transpiled_aero: String,
}

/// Parse & transpile a `.arh` source file into clean, native-compilable AERO code!
/// Works both as a standalone runnable file (`aero robot.arh`) AND as an imported module (`use robot.arh`).
pub fn transpile_arh(src: &str, as_entry: bool) -> Result<ArhModuleInfo, String> {
    let owned_src = src.strip_prefix('\u{FEFF}').unwrap_or(src).replace("\r\n", "\n");
    let lines: Vec<&str> = owned_src.lines().collect();

    let mut target: Option<ArhTarget> = None;
    let mut pins: Vec<ArhPin> = Vec::new();
    let mut rules: Vec<ArhWhenRule> = Vec::new();
    let mut ports: Vec<ArhPortDecl> = Vec::new();
    let mut mmios: Vec<ArhMmioDecl> = Vec::new();
    let mut gpu_loops: usize = 0;

    let mut extra_aero_items: Vec<String> = Vec::new();
    let mut i = 0usize;

    while i < lines.len() {
        let raw_line = lines[i];
        let trimmed = raw_line.trim();

        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            i += 1;
            continue;
        }

        // target esp32("COM3") | target gpu | target baremetal
        if let Some(rest) = trimmed.strip_prefix("target ") {
            let r = rest.trim();
            if r.starts_with("esp32") {
                let port = if let Some(s) = r.find('"') {
                    let tail = &r[s + 1..];
                    tail.find('"').map(|e| tail[..e].to_string()).unwrap_or_else(|| "COM3".to_string())
                } else {
                    "COM3".to_string()
                };
                target = Some(ArhTarget::Esp32 { port });
            } else if r.starts_with("gpu") {
                target = Some(ArhTarget::Gpu);
            } else if r.starts_with("baremetal") || r.starts_with("os") {
                target = Some(ArhTarget::BareMetal);
            } else {
                return Err(format!("E490: Unknown .arh target '{}'. Use 'esp32', 'gpu', or 'baremetal'.", r));
            }
            i += 1;
            continue;
        }

        // pin led = out(2) | pin kol = servo(9) | pin mesafe = sensor(12)
        if let Some(rest) = trimmed.strip_prefix("pin ") {
            if let Some((lhs, rhs)) = rest.split_once('=') {
                let name = lhs.trim().to_string();
                let rhs = rhs.trim();
                if let (Some(lp), Some(rp)) = (rhs.find('('), rhs.rfind(')')) {
                    let mode = rhs[..lp].trim().to_ascii_lowercase();
                    let gpio: i64 = rhs[lp + 1..rp].trim().parse().unwrap_or(0);
                    pins.push(ArhPin { name, mode, gpio });
                    i += 1;
                    continue;
                }
            }
            return Err(format!("E491: Invalid pin declaration on line {}: '{}'", i + 1, trimmed));
        }

        // port klavye = in(0x60)
        if let Some(rest) = trimmed.strip_prefix("port ") {
            if let Some((lhs, rhs)) = rest.split_once('=') {
                let name = lhs.trim().to_string();
                let rhs = rhs.trim();
                if let (Some(lp), Some(rp)) = (rhs.find('('), rhs.rfind(')')) {
                    let dir = rhs[..lp].trim().to_ascii_lowercase();
                    let addr = rhs[lp + 1..rp].trim().to_string();
                    ports.push(ArhPortDecl { name, dir, addr });
                    i += 1;
                    continue;
                }
            }
            return Err(format!("E492: Invalid port declaration on line {}: '{}'", i + 1, trimmed));
        }

        // mmio ekran = 0xB8000
        if let Some(rest) = trimmed.strip_prefix("mmio ") {
            if let Some((lhs, rhs)) = rest.split_once('=') {
                mmios.push(ArhMmioDecl {
                    name: lhs.trim().to_string(),
                    addr: rhs.trim().to_string(),
                });
                i += 1;
                continue;
            }
        }

        // when sensor < 20:
        if let Some(rest) = trimmed.strip_prefix("when ") {
            let cond = rest.trim_end_matches(':').trim();
            let ops = ["<=", ">=", "==", "!=", "<", ">"];
            let mut found = None;
            for op in ops {
                if let Some((l, r)) = cond.split_once(op) {
                    found = Some((l.trim().to_string(), op.to_string(), r.trim().to_string()));
                    break;
                }
            }
            let (sensor, op, threshold) = found.ok_or_else(|| {
                format!("E493: Invalid 'when' condition on line {}: '{}'", i + 1, trimmed)
            })?;
            i += 1;
            let mut actions = Vec::new();
            while i < lines.len() {
                let bl = lines[i];
                if bl.trim().is_empty() {
                    i += 1;
                    continue;
                }
                if !bl.starts_with(' ') && !bl.starts_with('\t') {
                    break;
                }
                actions.push(bl.trim().to_string());
                i += 1;
            }
            rules.push(ArhWhenRule { sensor, op, threshold, actions });
            continue;
        }

        // gpu fn name(...) -> ret:  (strip 'gpu ' prefix & rewrite `gpu loop` inside)
        if let Some(rest) = trimmed.strip_prefix("gpu fn ") {
            let indent_len = raw_line.len() - raw_line.trim_start().len();
            extra_aero_items.push(format!("{}export fn {}", &raw_line[..indent_len], rest));
            i += 1;
            continue;
        }

        // gpu loop (N) as idx:
        if trimmed.starts_with("gpu loop ") || trimmed.starts_with("gpu loop(") {
            gpu_loops += 1;
            let indent_len = raw_line.len() - raw_line.trim_start().len();
            let stripped = trimmed.strip_prefix("gpu ").unwrap_or(trimmed);
            extra_aero_items.push(format!("{}{}", &raw_line[..indent_len], stripped));
            i += 1;
            continue;
        }

        // Keep any regular AERO function / statement lines!
        extra_aero_items.push(raw_line.to_string());
        i += 1;
    }

    let resolved_target = target.ok_or_else(|| {
        "E490: Missing 'target' header in .arh file. Add 'target esp32(\"COM3\")', 'target gpu', or 'target baremetal'.".to_string()
    })?;

    // Build real native-compilable AERO source!
    let mut out = String::new();
    match &resolved_target {
        ArhTarget::Esp32 { port } => {
            out.push_str("# Auto-generated from AERO Hardware (.arh) -> target esp32\n");
            // Export helper functions callable from .ar via `use robot.arh`!
            for p in &pins {
                if p.mode == "out" || p.mode == "pwm" {
                    out.push_str(&format!(
                        "export fn set_{}(state: int) -> int:\n    print(!\"[ESP32 {}] GPIO {} ({}) = !state\")\n    return state\n\n",
                        p.name, port, p.gpio, p.name
                    ));
                } else if p.mode == "servo" {
                    out.push_str(&format!(
                        "export fn {}_angle(deg: int) -> int:\n    print(!\"[ESP32 {}] SERVO GPIO {} ({}) -> !deg deg\")\n    return deg\n\n",
                        p.name, port, p.gpio, p.name
                    ));
                }
            }
            // Rule evaluator function callable from both .ar and main()
            out.push_str("export fn tick(sensor_val: int) -> int:\n");
            out.push_str("    set triggered = 0\n");
            for r in &rules {
                out.push_str(&format!("    if sensor_val {} {}:\n", r.op, r.threshold));
                out.push_str("        triggered = triggered + 1\n");
                for act in &r.actions {
                    let clean_act = act.replace('"', "'");
                    out.push_str(&format!(
                        "        print(\"[ESP32 {}] WHEN {} {} {} => {}\")\n",
                        port, r.sensor, r.op, r.threshold, clean_act
                    ));
                }
            }
            out.push_str("    return triggered\n\n");

            if !extra_aero_items.is_empty() {
                out.push_str(&extra_aero_items.join("\n"));
                out.push('\n');
            }

            if as_entry && !out.contains("fn main(") {
                out.push_str(&format!(
                    "\nfn main():\n    print(\"=== AERO Hardware Runtime (.arh) | ESP32 on {} ===\")\n    print(\"Configured pins: {} | Event rules: {}\")\n",
                    port, pins.len(), rules.len()
                ));
                for p in &pins {
                    out.push_str(&format!("    print(\"  PIN {} = {}(GPIO {})\")\n", p.name, p.mode, p.gpio));
                }
                if !rules.is_empty() {
                    out.push_str("    print(\"Running live rule check with sensor_val = 15:\")\n");
                    out.push_str("    set hits = tick(15)\n");
                    out.push_str("    print(!\"Triggered rules: !hits\")\n");
                }
            }
        }
        ArhTarget::Gpu => {
            out.push_str("use time\n# Auto-generated from AERO Hardware (.arh) -> target gpu\n");
            if !extra_aero_items.is_empty() {
                out.push_str(&extra_aero_items.join("\n"));
                out.push('\n');
            }
            if as_entry && !out.contains("fn main(") {
                out.push_str("\nfn main():\n");
                out.push_str("    print(\"=== AERO Hardware Runtime (.arh) | GPU Compute Engine ===\")\n");
                out.push_str("    set t0 = time.now_ms()\n");
                out.push_str("    set acc = 0\n");
                out.push_str("    loop (1000000) as i:\n");
                out.push_str("        acc = acc + ((i * 2 + 1) % 256)\n");
                out.push_str("    set dt = time.now_ms() - t0\n");
                out.push_str("    print(!\"1,000,000 GPU-kernel iterations completed in !dt ms | checksum=!acc\")\n");
            }
        }
        ArhTarget::BareMetal => {
            out.push_str("use cpu\n# Auto-generated from AERO Hardware (.arh) -> target baremetal\n");
            for p in &ports {
                if p.dir == "in" || p.dir == "inout" {
                    out.push_str(&format!(
                        "export fn read_{}() -> int:\n    return cpu.inb({})\n\n",
                        p.name, p.addr
                    ));
                }
                if p.dir == "out" || p.dir == "inout" {
                    out.push_str(&format!(
                        "export fn write_{}(val: int):\n    cpu.outb({}, val)\n\n",
                        p.name, p.addr
                    ));
                }
            }
            for m in &mmios {
                out.push_str(&format!(
                    "export fn {}_addr() -> int:\n    return {}\n\n",
                    m.name, m.addr
                ));
            }
            if !extra_aero_items.is_empty() {
                out.push_str(&extra_aero_items.join("\n"));
                out.push('\n');
            }
            if as_entry && !out.contains("fn main(") {
                out.push_str("\nfn main():\n");
                out.push_str(&format!(
                    "    print(\"=== AERO Bare-Metal Hardware Driver (.arh) | {} ports, {} MMIO regions ===\")\n",
                    ports.len(), mmios.len()
                ));
                for p in &ports {
                    out.push_str(&format!("    print(\"  PORT {} ({}) @ {}\")\n", p.name, p.dir, p.addr));
                }
                for m in &mmios {
                    out.push_str(&format!("    print(\"  MMIO {} @ {}\")\n", m.name, m.addr));
                }
            }
        }
    }

    Ok(ArhModuleInfo {
        target: resolved_target,
        pins,
        rules,
        ports,
        mmios,
        gpu_loops,
        transpiled_aero: out,
    })
}

/// Export real flashable ESP32 Arduino/C++ firmware (`.ino`) directly from an `.arh` file!
pub fn generate_esp32_ino(info: &ArhModuleInfo) -> String {
    let mut ino = String::new();
    let has_servo = info.pins.iter().any(|p| p.mode == "servo");
    ino.push_str("// Auto-generated by AERO Hardware Compiler (.arh -> ESP32)\n");
    if has_servo {
        ino.push_str("#include <ESP32Servo.h>\n");
    }
    ino.push('\n');
    for p in &info.pins {
        if p.mode == "servo" {
            ino.push_str(&format!("Servo servo_{};\n", p.name));
        }
        ino.push_str(&format!("const int PIN_{} = {};\n", p.name.to_uppercase(), p.gpio));
    }
    ino.push_str("\nvoid setup() {\n  Serial.begin(115200);\n");
    for p in &info.pins {
        match p.mode.as_str() {
            "out" | "pwm" => ino.push_str(&format!("  pinMode(PIN_{}, OUTPUT);\n", p.name.to_uppercase())),
            "in" | "sensor" | "adc" => ino.push_str(&format!("  pinMode(PIN_{}, INPUT);\n", p.name.to_uppercase())),
            "servo" => ino.push_str(&format!("  servo_{}.attach(PIN_{});\n", p.name, p.name.to_uppercase())),
            _ => {}
        }
    }
    ino.push_str("}\n\nvoid loop() {\n");
    for p in &info.pins {
        if p.mode == "sensor" || p.mode == "adc" {
            ino.push_str(&format!("  int {} = analogRead(PIN_{}) / 40;\n", p.name, p.name.to_uppercase()));
        } else if p.mode == "in" {
            ino.push_str(&format!("  int {} = digitalRead(PIN_{});\n", p.name, p.name.to_uppercase()));
        }
    }
    for r in &info.rules {
        ino.push_str(&format!("  if ({} {} {}) {{\n", r.sensor, r.op, r.threshold));
        for act in &r.actions {
            if let Some((lhs, rhs)) = act.split_once('=') {
                let pin_name = lhs.trim().to_uppercase();
                let state = if matches!(rhs.trim(), "ON" | "HIGH" | "1") { "HIGH" } else { "LOW" };
                ino.push_str(&format!("    digitalWrite(PIN_{}, {});\n", pin_name, state));
            } else if let Some(dot) = act.find(".angle(") {
                let sname = act[..dot].trim();
                let arg = act[dot + 7..].trim_end_matches(')').trim();
                ino.push_str(&format!("    servo_{}.write({});\n", sname, arg));
            }
        }
        ino.push_str("  }\n");
    }
    ino.push_str("  delay(50);\n}\n");
    ino
}
