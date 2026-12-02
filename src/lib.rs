// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-genfstab: Generate fstab entries for mounted filesystems
//!
//! Automatically generate /etc/fstab entries for mounted filesystems.

#![forbid(unsafe_code)]

use std::fmt;
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FsType {
    Ext4,
    Btrfs,
    Xfs,
    Reiserfs,
    F2fs,
    Swap,
    Vfat,
    Ntfs,
}

impl FsType {
    /// Parse a filesystem name, rejecting unknown values instead of
    /// silently substituting a default.
    pub fn parse(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "ext4" => Ok(Self::Ext4),
            "btrfs" => Ok(Self::Btrfs),
            "xfs" => Ok(Self::Xfs),
            "reiserfs" => Ok(Self::Reiserfs),
            "f2fs" => Ok(Self::F2fs),
            "swap" => Ok(Self::Swap),
            "vfat" => Ok(Self::Vfat),
            "ntfs" => Ok(Self::Ntfs),
            other => Err(format!(
                "unknown filesystem '{other}' (expected: ext4, btrfs, xfs, reiserfs, f2fs, swap, vfat, ntfs)"
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct FstabEntry {
    pub device: String,
    pub mount_point: String,
    pub fs_type: FsType,
    pub options: String,
    pub dump: u8,
    pub pass: u8,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GenfstabError {
    EmptyDevice,
    EmptyMountPoint,
}

impl fmt::Display for GenfstabError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyDevice => write!(f, "device must not be empty"),
            Self::EmptyMountPoint => write!(f, "mount point must not be empty"),
        }
    }
}

impl std::error::Error for GenfstabError {}

pub struct Genfstab {
    entries: Vec<FstabEntry>,
}

impl Genfstab {
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    pub fn add_entry(&mut self, entry: FstabEntry) -> Result<(), GenfstabError> {
        if entry.device.trim().is_empty() {
            return Err(GenfstabError::EmptyDevice);
        }
        if entry.mount_point.trim().is_empty() {
            return Err(GenfstabError::EmptyMountPoint);
        }
        self.entries.push(entry);
        Ok(())
    }

    pub fn list_entries(&self) -> &[FstabEntry] {
        &self.entries
    }

    pub fn render_fstab(&self) -> String {
        let mut out = String::new();
        out.push_str("# /etc/fstab: static file system information\n");
        out.push_str("# <file system> <mount point>   <type>  <options>       <dump>  <pass>\n");
        for entry in &self.entries {
            let fs_str = match entry.fs_type {
                FsType::Ext4 => "ext4",
                FsType::Btrfs => "btrfs",
                FsType::Xfs => "xfs",
                FsType::Reiserfs => "reiserfs",
                FsType::F2fs => "f2fs",
                FsType::Swap => "swap",
                FsType::Vfat => "vfat",
                FsType::Ntfs => "ntfs",
            };
            out.push_str(&format!(
                "{} {} {} {} {} {}\n",
                entry.device, entry.mount_point, fs_str, entry.options, entry.dump, entry.pass
            ));
        }
        out
    }

    pub fn state_path() -> PathBuf {
        if let Ok(p) = std::env::var("SIGMAOS_GENFSTAB_FILE") {
            return PathBuf::from(p);
        }
        let base = std::env::var("XDG_STATE_HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| {
                let mut p = std::env::var("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|_| PathBuf::from("/tmp"));
                p.push(".local/state");
                p
            });
        base.join("sigmaos/genfstab.json")
    }

    pub fn save_to(&self, path: &PathBuf) -> Result<(), String> {
        let j = serde_json::to_string_pretty(&self.entries).map_err(|e| e.to_string())?;
        if let Some(p) = path.parent() {
            std::fs::create_dir_all(p).map_err(|e| e.to_string())?;
        }
        // Atomic write via sibling temp file + rename; owner-only mode —
        // fstab layout must not be world-readable.
        let mut tmp = path.clone().into_os_string();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        std::fs::write(&tmp, j).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600))
                .map_err(|e| e.to_string())?;
        }
        std::fs::rename(&tmp, path).map_err(|e| e.to_string())
    }

    pub fn load_from(path: &PathBuf) -> Result<Self, String> {
        let txt = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let entries: Vec<FstabEntry> = serde_json::from_str(&txt).map_err(|e| e.to_string())?;
        Ok(Self { entries })
    }
}

impl Default for Genfstab {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_create() {
        let g = Genfstab::new();
        assert_eq!(g.list_entries().len(), 0);
    }

    #[test]
    fn test_add_entry() {
        let mut g = Genfstab::new();
        g.add_entry(FstabEntry {
            device: "/dev/sda1".into(),
            mount_point: "/".into(),
            fs_type: FsType::Ext4,
            options: "defaults".into(),
            dump: 1,
            pass: 1,
        })
        .unwrap();
        assert_eq!(g.list_entries().len(), 1);
    }

    #[test]
    fn test_empty_device_rejected() {
        let mut g = Genfstab::new();
        assert!(g
            .add_entry(FstabEntry {
                device: "".into(),
                mount_point: "/".into(),
                fs_type: FsType::Ext4,
                options: "defaults".into(),
                dump: 1,
                pass: 1,
            })
            .is_err());
    }

    #[test]
    fn test_render_fstab() {
        let mut g = Genfstab::new();
        g.add_entry(FstabEntry {
            device: "/dev/sda1".into(),
            mount_point: "/".into(),
            fs_type: FsType::Ext4,
            options: "defaults".into(),
            dump: 1,
            pass: 1,
        })
        .unwrap();
        let fstab = g.render_fstab();
        assert!(fstab.contains("/dev/sda1"));
        assert!(fstab.contains("ext4"));
    }

    #[test]
    fn test_persistence() {
        let mut g = Genfstab::new();
        g.add_entry(FstabEntry {
            device: "/dev/sda1".into(),
            mount_point: "/".into(),
            fs_type: FsType::Ext4,
            options: "defaults".into(),
            dump: 1,
            pass: 1,
        })
        .unwrap();
        let path = PathBuf::from("/tmp/test-genfstab.json");
        g.save_to(&path).unwrap();
        let g2 = Genfstab::load_from(&path).unwrap();
        assert_eq!(g2.list_entries().len(), 1);
        std::fs::remove_file(path).ok();
    }

    #[test]
    fn test_parse_fs_type_valid_case_insensitive_aaa() {
        // Arrange / Act / Assert
        assert_eq!(FsType::parse("ext4").unwrap(), FsType::Ext4);
        assert_eq!(FsType::parse("BTRFS").unwrap(), FsType::Btrfs);
        assert_eq!(FsType::parse("Swap").unwrap(), FsType::Swap);
        assert_eq!(FsType::parse("vfat").unwrap(), FsType::Vfat);
        assert_eq!(FsType::parse("NTFS").unwrap(), FsType::Ntfs);
    }

    #[test]
    fn test_parse_fs_type_rejects_unknown_aaa() {
        // Arrange / Act / Assert — must not silently fall back to Ext4.
        let err = FsType::parse("zfs").unwrap_err();
        assert!(err.contains("zfs"));
        assert!(err.contains("ext4"));
    }
}
