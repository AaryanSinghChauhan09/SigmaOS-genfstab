# SigmaOS-genfstab

Generate fstab entries for mounted filesystems.

## Description

SigmaOS component for automatically generating /etc/fstab entries for mounted filesystems during installation. Provides CLI commands to add entries, list entries, and render fstab content.

## Features

- fstab entry management with device, mount point, filesystem type
- Multiple filesystem types (Ext4, Btrfs, Xfs, Reiserfs, F2fs, Swap, Vfat, Ntfs)
- Dump and pass configuration
- Render fstab file content
- JSON persistence at `$XDG_STATE_HOME/sigmaos/genfstab.json`

## Usage

```bash
# Add entry
sigmaos-genfstab add /dev/sda1 / ext4 defaults 1 1

# Add swap
sigmaos-genfstab add /dev/sda2 none swap defaults 0 0

# List entries
sigmaos-genfstab list

# Render fstab
sigmaos-genfstab render
```

## Commands

- `add <device> <mount> <type> <options> <dump> <pass>` - Add a fstab entry
- `list` - List all entries
- `render` - Render fstab file content
- `path` - Show state file path

## Filesystem Types

- `ext4` - Standard Linux filesystem
- `btrfs` - Copy-on-write filesystem with snapshots
- `xfs` - High-performance filesystem
- `reiserfs` - Journaled filesystem
- `f2fs` - Flash-friendly filesystem
- `swap` - Swap partition
- `vfat` - FAT filesystem
- `ntfs` - NTFS filesystem

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-chroot](https://github.com/AaryanSinghChauhan09/SigmaOS-chroot) — Faithful port of the GNU coreutils chroot(1) support core:
- [SigmaOS-arch-install-scripts](https://github.com/AaryanSinghChauhan09/SigmaOS-arch-install-scripts) — Arch install scripts port — guided install planning
- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman) — Universal Pacman wrapper for SigmaOS. Delegates to the system's pacman while tracking installs in the SigmaOS solver DB. Supports install, remove, and search actions. Generates /etc/pacman.d/sigmaos.conf with core/extra mirrors if needed.
