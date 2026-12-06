// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Genfstab CLI

use genfstab::{FsType, FstabEntry, Genfstab};
use std::path::PathBuf;
use std::process::exit;

fn state_path() -> PathBuf {
    Genfstab::state_path()
}

fn load() -> Genfstab {
    let path = state_path();
    if path.exists() {
        if let Ok(g) = Genfstab::load_from(&path) {
            return g;
        }
    }
    Genfstab::new()
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-genfstab <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <device> <mount> <type> <options> <dump> <pass>");
    eprintln!("  list");
    eprintln!("  render");
    eprintln!(
        "  scan [file]       Generate entries from mounts(5) data (default: /proc/self/mounts)"
    );
    eprintln!("  save");
    eprintln!("  load");
    eprintln!("  path");
    exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut genfstab = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "add" => {
                if args.len() != 7 {
                    return Err("usage: sigmaos-genfstab add <device> <mount> <type> <options> <dump> <pass>".into());
                }
                let dump: u8 = args[5]
                    .parse()
                    .map_err(|e| format!("dump must be a number: {e}"))?;
                let pass: u8 = args[6]
                    .parse()
                    .map_err(|e| format!("pass must be a number: {e}"))?;
                genfstab
                    .add_entry(FstabEntry {
                        device: args[1].clone(),
                        mount_point: args[2].clone(),
                        fs_type: FsType::parse(&args[3])?,
                        options: args[4].clone(),
                        dump,
                        pass,
                    })
                    .map_err(|e| e.to_string())?;
                // Persist immediately — each CLI invocation is a new process.
                genfstab.save_to(&state_path())?;
                println!("added entry: {} -> {}", args[1], args[2]);
            }
            "list" => {
                for e in genfstab.list_entries() {
                    println!("{} -> {} ({:?})", e.device, e.mount_point, e.fs_type);
                }
            }
            "render" => {
                print!("{}", genfstab.render_fstab());
            }
            "scan" => {
                let path = args
                    .get(1)
                    .cloned()
                    .unwrap_or_else(|| "/proc/self/mounts".into());
                let text = std::fs::read_to_string(&path)
                    .map_err(|e| format!("cannot read {path}: {e}"))?;
                let scanned = Genfstab::scan_mounts(&text);
                print!("{}", scanned.render_fstab());
            }
            "save" => {
                genfstab.save_to(&state_path())?;
                println!("saved fstab config to {}", state_path().display());
            }
            "load" => {
                genfstab = Genfstab::load_from(&state_path()).map_err(|e| e.to_string())?;
                println!("loaded fstab config from {}", state_path().display());
            }
            "path" => {
                println!("{}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-genfstab: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
