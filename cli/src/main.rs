use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{self, Command};

use aero_codegen::find_llvm_clang;
use aero_linker::discover_linker;
use aero_semantic::SemanticAnalyzer;
use arc_builder::{build_from_arc, build_single_source, load_and_validate_arc, BuildReport};
use arc_validator::{ArcMode, ArcOptimization};

const VERSION: &str = "0.5.0";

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
        "build" => cmd_build(&args[1..]),
        "run" => cmd_run(&args[1..]),
        "check" => cmd_check(&args[1..]),
        "clean" => cmd_clean(&args[1..]),
        arg if arg.to_ascii_lowercase().ends_with(".arc") => cmd_build(&args),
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
        eprintln!("Usage: aero run <file.ar> [--debug|--release|--size]");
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
        eprintln!("Usage: aero check <file.ar | build.arc>");
        return 1;
    };

    let path = Path::new(file);
    if file.ends_with(".arc") {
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
    println!("LLVM:    {}", llvm);
    println!("Linker:  {}", linker);
}

fn print_help() {
    println!("AERO — Advanced Engineering Runtime Environment (v{})", VERSION);
    println!("Less Code. More Possibilities.\n");
    println!("USAGE:");
    println!("  aero <file.ar>            Compile to temporary native EXE via LLVM and execute");
    println!("  aero <build.arc>          Compile an ARC build config to native EXE, DLL, SYS, OBJ, or Bootable OS ISO");
    println!("  aero build [file.arc]     Build project (defaults to build.arc)");
    println!("  aero run <file.ar>        Compile to temporary native EXE via LLVM and execute");
    println!("  aero check <file>         Run lexer, parser, semantic & type checks (or ARC validation)");
    println!("  aero clean [dir]          Remove build artifacts");
    println!("  aero version              Show compiler, LLVM, and native linker info");
    println!("  aero help                 Show this help message");
}
