//! Block devices, partitions and filesystem usage.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::context::Context;
use crate::error::Result;
use crate::model::{DiskInfo, MountInfo, Report};
use crate::sections::Sections;
use crate::util;

use super::Collector;
use super::inventory::{self, DfEntry, MountEntry};

pub struct StorageCollector;

impl Collector for StorageCollector {
    fn id(&self) -> &'static str {
        "linux.storage"
    }

    fn sections(&self) -> Sections {
        Sections::DISK
    }

    fn collect(&self, ctx: &Context, report: &mut Report) -> Result<()> {
        report.disks = (*disks(ctx)).clone();
        Ok(())
    }
}

/// Cached block-device inventory.
pub fn disks(ctx: &Context) -> Arc<Vec<DiskInfo>> {
    ctx.cached("linux.disks", || build_disks(ctx))
}

fn build_disks(ctx: &Context) -> Vec<DiskInfo> {
    let mounts = inventory::mounts(ctx);
    let usage = inventory::disk_usage(ctx);
    let mut disks = Vec::new();

    for path in util::list_dir(ctx.path("/sys/block")) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if skip_block(name) {
            continue;
        }
        let base = format!("/sys/block/{name}");
        let size_sectors = ctx.read_u64(&format!("{base}/size")).unwrap_or(0);
        let is_optical = name.starts_with("sr");
        if size_sectors == 0 && !is_optical {
            continue;
        }
        let removable = ctx
            .read_u64(&format!("{base}/removable"))
            .map(|value| value != 0)
            .unwrap_or(false);
        let read_only = ctx
            .read_u64(&format!("{base}/ro"))
            .map(|value| value != 0)
            .unwrap_or(false);
        let rotational = ctx
            .read_u64(&format!("{base}/queue/rotational"))
            .map(|value| value != 0);
        let transport = transport(ctx, &base);
        let kind = disk_kind(name, rotational, removable, transport.as_deref());

        let model = ctx
            .read(&format!("{base}/device/model"))
            .or_else(|| ctx.read(&format!("{base}/device/name")))
            .map(|value| util::sanitize_line(&value));
        let serial = ctx
            .read(&format!("{base}/device/serial"))
            .map(|value| ctx.privacy.serial(util::sanitize_line(&value)));
        let partitions = partition_names(ctx, name);
        let mountpoints = matching_mounts(ctx, name, &partitions, &mounts, &usage);

        disks.push(DiskInfo {
            name: name.to_string(),
            model,
            serial,
            size_bytes: if size_sectors == 0 {
                None
            } else {
                Some(size_sectors.saturating_mul(512))
            },
            kind,
            transport,
            removable,
            read_only,
            rotational,
            health: None,
            device: Some(format!("/dev/{name}")),
            mountpoints,
        });
    }

    disks.sort_by(|left, right| left.name.cmp(&right.name));
    disks
}

fn skip_block(name: &str) -> bool {
    name.starts_with("loop")
        || name.starts_with("ram")
        || name.starts_with("zram")
        || name.starts_with("fd")
}

fn transport(ctx: &Context, base: &str) -> Option<String> {
    let target = std::fs::read_link(ctx.path(base)).ok()?;
    let target = target.to_string_lossy().to_ascii_lowercase();
    for (needle, label) in [
        ("usb", "usb"),
        ("nvme", "nvme"),
        ("mmc", "mmc"),
        ("virtio", "virtio"),
        ("ata", "sata"),
        ("scsi", "scsi"),
        ("xen", "xen"),
        ("loop", "loop"),
    ] {
        if target.contains(needle) {
            return Some(label.to_string());
        }
    }
    None
}

fn disk_kind(
    name: &str,
    rotational: Option<bool>,
    removable: bool,
    transport: Option<&str>,
) -> String {
    if name.starts_with("nvme") {
        "nvme".to_string()
    } else if name.starts_with("mmcblk") {
        "mmc".to_string()
    } else if name.starts_with("sr") {
        "optical".to_string()
    } else if name.starts_with("dm-") {
        "lvm".to_string()
    } else if name.starts_with("md") {
        "raid".to_string()
    } else if name.starts_with("vd") || name.starts_with("xvd") || name.starts_with("zd") {
        "virtual".to_string()
    } else if removable && transport == Some("usb") {
        "usb".to_string()
    } else if rotational == Some(false) {
        "ssd".to_string()
    } else {
        "hdd".to_string()
    }
}

fn partition_names(ctx: &Context, disk: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let base = format!("/sys/block/{disk}");
    for path in util::list_dir(ctx.path(&base)) {
        let Some(name) = path.file_name().and_then(|name| name.to_str()) else {
            continue;
        };
        if name == disk || name.starts_with("slaves") || name.starts_with("holders") {
            continue;
        }
        if path.join("partition").exists() {
            names.insert(name.to_string());
        }
    }
    names
}

fn matching_mounts(
    ctx: &Context,
    disk: &str,
    partitions: &BTreeSet<String>,
    mounts: &[MountEntry],
    usage: &[DfEntry],
) -> Vec<MountInfo> {
    let mut result = Vec::new();
    for mount in mounts {
        if util::is_pseudo_fs(&mount.fs_type) {
            continue;
        }
        let Some(source) = mount.source.split('[').next() else {
            continue;
        };
        if !source.starts_with("/dev/") {
            continue;
        }
        let Some(source_name) = source.rsplit('/').next() else {
            continue;
        };
        let resolved = std::fs::canonicalize(ctx.path(source))
            .ok()
            .and_then(|path| {
                path.file_name()
                    .map(|name| name.to_string_lossy().into_owned())
            });
        let matches = source_name == disk
            || partitions.contains(source_name)
            || resolved.as_deref() == Some(disk)
            || resolved
                .as_deref()
                .is_some_and(|name| partitions.contains(name));
        if !matches {
            continue;
        }
        let usage = usage
            .iter()
            .find(|entry| entry.mount_point == mount.mount_point);
        let total = usage.map(|entry| entry.total_bytes);
        let free = usage.map(|entry| entry.free_bytes);
        let used = usage.map(|entry| entry.used_bytes);
        let percent = usage.and_then(|entry| {
            entry
                .percent_used
                .or_else(|| util::percent(entry.used_bytes, entry.total_bytes))
        });
        result.push(MountInfo {
            mount_point: ctx.privacy.path(&mount.mount_point),
            source: Some(mount.source.clone()),
            fs_type: mount.fs_type.clone(),
            total_bytes: total,
            free_bytes: free,
            used_bytes: used,
            percent_used: percent,
            read_only: mount.read_only,
        });
    }
    result.sort_by(|left, right| left.mount_point.cmp(&right.mount_point));
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_disks() {
        assert_eq!(
            disk_kind("nvme0n1", Some(false), false, Some("nvme")),
            "nvme"
        );
        assert_eq!(disk_kind("sda", Some(true), false, Some("sata")), "hdd");
        assert_eq!(disk_kind("sdb", Some(false), false, Some("sata")), "ssd");
        assert_eq!(disk_kind("sdc", Some(true), true, Some("usb")), "usb");
        assert_eq!(disk_kind("mmcblk0", None, false, Some("mmc")), "mmc");
        assert_eq!(disk_kind("sr0", None, true, Some("sata")), "optical");
    }

    #[test]
    fn skips_pseudo_block_devices() {
        assert!(skip_block("loop0"));
        assert!(skip_block("zram0"));
        assert!(!skip_block("nvme0n1"));
    }
}
