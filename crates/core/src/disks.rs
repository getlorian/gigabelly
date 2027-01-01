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

/// Permanent id of the volume that holds `path`. Device numbers change when a disk is
/// connected again. `None` if the file system has no id, and on other systems.
#[cfg(target_os = "macos")]
pub fn volume(path: &std::path::Path) -> Option<String> {
    use std::os::unix::ffi::OsStrExt;
    #[repr(C)]
    struct Reply {
        len: u32,
        id: [u8; 16],
    }
    let path = std::ffi::CString::new(path.as_os_str().as_bytes()).ok()?;
    // SAFETY: both structs are plain old data. The paths are valid C strings, and the
    // length passed is the real size of the reply.
    let (rc, reply) = unsafe {
        let mut fs: libc::statfs = std::mem::zeroed();
        if libc::statfs(path.as_ptr(), &mut fs) != 0 {
            return None;
        }
        let mut ask: libc::attrlist = std::mem::zeroed();
        ask.bitmapcount = libc::ATTR_BIT_MAP_COUNT;
        ask.volattr = libc::ATTR_VOL_INFO | libc::ATTR_VOL_UUID;
        let mut reply = Reply { len: 0, id: [0; 16] };
        // Volume attributes are only available at the mount point.
        let rc = libc::getattrlist(fs.f_mntonname.as_ptr(), (&raw mut ask).cast(), (&raw mut reply).cast(), size_of::<Reply>(), 0);
        (rc, reply)
    };
    (rc == 0 && reply.len as usize == size_of::<Reply>() && reply.id != [0; 16]).then(|| reply.id.iter().map(|b| format!("{b:02x}")).collect())
}
#[cfg(not(target_os = "macos"))]
pub fn volume(_: &std::path::Path) -> Option<String> {
    None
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
