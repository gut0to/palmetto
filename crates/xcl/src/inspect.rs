//! `xcl inspect <exe>` – static analysis without running anything (read-only).

use std::collections::BTreeMap;
use std::path::Path;

use serde::Serialize;

use crate::pe::{ImportDll, Layout, Pe, PeError};
use crate::resolver::{self, Source};

#[derive(Debug, PartialEq, Eq)]
pub enum InspectError {
    ImportTable(PeError),
    DelayImportTable(PeError),
}

impl std::fmt::Display for InspectError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ImportTable(e) => write!(f, "malformed import table: {e}"),
            Self::DelayImportTable(e) => write!(f, "malformed delay-import table: {e}"),
        }
    }
}

impl std::error::Error for InspectError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::ImportTable(e) | Self::DelayImportTable(e) => Some(e),
        }
    }
}

#[derive(Serialize)]
struct Entry {
    dll: String,
    function: String,
    delay: bool,
    status: String,
}

#[derive(Serialize)]
struct Out {
    file: String,
    machine: String,
    image_base: String,
    entry_rva: String,
    size_of_image: String,
    subsystem: u16,
    is_dll: bool,
    has_relocations: bool,
    tls_template_bytes: Option<u64>,
    exception_entries: u32,
    stack_reserve: String,
    imports: Vec<Entry>,
}

#[derive(Serialize)]
struct ErrorOut {
    file: String,
    error: String,
}

/// Console-only DLLs a PE imports (kernelx.dll, xgameruntime*, d3d12_xs …).
/// `None` when the file is not a valid x64 PE. A plain Windows program yields `Some([])`.
pub fn console_imports(path: &Path) -> Result<Option<Vec<String>>, InspectError> {
    let Ok(data) = std::fs::read(path) else {
        return Ok(None);
    };
    let Ok(pe) = Pe::parse(&data, Layout::File) else {
        return Ok(None);
    };
    let all = parsed_imports(&pe)?;
    Ok(Some(console_import_names(&all)))
}

fn parsed_imports(pe: &Pe<'_>) -> Result<Vec<ImportDll>, InspectError> {
    let mut all = pe.imports().map_err(InspectError::ImportTable)?;
    all.extend(pe.delay_imports().map_err(InspectError::DelayImportTable)?);
    Ok(all)
}

fn console_import_names(all: &[ImportDll]) -> Vec<String> {
    let reg = crate::hle::registry();
    let mut out: Vec<String> = Vec::new();
    for d in all {
        let key = crate::util::dll_key(&d.dll);
        let console = key == crate::hle::KERNELX
            || reg
                .hle_for(&key)
                .map(|m| m.name == crate::hle::XGAMERUNTIME || m.name == crate::hle::D3D12X)
                .unwrap_or(false);
        if console && !out.contains(&key) {
            out.push(key);
        }
    }
    out
}

fn render_error(path: &Path, message: &str, json: bool) -> String {
    if json {
        serde_json::to_string_pretty(&ErrorOut {
            file: path.to_string_lossy().into_owned(),
            error: message.to_owned(),
        })
        .unwrap_or_else(|_| format!("{{\"file\":\"{}\",\"error\":\"inspection failed\"}}", path.display()))
    } else {
        format!("xcl inspect: {}: {message}", path.display())
    }
}

fn report_error(path: &Path, message: &str, json: bool, code: i32) -> i32 {
    let rendered = render_error(path, message, json);
    if json {
        println!("{rendered}");
    } else {
        eprintln!("{rendered}");
    }
    code
}

fn status(s: &Source) -> String {
    match s {
        Source::Hle(m) => format!("HLE ({m})"),
        Source::HleOther(m) => format!("HLE ({m}, other module)"),
        Source::System(d) => format!("Windows ({d})"),
        Source::GameDll(d) => format!("game DLL ({d})"),
        Source::Stub => "STUB".into(),
    }
}

pub fn run(path: &Path, json: bool) -> i32 {
    let data = match std::fs::read(path) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("xcl inspect: cannot read {}: {e}", path.display());
            return 2;
        }
    };
    let pe = match Pe::parse(&data, Layout::File) {
        Ok(p) => p,
        Err(e) => {
            eprintln!(
                "xcl inspect: {}: {e}\n(If this is a file from an XVC/MSIXVC package – XCL only works on already unpacked files.)",
                path.display()
            );
            return 3;
        }
    };
    if let Some(dir) = path.parent() {
        resolver::set_search_dirs(vec![dir.to_path_buf()]);
    }
    let all = match parsed_imports(&pe) {
        Ok(imports) => imports,
        Err(e) => return report_error(path, &e.to_string(), json, 4),
    };
    let mut imports = Vec::new();
    for d in &all {
        for e in &d.entries {
            let s = resolver::classify(&d.dll, &e.what);
            imports.push(Entry { dll: d.dll.clone(), function: e.what.to_string(), delay: d.delay, status: status(&s) });
        }
    }
    let tls = pe.tls().ok().flatten().map(|t| t.total_len());
    let ex = pe.dir(crate::pe::DIR_EXCEPTION);
    let out = Out {
        file: path.to_string_lossy().into_owned(),
        machine: format!("{:#06x}", pe.machine),
        image_base: format!("{:#x}", pe.image_base),
        entry_rva: format!("{:#x}", pe.entry_rva),
        size_of_image: format!("{:#x}", pe.size_of_image),
        subsystem: pe.subsystem,
        is_dll: pe.is_dll(),
        has_relocations: pe.has_relocs(),
        tls_template_bytes: tls,
        exception_entries: ex.size / 12,
        stack_reserve: format!("{:#x}", pe.stack_reserve),
        imports,
    };
    if json {
        println!("{}", serde_json::to_string_pretty(&out).unwrap_or_default());
        return 0;
    }
    println!("File:          {}", out.file);
    println!("Type:          {} x64, subsystem {}", if out.is_dll { "DLL" } else { "EXE" }, out.subsystem);
    println!("ImageBase:     {}  (size {}, entry +{})", out.image_base, out.size_of_image, out.entry_rva);
    println!("Relocations:   {}", if out.has_relocations { "yes" } else { "NO (the image must be mapped at ImageBase)" });
    println!("Static TLS:    {}", tls.map(|n| format!("{n} B (handled by the TLS carrier)")).unwrap_or_else(|| "none".into()));
    println!("Exceptions:    {} .pdata entries", out.exception_entries);
    println!("Stack:         {}", out.stack_reserve);
    let c = console_import_names(&all);
    if !c.is_empty() {
        println!("Console game:  yes (imports {})", c.join(", "));
    } else {
        println!("Console game:  NO – no kernelx / xgameruntime / d3d12_xs imports (a regular Windows program?)");
    }
    let mut per_dll: BTreeMap<String, Vec<&Entry>> = BTreeMap::new();
    for e in &out.imports {
        per_dll.entry(format!("{}{}", e.dll, if e.delay { " (delay-load)" } else { "" })).or_default().push(e);
    }
    let total_stub = out.imports.iter().filter(|e| e.status == "STUB").count();
    println!("\nImports: {} functions from {} DLLs, {} of them unimplemented (stubs):", out.imports.len(), per_dll.len(), total_stub);
    for (dll, entries) in &per_dll {
        let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
        for e in entries {
            let k = if e.status.starts_with("HLE") {
                "HLE"
            } else if e.status.starts_with("Windows") {
                "Windows"
            } else if e.status.starts_with("game DLL") {
                "game DLL"
            } else {
                "stubs"
            };
            *counts.entry(k).or_default() += 1;
        }
        let c: Vec<String> = counts.iter().map(|(k, v)| format!("{v} {k}")).collect();
        println!("  {dll}: {}", c.join(", "));
        for e in entries.iter().filter(|e| e.status == "STUB") {
            println!("      - {}", e.function);
        }
    }
    0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn malformed_import_pe(directory: usize) -> Vec<u8> {
        let mut data = vec![0u8; 0x400];
        data[0..2].copy_from_slice(b"MZ");
        data[0x3C..0x40].copy_from_slice(&0x40u32.to_le_bytes());
        data[0x40..0x44].copy_from_slice(b"PE\0\0");
        data[0x44..0x46].copy_from_slice(&crate::pe::IMAGE_FILE_MACHINE_AMD64.to_le_bytes());
        data[0x46..0x48].copy_from_slice(&1u16.to_le_bytes());
        data[0x54..0x56].copy_from_slice(&240u16.to_le_bytes());

        let opt = 0x58;
        data[opt..opt + 2].copy_from_slice(&0x20Bu16.to_le_bytes());
        data[opt + 24..opt + 32].copy_from_slice(&0x1_4000_0000u64.to_le_bytes());
        data[opt + 32..opt + 36].copy_from_slice(&0x1000u32.to_le_bytes());
        data[opt + 36..opt + 40].copy_from_slice(&0x200u32.to_le_bytes());
        data[opt + 56..opt + 60].copy_from_slice(&0x2000u32.to_le_bytes());
        data[opt + 60..opt + 64].copy_from_slice(&0x200u32.to_le_bytes());
        data[opt + 68..opt + 70].copy_from_slice(&3u16.to_le_bytes());
        data[opt + 108..opt + 112].copy_from_slice(&16u32.to_le_bytes());
        let dir = opt + 112 + directory * 8;
        data[dir..dir + 4].copy_from_slice(&0x8000u32.to_le_bytes());
        data[dir + 4..dir + 8].copy_from_slice(&32u32.to_le_bytes());

        let section = opt + 240;
        data[section..section + 5].copy_from_slice(b".text");
        data[section + 8..section + 12].copy_from_slice(&0x200u32.to_le_bytes());
        data[section + 12..section + 16].copy_from_slice(&0x1000u32.to_le_bytes());
        data[section + 16..section + 20].copy_from_slice(&0x200u32.to_le_bytes());
        data[section + 20..section + 24].copy_from_slice(&0x200u32.to_le_bytes());
        data
    }

    #[test]
    fn malformed_import_directories_are_inspection_errors() {
        for (name, directory) in [
            ("imports", crate::pe::DIR_IMPORT),
            ("delay-imports", crate::pe::DIR_DELAY_IMPORT),
        ] {
            let path = std::env::temp_dir().join(format!(
                "palmetto-inspect-{name}-{}.exe",
                std::process::id()
            ));
            std::fs::write(&path, malformed_import_pe(directory)).unwrap();
            let error = console_imports(&path).unwrap_err();
            match directory {
                crate::pe::DIR_IMPORT => assert!(matches!(&error, InspectError::ImportTable(_))),
                crate::pe::DIR_DELAY_IMPORT => assert!(matches!(&error, InspectError::DelayImportTable(_))),
                _ => unreachable!(),
            }
            let text = render_error(&path, &error.to_string(), false);
            assert!(text.contains(&error.to_string()));
            let json = render_error(&path, &error.to_string(), true);
            let json: serde_json::Value = serde_json::from_str(&json).unwrap();
            assert_eq!(json["file"], path.to_string_lossy().as_ref());
            assert!(json["error"].as_str().unwrap().contains(&error.to_string()));
            assert_eq!(run(&path, true), 4, "{name} should be reported as malformed");
            assert_eq!(run(&path, false), 4, "{name} should be reported as malformed");
            let _ = std::fs::remove_file(path);
        }
    }
}
