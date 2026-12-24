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
