use std::fs;
use std::io;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct DiskReading {
    pub mount_point: String,
    pub total_bytes: u64,
    pub free_bytes: u64,
    pub available_bytes: u64,
}

impl DiskReading {
    pub fn used_bytes(&self) -> u64 {
        self.total_bytes.saturating_sub(self.free_bytes)
    }

    pub fn used_percent(&self) -> f64 {
        if self.total_bytes == 0 {
            return 0.0;
        }
        (self.used_bytes() as f64 / self.total_bytes as f64) * 100.0
    }
}

/// Reads disk usage for a given mount point using statvfs syscall.
/// Pass "/" for root filesystem, or any other mounted path.
pub fn read_disk(mount_point: &str) -> Result<DiskReading, io::Error> {
    let path = Path::new(mount_point);

    if !path.exists() {
        return Err(io::Error::new(
            io::ErrorKind::NotFound,
            format!("mount point does not exist: {}", mount_point),
        ));
    }

    let stat = statvfs(path)?;

    Ok(DiskReading {
        mount_point: mount_point.to_string(),
        total_bytes: stat.total_bytes,
        free_bytes: stat.free_bytes,
        available_bytes: stat.available_bytes,
    })
}

/// Lists all mounted filesystems by reading /proc/mounts.
/// Returns mount points for real filesystems only — skips
/// tmpfs, devtmpfs, sysfs, proc, cgroup etc. (not useful for disk usage).
pub fn list_real_mounts() -> Result<Vec<String>, io::Error> {
    let contents = fs::read_to_string("/proc/mounts")?;
    let mut mounts = Vec::new();

    for line in contents.lines() {
        let mut parts = line.split_whitespace();
        let _device = parts.next();
        let mount_point = match parts.next() {
            Some(m) => m,
            None => continue,
        };
        let fs_type = match parts.next() {
            Some(t) => t,
            None => continue,
        };

        // Skip virtual/pseudo filesystems
        let skip = matches!(
            fs_type,
            "tmpfs" | "devtmpfs" | "sysfs" | "proc" | "cgroup"
            | "cgroup2" | "devpts" | "mqueue" | "hugetlbfs"
            | "overlay" | "nsfs" | "pstore"
        );

        if !skip {
            mounts.push(mount_point.to_string());
        }
    }

    Ok(mounts)
}

struct StatvfsResult {
    total_bytes: u64,
    free_bytes: u64,
    available_bytes: u64,
}

fn statvfs(path: &Path) -> Result<StatvfsResult, io::Error> {
    use std::mem::MaybeUninit;
    use std::os::unix::ffi::OsStrExt;
    use std::ffi::CString;

    let path_cstr = CString::new(path.as_os_str().as_bytes())
        .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "path contains null byte"))?;

    let mut stat: MaybeUninit<libc::statvfs> = MaybeUninit::uninit();

    let ret = unsafe { libc::statvfs(path_cstr.as_ptr(), stat.as_mut_ptr()) };

    if ret != 0 {
        return Err(io::Error::last_os_error());
    }

    let stat = unsafe { stat.assume_init() };

    let block_size = stat.f_frsize as u64;

    Ok(StatvfsResult {
        total_bytes: stat.f_blocks * block_size,
        free_bytes: stat.f_bfree * block_size,
        available_bytes: stat.f_bavail * block_size,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn reads_root_filesystem() {
        println!("Reading disk usage for /");
        let reading = read_disk("/").expect("should read root filesystem");
        println!("Reading: {:?}", reading);
        println!("Used: {} bytes ({:.2}%)", reading.used_bytes(), reading.used_percent());
        println!("Available: {} bytes", reading.available_bytes);

        assert!(reading.total_bytes > 0, "root filesystem should have nonzero total");
        assert!(reading.used_percent() < 100.0, "disk should not be 100% full");
        println!("Root filesystem check passed");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn lists_real_mounts_on_this_machine() {
        let mounts = list_real_mounts().expect("should list mounts");
        println!("Real mount points found: {:?}", mounts);
        // Not asserting non-empty: a minimal container might have very few
    }

    #[test]
    fn rejects_nonexistent_mount_point() {
        let result = read_disk("/this/does/not/exist/at/all");
        println!("Result: {:?}", result);
        assert!(result.is_err());
        println!("Correctly rejected nonexistent mount point");
    }

    #[test]
    fn used_percent_is_zero_when_total_is_zero() {
        let reading = DiskReading {
            mount_point: "/fake".to_string(),
            total_bytes: 0,
            free_bytes: 0,
            available_bytes: 0,
        };
        println!("Testing used_percent() with zero total...");
        assert_eq!(reading.used_percent(), 0.0);
        println!("Correctly returned 0.0 for zero-total disk");
    }
}