use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct Disk {
    pub name: String,
    pub mount: String,
    pub fs: String,
    pub total: u64,
    pub free: u64,
    pub used: u64,
    pub removable: bool,
}

fn system() -> String {
    if cfg!(windows) { std::env::var("SystemDrive").unwrap_or("C:".into()) + "\\" } else { "/".into() }
}

impl Disk {
    /// Recognizes the disk when it is connected again. Empty for the system disk. Mount
    /// points and drive letters are reused by other disks, so they are not part of it.
    pub fn id(&self) -> String {
        if self.mount == system() { String::new() } else { format!("{}|{}", self.name, self.total) }
    }
}

impl Disk {
    /// Bytes in use including what macOS counts as free, because it clears it when space
    /// runs low.
    pub fn occupied(&self) -> u64 {
        #[cfg(target_os = "macos")]
        if let Ok(path) = std::ffi::CString::new(self.mount.as_str()) {
            // SAFETY: statfs is plain old data. The path and the out-pointer are valid.
            let (rc, s) = unsafe {
                let mut s: libc::statfs = std::mem::zeroed();
                (libc::statfs(path.as_ptr(), &mut s), s)
            };
            if rc == 0 {
                return (s.f_blocks.saturating_sub(s.f_bavail) * u64::from(s.f_bsize)).max(self.used);
            }
        }
        self.used
    }
}

pub fn list() -> Vec<Disk> {
    let mut out: Vec<Disk> = Vec::new();
    let Ok(disks) = sysinfo::Disks::new_with_refreshed_list() else { return out };
    for d in disks.iter() {
        let mount = d.mount_point().to_string_lossy().into_owned();
        let total = d.total_space();
        // macOS mounts several helper volumes that share the main disk.
        if total == 0 || mount.starts_with("/System/Volumes") || mount.starts_with("/private/var/") {
            continue;
        }
        // Skip read-only volumes such as mounted installers. NTFS is kept, although
        // macOS mounts it read-only.
        let fs = d.file_system().to_string_lossy().into_owned();
        if d.is_read_only() && mount != "/" && !fs.to_lowercase().contains("ntfs") {
            continue;
        }
        if out.iter().any(|o| o.mount == mount) {
            continue;
        }
        let free = d.available_space().min(total);
        out.push(Disk {
            name: d.name().to_string_lossy().into_owned(),
            mount,
            fs,
            total,
            free,
            used: total - free,
            removable: d.is_removable(),
        });
    }
    let system = system();
    out.sort_by_key(|d| (d.mount != system, d.mount.clone()));
    out
}
