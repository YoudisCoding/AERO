use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Parsed metadata & security audit report for an AERO Library (`.arl`) file.
/// Every `.arl` library MUST be open-source auditable AERO source code with honest capability declarations.
#[derive(Debug, Clone)]
pub struct ArlAuditReport {
    pub name: String,
    pub version: String,
    pub author: String,
    pub sha256: String,
    pub sealed_hash: Option<String>,
    pub hash_valid: bool,
    pub declared_caps: Vec<String>,
    pub detected_caps: Vec<String>,
    pub violations: Vec<String>,
    pub warnings: Vec<String>,
    pub aero_source: String,
}

/// Pure-Rust SHA-256 (FIPS 180-4) — zero external dependencies, 100% deterministic.
pub fn sha256_hex(data: &[u8]) -> String {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
        0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
        0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
        0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
        0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
        0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
        0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
        0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = data.to_vec();
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.chunks_exact(64) {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[i * 4], chunk[i * 4 + 1], chunk[i * 4 + 2], chunk[i * 4 + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g; g = f; f = e; e = d.wrapping_add(t1);
            d = c; c = b; b = a; a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a); h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c); h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e); h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g); h[7] = h[7].wrapping_add(hh);
    }
    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{:08x}", word));
    }
    out
}

/// Default global `.arl` library directory (`C:\AERO\Libraries` on Windows or `$AERO_LIBS_DIR`).
pub fn default_arl_dir() -> PathBuf {
    if let Ok(p) = env::var("AERO_LIBS_DIR") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    PathBuf::from(r"C:\AERO\Libraries")
}

/// Locate a `.arl` or `.arh` file by namespace name.
pub fn find_external_module(
    base_dir: &Path,
    include_dirs: &[PathBuf],
    name: &str,
    explicit_ext: Option<&str>,
) -> Option<PathBuf> {
    let exts: Vec<&str> = match explicit_ext {
        Some(e) => vec![e],
        None => vec!["arl", "arh"],
    };

    let mut search_dirs: Vec<PathBuf> = Vec::new();
    search_dirs.push(base_dir.to_path_buf());
    search_dirs.push(base_dir.join("libraries"));
    search_dirs.push(base_dir.join("libs"));
    for d in include_dirs {
        search_dirs.push(d.clone());
    }
    search_dirs.push(default_arl_dir());
    if let Ok(local) = env::var("LOCALAPPDATA") {
        search_dirs.push(PathBuf::from(local).join("AERO").join("libraries"));
    }

    for dir in search_dirs {
        for ext in &exts {
            let cand = dir.join(format!("{}.{}", name, ext));
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

fn normalize_cap(raw: &str) -> String {
    let base = raw.split('(').next().unwrap_or(raw).trim().to_ascii_lowercase();
    match base.as_str() {
        "read" | "write" | "file" | "filesystem" => "fs".to_string(),
        "network" | "http" | "socket" => "net".to_string(),
        "memedit" | "modding" | "pe" => "memory".to_string(),
        "system" | "shell" | "exec" => "process".to_string(),
        "serial" | "esp32" | "gpu" | "cpu" | "vga" | "ps2" => "hardware".to_string(),
        "security" => "antivirus".to_string(),
        other => other.to_string(),
    }
}

/// Normalize caller's `[allow: ...]` list into base capabilities.
pub fn normalize_allowed_caps(allowed: &[String]) -> Vec<String> {
    allowed.iter().map(|s| normalize_cap(s)).collect()
}

/// Audit a `.arl` file for mandatory open-source readability, SHA-256 seal integrity,
/// honest capability declarations, and anti-obfuscation/anti-malware rules.
pub fn audit_arl_file(path: &Path) -> Result<ArlAuditReport, String> {
    let raw_bytes = fs::read(path).map_err(|e| format!("Could not read .arl '{}': {}", path.display(), e))?;
    // Mandatory Open-Source Check: reject NUL bytes / closed-source binary payloads
    if raw_bytes.contains(&0) {
        return Err(format!(
            "E390: '{}' is a closed-source binary file. Every .arl library MUST be open-source auditable AERO code!",
            path.display()
        ));
    }
    let raw = String::from_utf8(raw_bytes).map_err(|_| {
        format!(
            "E390: '{}' is not valid UTF-8 source text. Every .arl library MUST be open-source!",
            path.display()
        )
    })?;
    Ok(audit_arl_source(
        &raw,
        path.file_stem().and_then(|s| s.to_str()).unwrap_or("unnamed"),
    ))
}

pub fn audit_arl_source(raw: &str, fallback_name: &str) -> ArlAuditReport {
    let mut name = fallback_name.to_string();
    let mut version = "1.0.0".to_string();
    let mut author = "Unknown".to_string();
    let mut sealed_hash: Option<String> = None;
    let mut declared_caps: Vec<String> = Vec::new();
    let mut has_needs_decl = false;
    let mut violations: Vec<String> = Vec::new();
    let mut warnings: Vec<String> = Vec::new();

    let normalized = raw.strip_prefix('\u{FEFF}').unwrap_or(raw).replace("\r\n", "\n");
    let mut body_for_hash = String::new();
    let mut aero_lines: Vec<String> = Vec::new();

    for (idx, line) in normalized.lines().enumerate() {
        let trimmed = line.trim();
        if idx == 0 && trimmed.starts_with("# @aero-sha256:") {
            sealed_hash = Some(trimmed.trim_start_matches("# @aero-sha256:").trim().to_ascii_lowercase());
            continue;
        }
        if !body_for_hash.is_empty() {
            body_for_hash.push('\n');
        }
        body_for_hash.push_str(line);

        // Parse .arl metadata header lines (and replace with blank lines to preserve exact line numbers!)
        if let Some(rest) = trimmed.strip_prefix("lib ") {
            let n = rest.split_whitespace().next().unwrap_or("").trim();
            if !n.is_empty() {
                name = n.to_string();
            }
            aero_lines.push(String::new());
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("version ") {
            version = rest.trim().trim_matches('"').to_string();
            aero_lines.push(String::new());
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("author ") {
            author = rest.trim().trim_matches('"').to_string();
            aero_lines.push(String::new());
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("needs ") {
            has_needs_decl = true;
            let clean = rest.split('#').next().unwrap_or(rest).trim();
            if !clean.eq_ignore_ascii_case("none") && !clean.is_empty() {
                for part in clean.split(',') {
                    let cap = normalize_cap(part);
                    if !cap.is_empty() && cap != "none" && !declared_caps.contains(&cap) {
                        declared_caps.push(cap);
                    }
                }
            }
            aero_lines.push(String::new());
            continue;
        }
        aero_lines.push(line.to_string());
    }

    if normalized.ends_with('\n') && !body_for_hash.ends_with('\n') {
        body_for_hash.push('\n');
    }
    let computed_hash = sha256_hex(body_for_hash.as_bytes());
    let hash_valid = match &sealed_hash {
        Some(expected) => expected == &computed_hash,
        None => true,
    };
    if !hash_valid {
        violations.push(format!(
            "E391: SHA-256 integrity seal mismatch! Expected {}, got {}. File may have been tampered with.",
            sealed_hash.as_deref().unwrap_or(""),
            computed_hash
        ));
    }
    if !has_needs_decl {
        violations.push(
            "E392: Missing mandatory 'needs none' or 'needs <capability>' declaration in .arl header.".to_string()
        );
    }

    // Strip line comments for capability detection
    let mut code_no_comments = String::new();
    for line in &aero_lines {
        let mut s = line.as_str();
        if let Some(p) = s.find('#') {
            s = &s[..p];
        }
        if let Some(p) = s.find("//") {
            s = &s[..p];
        }
        code_no_comments.push_str(s);
        code_no_comments.push('\n');
    }

    let checks: &[(&str, &[&str])] = &[
        ("fs", &["use filesystem", "filesystem.", "file.", "fs."]),
        ("net", &["use network", "network.", "net.", "http."]),
        ("memory", &["use memory", "use memedit", "use modding", "use pe", "memory.", "memedit.", "modding.", "unsafe"]),
        ("process", &["use process", "use system", "process.", "system.exec", "system.run", "cmd.exe", "powershell"]),
        ("hardware", &["use hardware", "use serial", "use cpu", "use vga", "use ps2", "hardware.", "serial.", "cpu."]),
        ("antivirus", &["use antivirus", "use security", "antivirus.", "security."]),
    ];

    let mut detected_caps: Vec<String> = Vec::new();
    for (cap, needles) in checks {
        if needles.iter().any(|n| code_no_comments.contains(n)) {
            if !detected_caps.iter().any(|c| c == cap) {
                detected_caps.push((*cap).to_string());
            }
            if !declared_caps.iter().any(|c| c == cap) {
                violations.push(format!(
                    "E392: Undeclared capability '{}' used inside '{}.arl'! Author must explicitly declare 'needs {}' at top of file.",
                    cap, name, cap
                ));
            }
        }
    }

    // Anti-malware / anti-obfuscation checks (never restrict normal code, only hidden theft/obfuscation)
    let lower_full = normalized.to_ascii_lowercase();
    let suspicious: &[(&str, &str)] = &[
        ("login data", "Suspicious access to browser credential store ('Login Data')"),
        (".roblosecurity", "Suspicious access to Roblox authentication cookie"),
        ("powershell -enc", "Obfuscated PowerShell command execution detected"),
        ("cmd /c ", "Hidden shell command execution detected"),
    ];
    for (needle, msg) in suspicious {
        if lower_full.contains(needle) {
            violations.push(format!("E393: Security policy blocked '{}': {}", name, msg));
        }
    }

    if declared_caps.iter().any(|c| c == "fs") && declared_caps.iter().any(|c| c == "net") {
        warnings.push(format!(
            "WARNING: Library '{}' requests BOTH filesystem ('fs') and network ('net') access — audit source carefully.",
            name
        ));
    }

    ArlAuditReport {
        name,
        version,
        author,
        sha256: computed_hash,
        sealed_hash,
        hash_valid,
        declared_caps,
        detected_caps,
        violations,
        warnings,
        aero_source: aero_lines.join("\n"),
    }
}

/// Produce a sealed, auditable open-source `.arl` file with SHA-256 integrity header.
pub fn seal_arl_source(raw: &str) -> Result<(ArlAuditReport, String), String> {
    let report = audit_arl_source(raw, "library");
    if !report.violations.is_empty() {
        return Err(report.violations.join("\n"));
    }
    let normalized = raw.strip_prefix('\u{FEFF}').unwrap_or(raw).replace("\r\n", "\n");
    let stripped = if let Some(first_nl) = normalized.find('\n') {
        if normalized[..first_nl].trim().starts_with("# @aero-sha256:") {
            &normalized[first_nl + 1..]
        } else {
            normalized.as_str()
        }
    } else {
        normalized.as_str()
    };
    let hash = sha256_hex(stripped.as_bytes());
    let sealed = format!("# @aero-sha256:{}\n{}", hash, stripped);
    let verified = audit_arl_source(&sealed, &report.name);
    Ok((verified, sealed))
}
