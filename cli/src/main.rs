use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

use aero_codegen::find_llvm_clang;
use aero_linker::discover_linker;
use aero_semantic::{arh, arl, SemanticAnalyzer};
use arc_builder::{build_from_arc, build_single_source, load_and_validate_arc, BuildReport};
use arc_validator::{ArcMode, ArcOptimization};

const VERSION: &str = "0.6.0";

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        print_help();
        return;
    }

    let exit_code = match args[0].as_str() {
        "version" | "--version" | "-v" => {
            print_version();
            0
        }
        "help" | "--help" | "-h" => {
            print_help();
            0
        }
        "studio" | "ide" => cmd_studio(&args[1..]),
        "build" => cmd_build(&args[1..]),
        "run" => cmd_run(&args[1..]),
        "check" => cmd_check(&args[1..]),
        "fix" => cmd_fix(&args[1..]),
        "build-lib" | "install-lib" => cmd_install_lib(&args[1..]),
        "check-lib" => cmd_check_lib(&args[1..]),
        "libs" => cmd_list_libs(),
        "hw" => cmd_hw(&args[1..]),
        "clean" => cmd_clean(&args[1..]),
        arg if arg.to_ascii_lowercase().ends_with(".arc") => cmd_build(&args),
        arg if arg.to_ascii_lowercase().ends_with(".arl") => cmd_check_lib(&args),
        arg if arg.to_ascii_lowercase().ends_with(".arh") => cmd_run(&args),
        arg if arg.to_ascii_lowercase().ends_with(".ar") => cmd_run(&args),
        other => {
            eprintln!("Unknown command '{}'. Run 'aero help' for usage.", other);
            1
        }
    };

    if exit_code != 0 {
        process::exit(exit_code);
    }
}

fn cmd_studio(args: &[String]) -> i32 {
    let exe_dir = env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| PathBuf::from("."));

    let candidates = [
        exe_dir.join("aero-ide").join("aero-studio.cmd"),
        PathBuf::from(r"C:\Users\Monster\AppData\Local\AERO\aero-ide\aero-studio.cmd"),
        PathBuf::from(r"C:\Users\Monster\.gemini\antigravity\scratch\AERO\aero-ide\aero-studio.cmd"),
    ];

    let Some(launcher) = candidates.into_iter().find(|p| p.is_file()) else {
        eprintln!("AERO Studio IDE launcher not found. Expected aero-ide\\aero-studio.cmd next to aero.exe.");
        return 1;
    };

    let mut cmd = Command::new("cmd");
    cmd.arg("/C").arg(&launcher);
    if let Some(folder) = args.first() {
        cmd.arg(folder);
    }
    match cmd.spawn() {
        Ok(_) => {
            println!("Launching AERO Studio IDE...");
            0
        }
        Err(e) => {
            eprintln!("Failed to launch AERO Studio IDE: {}", e);
            1
        }
    }
}

fn cmd_build(args: &[String]) -> i32 {
    let arc_path = if let Some(first) = args.first() {
        PathBuf::from(first)
    } else {
        PathBuf::from("build.arc")
    };

    match build_from_arc(&arc_path) {
        Ok(report) => {
            print_build_report(&report);
            0
        }
        Err(bag) => {
            eprintln!("{}", bag.render_all());
            1
        }
    }
}

fn cmd_run(args: &[String]) -> i32 {
    let Some(file) = args.first() else {
        eprintln!("Usage: aero run <file.ar | file.arh> [--debug|--release|--size]");
        return 1;
    };

    let mut opt = ArcOptimization::Release;
    for a in &args[1..] {
        match a.as_str() {
            "--debug" => opt = ArcOptimization::Debug,
            "--release" => opt = ArcOptimization::Release,
            "--size" => opt = ArcOptimization::Size,
            _ => {}
        }
    }

    let source = PathBuf::from(file);
    let canon = fs::canonicalize(&source).unwrap_or_else(|_| source.clone());
    let mut path_hash: u64 = 0xcbf29ce484222325;
    for &b in canon.to_string_lossy().as_bytes() {
        path_hash ^= b as u64;
        path_hash = path_hash.wrapping_mul(0x100000001b3);
    }
    let stem = source
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("aero_temp");
    let temp_dir = env::temp_dir().join("aero_run_cache");
    let exe_path = temp_dir.join(format!("{}_{:08x}.exe", stem, path_hash as u32));

    // Native compilation only — NEVER interprets source!
    let report = match build_single_source(&source, &exe_path, ArcMode::Console, opt) {
        Ok(r) => r,
        Err(bag) => {
            eprintln!("{}", bag.render_all());
            return 1;
        }
    };

    let status = match Command::new(&report.output_path).status() {
        Ok(s) => s,
        Err(e) => {
            eprintln!(
                "Failed to execute compiled native binary '{}': {}",
                report.output_path.display(),
                e
            );
            return 1;
        }
    };

    status.code().unwrap_or(1)
}

fn cmd_check(args: &[String]) -> i32 {
    let Some(file) = args.first() else {
        eprintln!("Usage: aero check <file.ar | file.arl | file.arh | build.arc>");
        return 1;
    };

    let lower = file.to_ascii_lowercase();
    let path = Path::new(file);
    if lower.ends_with(".arc") {
        match load_and_validate_arc(path) {
            Ok(cfg) => {
                println!(
                    "ARC CHECK OK: '{}' -> '{}' ({:?}, {:?}, {:?})",
                    cfg.source.display(),
                    cfg.output.display(),
                    cfg.file_type,
                    cfg.mode,
                    cfg.optimization
                );
                0
            }
            Err(bag) => {
                eprintln!("{}", bag.render_all());
                1
            }
        }
    } else if lower.ends_with(".arl") {
        cmd_check_lib(args)
    } else {
        match SemanticAnalyzer::analyze_file(path) {
            Ok(proj) => {
                println!(
                    "AERO CHECK OK: {} module(s), {} function(s), {} struct(s).",
                    proj.modules.len(),
                    proj.functions.len(),
                    proj.structs.len()
                );
                0
            }
            Err(bag) => {
                eprintln!("{}", bag.render_all());
                1
            }
        }
    }
}

fn cmd_fix(args: &[String]) -> i32 {
    let Some(file) = args.first() else {
        eprintln!("Usage: aero fix <file.ar | file.arl | file.arh>");
        return 1;
    };
    let path = Path::new(file);
    let src = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Could not read '{}': {}", file, e);
            return 1;
        }
    };

    let mut fixed_lines: Vec<String> = Vec::new();
    let mut changes: Vec<String> = Vec::new();

    for (idx, raw_line) in src.replace("\r\n", "\n").lines().enumerate() {
        let line_no = idx + 1;
        let mut line = raw_line.to_string();
        let trimmed = line.trim();

        if trimmed.is_empty() || trimmed.starts_with('#') || trimmed.starts_with("//") {
            fixed_lines.push(line);
            continue;
        }

        // 1. int(input(...)) -> input(...).to_int()
        if let Some(pos) = line.find("int(input(") {
            let after = &line[pos + 4..];
            if let Some(end_input) = after.find("))") {
                let inner_call = &after[..end_input + 1];
                let replacement = format!("{}.to_int()", inner_call);
                line = format!("{}{}{}", &line[..pos], replacement, &after[end_input + 2..]);
                changes.push(format!("Line {}: replaced int(input(...)) with .to_int()", line_no));
            }
        }

        // 2. Old $"..." interpolation -> !"..."
        if line.contains("$\"") {
            line = line.replace("$\"", "!\"");
            changes.push(format!("Line {}: replaced old $\"...\" with !\"...\"", line_no));
        }

        // 2b. Foreign variable keywords (Luau/Rust/JS/C++): local/let/var/int x = -> set x =
        {
            let ts = line.trim_start();
            let indent = line.len() - ts.len();
            let prefixes = ["local ", "let mut ", "let ", "var ", "auto "];
            for pfx in prefixes {
                if let Some(rest) = ts.strip_prefix(pfx) {
                    if rest.contains('=') && !rest.starts_with("function ") {
                        let fixed_decl = format!("{}set {}", &line[..indent], rest);
                        changes.push(format!("Line {}: replaced '{}' with 'set '", line_no, pfx.trim()));
                        line = fixed_decl;
                        break;
                    }
                }
            }
            if line.trim() == "end" {
                changes.push(format!("Line {}: removed Lua 'end' closer", line_no));
                continue;
            }
            if line.contains("~=") {
                line = line.replace("~=", "!=");
                changes.push(format!("Line {}: replaced '~=' with '!='", line_no));
            }
        }

        // 3. Python/JS `def ` / `function ` / `func ` -> `fn `
        let ts = line.trim_start();
        let indent = line.len() - ts.len();
        if let Some(rest) = ts.strip_prefix("def ").or_else(|| ts.strip_prefix("function ")).or_else(|| ts.strip_prefix("func ")) {
            line = format!("{}fn {}", &line[..indent], rest);
            changes.push(format!("Line {}: replaced function keyword with 'fn'", line_no));
        } else if ts.ends_with("):") && !ts.starts_with("fn ") && !ts.starts_with("export ") && !ts.starts_with("if ") && !ts.starts_with("elif ") && !ts.starts_with("while ") && !ts.starts_with("loop") && !ts.starts_with("when ") {
            if let Some(lp) = ts.find('(') {
                let name = &ts[..lp];
                if !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                    let fixed_fn = format!("{}fn {}", &line[..indent], ts);
                    changes.push(format!("Line {}: added missing 'fn' before '{}():'", line_no, name));
                    line = fixed_fn;
                }
            }
        }

        // 4. Missing trailing ':' on block headers (fn, if, elif, else, while, loop, when)
        let t2 = line.trim();
        let needs_colon = (t2.starts_with("fn ")
            || t2.starts_with("export fn ")
            || t2.starts_with("if ")
            || t2.starts_with("elif ")
            || t2 == "else"
            || t2.starts_with("while ")
            || t2.starts_with("loop ")
            || t2.starts_with("loop(")
            || t2.starts_with("when "))
            && !t2.ends_with(':')
            && !t2.ends_with('{');
        if needs_colon {
            line.push(':');
            changes.push(format!("Line {}: added missing ':' at end of block header", line_no));
        }

        // 5. Trailing ';'
        if line.trim_end().ends_with(';') {
            let trimmed_end = line.trim_end();
            line = trimmed_end[..trimmed_end.len() - 1].to_string();
            changes.push(format!("Line {}: removed unnecessary ';'", line_no));
        }

        fixed_lines.push(line);
    }

    if changes.is_empty() {
        println!("AERO FIX: No issues to auto-fix in '{}'.", file);
        return 0;
    }

    let mut out = fixed_lines.join("\n");
    out.push('\n');
    if let Err(e) = fs::write(path, out) {
        eprintln!("Failed to write fixed file: {}", e);
        return 1;
    }
    println!("AERO FIX: Applied {} fix(es) to '{}':", changes.len(), file);
    for c in changes {
        println!("  [FIXED] {}", c);
    }
    0
}

fn cmd_check_lib(args: &[String]) -> i32 {
    let Some(file) = args.first() else {
        eprintln!("Usage: aero check-lib <library.arl>");
        return 1;
    };
    let path = Path::new(file);
    let report = match arl::audit_arl_file(path) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{}", e);
            return 1;
        }
    };
    println!("=== AERO Library Security Audit (.arl) ===");
    println!("  Name:        {} v{}", report.name, report.version);
    println!("  Author:      {}", report.author);
    println!("  Open-Source: YES (verified UTF-8 auditable source)");
    println!("  SHA-256:     {} (seal ok: {})", report.sha256, report.hash_valid);
    println!(
        "  Declared:    {}",
        if report.declared_caps.is_empty() {
            "none (zero-permission safe library)".to_string()
        } else {
            report.declared_caps.join(", ")
        }
    );
    for w in &report.warnings {
        println!("  {}", w);
    }
    if !report.violations.is_empty() {
        eprintln!("SECURITY BLOCKED ({} violation(s)):", report.violations.len());
        for v in &report.violations {
            eprintln!("  [BLOCKED] {}", v);
        }
        return 1;
    }
    // Also run full semantic/type check on the library!
    match SemanticAnalyzer::analyze_file(path) {
        Ok(proj) => {
            println!(
                "ARL CHECK OK: '{}' verified ({} function(s), 0 security violations).",
                report.name,
                proj.functions.len()
            );
            0
        }
        Err(bag) => {
            eprintln!("{}", bag.render_all());
            1
        }
    }
}

fn cmd_install_lib(args: &[String]) -> i32 {
    let Some(file) = args.first() else {
        eprintln!("Usage: aero build-lib <library.arl>");
        return 1;
    };
    let path = Path::new(file);
    let raw = match fs::read_to_string(path) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("Could not read '{}': {}", file, e);
            return 1;
        }
    };
    let (report, sealed) = match arl::seal_arl_source(&raw) {
        Ok(res) => res,
        Err(err) => {
            eprintln!("ARL BUILD BLOCKED:\n{}", err);
            return 1;
        }
    };
    // Verify types/syntax via semantic analyzer before installing
    if let Err(bag) = SemanticAnalyzer::analyze_file(path) {
        eprintln!("{}", bag.render_all());
        return 1;
    }
    let libs_dir = arl::default_arl_dir();
    if let Err(e) = fs::create_dir_all(&libs_dir) {
        eprintln!("Could not create library dir '{}': {}", libs_dir.display(), e);
        return 1;
    }
    let dest = libs_dir.join(format!("{}.arl", report.name));
    if let Err(e) = fs::write(&dest, sealed) {
        eprintln!("Could not install '{}': {}", dest.display(), e);
        return 1;
    }
    println!("ARL INSTALLED SUCCESSFULLY!");
    println!("  Library:  {} v{}", report.name, report.version);
    println!("  Path:     {}", dest.display());
    println!("  SHA-256:  {}", report.sha256);
    if report.declared_caps.is_empty() {
        println!("  Usage:    use {}", report.name);
    } else {
        println!(
            "  Usage:    use {} [allow: {}]",
            report.name,
            report.declared_caps.join(", ")
        );
    }
    0
}

fn cmd_list_libs() -> i32 {
    let libs_dir = arl::default_arl_dir();
    println!("AERO Libraries Directory: {}", libs_dir.display());
    let Ok(entries) = fs::read_dir(&libs_dir) else {
        println!("  (empty — run 'aero build-lib mylib.arl' to install one)");
        return 0;
    };
    let mut count = 0usize;
    for ent in entries.flatten() {
        let p = ent.path();
        if p.extension().and_then(|e| e.to_str()).map(|e| e.eq_ignore_ascii_case("arl")) != Some(true) {
            continue;
        }
        count += 1;
        match arl::audit_arl_file(&p) {
            Ok(r) => {
                let status = if !r.violations.is_empty() {
                    "BLOCKED"
                } else if r.declared_caps.is_empty() {
                    "SAFE (needs none)"
                } else {
                    "SCOPED"
                };
                println!(
                    "  - {}.arl v{} [{}] caps=[{}] sha256={}...",
                    r.name,
                    r.version,
                    status,
                    if r.declared_caps.is_empty() { "none".to_string() } else { r.declared_caps.join(",") },
                    &r.sha256[..12]
                );
            }
            Err(e) => println!("  - {} [INVALID: {}]", p.display(), e),
        }
    }
    if count == 0 {
        println!("  (no .arl libraries installed yet)");
    }
    0
}

fn cmd_hw(args: &[String]) -> i32 {
    if args.len() < 2 {
        eprintln!("Usage:");
        eprintln!("  aero hw check <file.arh>         Validate hardware file");
        eprintln!("  aero hw run <file.arh>           Compile & run .arh natively");
        eprintln!("  aero hw export-esp32 <file.arh>  Export flashable ESP32 .ino firmware");
        return 1;
    }
    let sub = args[0].as_str();
    let file = &args[1];
    let path = Path::new(file);
    match sub {
        "check" => {
            let src = match fs::read_to_string(path) {
                Ok(s) => s,
                Err(e) => { eprintln!("Could not read '{}': {}", file, e); return 1; }
            };
            match arh::transpile_arh(&src, true) {
                Ok(info) => {
                    println!(
                        "ARH CHECK OK: target={:?} | {} pin(s), {} when-rule(s), {} gpu-loop(s), {} port(s), {} mmio(s)",
                        info.target,
                        info.pins.len(),
                        info.rules.len(),
                        info.gpu_loops,
                        info.ports.len(),
                        info.mmios.len()
                    );
                    0
                }
                Err(e) => { eprintln!("{}", e); 1 }
            }
        }
        "run" => cmd_run(&args[1..]),
        "export-esp32" => {
            let src = match fs::read_to_string(path) {
                Ok(s) => s,
                Err(e) => { eprintln!("Could not read '{}': {}", file, e); return 1; }
            };
            let info = match arh::transpile_arh(&src, true) {
                Ok(i) => i,
                Err(e) => { eprintln!("{}", e); return 1; }
            };
            let ino = arh::generate_esp32_ino(&info);
            let out_path = path.with_extension("ino");
            if let Err(e) = fs::write(&out_path, ino) {
                eprintln!("Failed to write '{}': {}", out_path.display(), e);
                return 1;
            }
            println!("ESP32 FIRMWARE EXPORTED: {}", out_path.display());
            0
        }
        other => {
            eprintln!("Unknown 'aero hw' subcommand '{}'. Use check, run, or export-esp32.", other);
            1
        }
    }
}

fn cmd_clean(args: &[String]) -> i32 {
    let dir = args.first().map(PathBuf::from).unwrap_or_else(|| PathBuf::from("build"));
    let mut removed = 0usize;
    for target in [dir.clone(), dir.join(".aero_intermediate"), PathBuf::from(".aero_intermediate")] {
        if target.exists() {
            if fs::remove_dir_all(&target).is_ok() {
                println!("Cleaned: {}", target.display());
                removed += 1;
            }
        }
    }
    if removed == 0 {
        println!("Nothing to clean.");
    }
    0
}

fn print_build_report(r: &BuildReport) {
    let (kind_str, verify_label) = if r.pe.is_iso {
        ("Bootable x86_64 ISO 9660 + El Torito OS Image (.iso)", "ISO/El Torito verified")
    } else if r.pe.is_obj {
        ("Native x86_64 Relocatable Object (.obj)", "COFF/ELF verified")
    } else if r.pe.is_sys_driver {
        ("Windows PE32+ x64 Native Kernel Driver (.sys)", "PE Native verified")
    } else if r.pe.is_dll {
        ("Windows PE32+ x64 DLL (.dll)", "PE DLL verified")
    } else if r.pe.subsystem == 2 {
        ("Windows PE32+ x64 GUI EXE (.exe)", "PE GUI verified")
    } else {
        ("Windows PE32+ x64 Console EXE (.exe)", "PE Console verified")
    };
    println!("AERO BUILD SUCCEEDED{}", if r.from_cache { " (incremental cache hit)" } else { "" });
    println!("  Output:    {} ({} bytes)", r.output_path.display(), r.pe.file_size);
    println!("  Format:    {} ({}: {})", kind_str, verify_label, r.pe.is_valid_pe && r.pe.is_x64);
    println!("  Modules:   {} | Functions: {}", r.module_count, r.function_count);
    println!(
        "  AERO Opt:  {} folded consts, {} algebraic/strength, {} branches, {} dead insts",
        r.opt_stats.folded_constants,
        r.opt_stats.simplified_algebraic,
        r.opt_stats.simplified_branches,
        r.opt_stats.eliminated_dead_insts
    );
    println!("  Time:      {:.2} ms", r.compile_time.as_secs_f64() * 1000.0);
}

fn print_version() {
    let llvm = find_llvm_clang()
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "not found".to_string());
    let linker = match discover_linker() {
        Some(aero_linker::DiscoveredLinker::LldLink(p)) => format!("lld-link ({})", p.display()),
        Some(aero_linker::DiscoveredLinker::RustLld(p)) => format!("rust-lld ({})", p.display()),
        Some(aero_linker::DiscoveredLinker::MsvcLink(p)) => format!("link.exe ({})", p.display()),
        None => "not found".to_string(),
    };
    println!("AERO Native Compiler v{}", VERSION);
    println!("Motto:   Less Code. More Possibilities.");
    println!("Target:  x86_64-pc-windows-msvc");
    println!("Libs:    {}", arl::default_arl_dir().display());
    println!("LLVM:    {}", llvm);
    println!("Linker:  {}", linker);
}

fn print_help() {
    println!("AERO — Advanced Engineering Runtime Environment (v{})", VERSION);
    println!("Less Code. More Possibilities.\n");
    println!("USAGE:");
    println!("  aero studio [folder]      Launch AERO Studio IDE");
    println!("  aero <file.ar|file.arh>   Compile natively via LLVM and execute");
    println!("  aero <build.arc>          Compile an ARC project to EXE, DLL, SYS, OBJ, or OS ISO");
    println!("  aero build [file.arc]     Build project (defaults to build.arc)");
    println!("  aero run <file>           Compile and run natively");
    println!("  aero check <file>         Validate .ar, .arl, .arh, or .arc");
    println!("  aero fix <file.ar>        Auto-fix common AERO syntax mistakes");
    println!("  aero build-lib <lib.arl>  Audit, SHA-256 seal, and install .arl to C:\\AERO\\Libraries");
    println!("  aero check-lib <lib.arl>  Run open-source & capability security audit on .arl");
    println!("  aero libs                 List installed .arl libraries");
    println!("  aero hw <check|run|export-esp32> <file.arh>");
    println!("  aero clean [dir]          Remove build artifacts");
    println!("  aero version              Show compiler, LLVM, and native linker info");
    println!("  aero help                 Show this help message");
}
