// SPDX-License-Identifier: GPL-3.0-or-later
//! SigmaOS-genfstab: Generate fstab entries for mounted filesystems
//!
//! Automatically generate /etc/fstab entries for mounted filesystems.

#![forbid(unsafe_code)]

use std::fmt;
use std::path::PathBuf;

/// Kernel pseudo-filesystem types that never belong in fstab — the
/// virtual mounts every Linux system carries.
const PSEUDO_FS: &[&str] = &[
    "proc",
    "procfs",
    "sysfs",
    "devpts",
    "devtmpfs",
    "tmpfs",
    "ramfs",
    "cgroup",
    "cgroup2",
    "pstore",
    "securityfs",
    "debugfs",
    "tracefs",
    "configfs",
    "fusectl",
    "mqueue",
    "hugetlbfs",
    "autofs",
    "binfmt_misc",
    "nsfs",
    "bpf",
    "efivarfs",
    "selinuxfs",
    "smackfs",
    "apparmor",
    "rpc_pipefs",
    "nfsd",
    "sunrpc",
];

/// Decode the octal escapes mounts(5) uses in device and mount-point
/// fields (`\040` space, `\011` tab, `\012` newline, `\134` backslash).
fn unescape_mounts_field(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'\\' && i + 3 < bytes.len() {
            let oct = &s[i + 1..i + 4];
            if let Ok(v) = u8::from_str_radix(oct, 8) {
                out.push(v);
                i += 4;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum FsType {
    Ext4,
    Btrfs,
    Xfs,
    Reiserfs,
    F2fs,
    Swap,
    Vfat,
    Ntfs,
    /// Any other filesystem reported by the kernel (e.g. zfs, tmpfs,
    /// overlay, iso9660) — preserved verbatim rather than rejected.
    Other(String),
}

impl FsType {
    /// Parse a filesystem name, preserving unknown types as
    /// [`FsType::Other`] so mount scans never drop entries.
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
            other => Ok(Self::Other(other.to_string())),
        }
    }

    /// The filesystem name as it appears in fstab.
    pub fn as_str(&self) -> &str {
        match self {
            Self::Ext4 => "ext4",
            Self::Btrfs => "btrfs",
            Self::Xfs => "xfs",
            Self::Reiserfs => "reiserfs",
            Self::F2fs => "f2fs",
            Self::Swap => "swap",
            Self::Vfat => "vfat",
            Self::Ntfs => "ntfs",
            Self::Other(s) => s.as_str(),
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
            out.push_str(&format!(
                "{} {} {} {} {} {}\n",
                entry.device,
                entry.mount_point,
                entry.fs_type.as_str(),
                entry.options,
                entry.dump,
                entry.pass
            ));
        }
        out
    }

    /// Build fstab entries by scanning a mounts(5)-format file such as
    /// `/proc/mounts` or `/proc/self/mounts`. Kernel pseudo-filesystems
    /// (proc, sysfs, tmpfs, …) are skipped, mirroring `genfstab`'s
    /// filtering of virtual mounts.
    pub fn scan_mounts(text: &str) -> Self {
        let mut g = Self::new();
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 6 {
                continue;
            }
            let fstype = fields[2];
            if PSEUDO_FS.contains(&fstype) {
                continue;
            }
            let fs_type = match FsType::parse(fstype) {
                Ok(t) => t,
                Err(_) => continue,
            };
            let dump = fields[4].parse().unwrap_or(0);
            let pass = fields[5].parse().unwrap_or(0);
            let _ = g.add_entry(FstabEntry {
                device: unescape_mounts_field(fields[0]),
                mount_point: unescape_mounts_field(fields[1]),
                fs_type,
                options: fields[3].to_string(),
                dump,
                pass,
            });
        }
        g
    }

    /// Scan the live kernel mount table at `/proc/self/mounts`.
    pub fn scan_proc_mounts() -> std::io::Result<Self> {
        let text = std::fs::read_to_string("/proc/self/mounts")?;
        Ok(Self::scan_mounts(&text))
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
    fn test_parse_fs_type_preserves_unknown_aaa() {
        // Arrange / Act / Assert — unknown types round-trip as Other so
        // mount scans never silently drop entries.
        assert_eq!(
            FsType::parse("zfs").unwrap(),
            FsType::Other("zfs".to_string())
        );
        assert_eq!(FsType::Other("zfs".to_string()).as_str(), "zfs");
    }

    #[test]
    fn test_scan_mounts_filters_pseudo_fs_aaa() {
        // Arrange — a mounts(5)-format snippet with real and pseudo mounts.
        let text = "sysfs /sys sysfs rw,nosuid 0 0\n\
                    proc /proc proc rw 0 0\n\
                    tmpfs /run tmpfs rw 0 0\n\
                    /dev/sda1 / ext4 rw,relatime 0 1\n\
                    /dev/sdb1 /data\\040disk xfs rw,noatime 0 2\n";
        // Act
        let g = Genfstab::scan_mounts(text);
        // Assert — only real filesystems survive, escapes decoded.
        let entries = g.list_entries();
        assert_eq!(entries.len(), 2);
        assert_eq!(entries[0].device, "/dev/sda1");
        assert_eq!(entries[0].fs_type, FsType::Ext4);
        assert_eq!(entries[1].mount_point, "/data disk");
        assert_eq!(entries[1].fs_type, FsType::Xfs);
        assert_eq!(entries[1].pass, 2);
    }

    #[test]
    fn test_scan_mounts_empty_input_aaa() {
        // Arrange / Act / Assert
        assert!(Genfstab::scan_mounts("").list_entries().is_empty());
        assert!(Genfstab::scan_mounts("garbage\n").list_entries().is_empty());
    }
}
