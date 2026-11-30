// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS Genfstab CLI

use genfstab::{FsType, FstabEntry, Genfstab};
use std::process::exit;

fn usage() -> ! {
    eprintln!("usage: sigmaos-genfstab <command> [args]");
    eprintln!("commands:");
    eprintln!("  add <device> <mount> <type> <options> <dump> <pass>");
    eprintln!("  list");
    eprintln!("  render");
    eprintln!("  path");
    exit(2);
}

fn parse_fs_type(s: &str) -> FsType {
    match s.to_lowercase().as_str() {
        "ext4" => FsType::Ext4,
        "btrfs" => FsType::Btrfs,
        "xfs" => FsType::Xfs,
        "reiserfs" => FsType::Reiserfs,
        "f2fs" => FsType::F2fs,
        "swap" => FsType::Swap,
        "vfat" => FsType::Vfat,
        "ntfs" => FsType::Ntfs,
        _ => FsType::Ext4,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut genfstab = Genfstab::new();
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
                        fs_type: parse_fs_type(&args[3]),
                        options: args[4].clone(),
                        dump,
                        pass,
                    })
                    .map_err(|e| e.to_string())?;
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
            "path" => {
                println!("{}", Genfstab::state_path().display());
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
