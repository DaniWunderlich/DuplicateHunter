//! Mounted sources only. Discovery never traverses a source or starts a scan.
use crate::NativePath;
use serde::{Deserialize, Serialize};
use std::{io, path::PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceKind {
    Local,
    Removable,
    Network,
    Optical,
    Unknown,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Source {
    /// Selection identity, not a persistent device identity.
    pub id: String,
    pub path: NativePath,
    /// None when the path cannot be losslessly entered in a text-based GUI.
    pub input_path: Option<String>,
    pub kind: SourceKind,
    pub filesystem: Option<String>,
    /// Unknown rather than a drive letter or a transient Linux device number.
    pub volume_identity: Option<String>,
    pub available: bool,
    pub capacity: Option<u64>,
    pub free_bytes: Option<u64>,
}

pub fn from_path(path: PathBuf, kind: SourceKind, filesystem: Option<String>) -> Source {
    let native = NativePath::new(&path);
    let mut hash = blake3::Hasher::new();
    hash.update(native.encoding.as_bytes());
    hash.update(&native.raw);
    Source {
        id: hash.finalize().to_hex().to_string(),
        path: native,
        input_path: path.to_str().map(str::to_owned),
        kind,
        filesystem,
        volume_identity: None,
        available: path.is_dir(),
        capacity: None,
        free_bytes: None,
    }
}

#[cfg(target_os = "linux")]
pub fn discover() -> io::Result<Vec<Source>> {
    use std::{ffi::CString, mem::MaybeUninit, os::unix::ffi::OsStrExt};
    let mut sources = parse_mountinfo(&std::fs::read("/proc/self/mountinfo")?);
    // Bind-mounted files are not directory scan roots.
    sources.retain(|(source, _)| source.path.to_path_buf().is_ok_and(|p| !p.is_file()));
    // UUID links identify devices without confusing a reused mountpoint for a device.
    let uuids: Vec<_> = std::fs::read_dir("/dev/disk/by-uuid")
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .filter_map(|entry| Some((std::fs::canonicalize(entry.path()).ok()?, entry.file_name())))
        .collect();
    for (source, device) in &mut sources {
        if let Ok(device) = std::fs::canonicalize(&*device) {
            source.volume_identity = uuids
                .iter()
                .find(|(path, _)| path == &device)
                .map(|(_, uuid)| format!("uuid:{}", uuid.to_string_lossy()));
            if source.kind == SourceKind::Local
                && let Some(name) = device.file_name()
            {
                let sys = std::path::Path::new("/sys/class/block").join(name);
                let direct = std::fs::read_to_string(sys.join("removable")).ok();
                let parent = std::fs::canonicalize(&sys)
                    .ok()
                    .and_then(|p| p.parent().map(|p| p.join("removable")))
                    .and_then(|p| std::fs::read_to_string(p).ok());
                if direct.or(parent).is_some_and(|s| s.trim() == "1") {
                    source.kind = SourceKind::Removable;
                }
            }
        }
        if let Some(identity) = source.volume_identity.clone() {
            identify(source, identity.as_bytes());
        }
        if let Ok(path) = CString::new(source.path.to_path_buf()?.as_os_str().as_bytes()) {
            let mut stats = MaybeUninit::<libc::statvfs>::uninit();
            // SAFETY: CString and output buffer live for the syscall.
            if unsafe { libc::statvfs(path.as_ptr(), stats.as_mut_ptr()) } == 0 {
                // SAFETY: successful statvfs initialised the structure.
                let stats = unsafe { stats.assume_init() };
                source.capacity = stats.f_blocks.checked_mul(stats.f_frsize);
                source.free_bytes = stats.f_bavail.checked_mul(stats.f_frsize);
            }
        }
    }
    Ok(sources.into_iter().map(|(source, _)| source).collect())
}

#[cfg(target_os = "linux")]
fn parse_mountinfo(bytes: &[u8]) -> Vec<(Source, PathBuf)> {
    use std::{ffi::OsString, os::unix::ffi::OsStringExt};
    fn unescape(value: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        let mut i = 0;
        while i < value.len() {
            if value[i] == b'\\'
                && i + 3 < value.len()
                && value[i + 1..i + 4]
                    .iter()
                    .all(|n| (b'0'..=b'7').contains(n))
            {
                let n = (value[i + 1] - b'0') as u16 * 64
                    + (value[i + 2] - b'0') as u16 * 8
                    + (value[i + 3] - b'0') as u16;
                if let Ok(n) = u8::try_from(n) {
                    out.push(n);
                    i += 4;
                    continue;
                }
            }
            out.push(value[i]);
            i += 1;
        }
        out
    }
    let mut sources = Vec::new();
    for line in bytes.split(|n| *n == b'\n') {
        let fields: Vec<_> = line.split(|n| *n == b' ').collect();
        let Some(separator) = fields.iter().position(|f| *f == b"-") else {
            continue;
        };
        if separator < 6 || fields.len() < separator + 3 {
            continue;
        }
        let fs = String::from_utf8_lossy(fields[separator + 1]);
        if matches!(
            fs.as_ref(),
            "proc"
                | "sysfs"
                | "devtmpfs"
                | "devpts"
                | "tmpfs"
                | "cgroup"
                | "cgroup2"
                | "securityfs"
                | "debugfs"
                | "tracefs"
                | "pstore"
                | "mqueue"
                | "hugetlbfs"
                | "configfs"
                | "fusectl"
                | "autofs"
        ) {
            continue;
        }
        let path = PathBuf::from(OsString::from_vec(unescape(fields[4])));
        let device = PathBuf::from(OsString::from_vec(unescape(fields[separator + 2])));
        let kind = if matches!(
            fs.as_ref(),
            "cifs" | "smb3" | "nfs" | "nfs4" | "fuse.sshfs" | "9p"
        ) {
            SourceKind::Network
        } else if matches!(fs.as_ref(), "iso9660" | "udf") {
            SourceKind::Optical
        } else {
            SourceKind::Local
        };
        let mut source = from_path(path, kind, Some(fs.into_owned()));
        identify(&mut source, &fields[..3].concat());
        if !sources
            .iter()
            .any(|(s, _): &(Source, PathBuf)| s.id == source.id)
        {
            sources.push((source, device));
        }
    }
    sources.sort_by(|(a, _), (b, _)| a.path.raw.cmp(&b.path.raw));
    sources
}

#[cfg(windows)]
pub fn discover() -> io::Result<Vec<Source>> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::Storage::FileSystem::*;
    use windows_sys::Win32::System::WindowsProgramming::{
        DRIVE_CDROM, DRIVE_FIXED, DRIVE_REMOTE, DRIVE_REMOVABLE,
    };
    // SAFETY: null buffer with size zero requests the necessary allocation.
    let size = unsafe { GetLogicalDriveStringsW(0, std::ptr::null_mut()) };
    if size == 0 {
        return Err(io::Error::last_os_error());
    }
    let mut buffer = vec![0_u16; size as usize + 1];
    // SAFETY: buffer has the advertised writable length.
    let written = unsafe { GetLogicalDriveStringsW(buffer.len() as u32, buffer.as_mut_ptr()) };
    if written == 0 || written as usize >= buffer.len() {
        return Err(io::Error::last_os_error());
    }
    let mut result = Vec::new();
    for wide in buffer[..written as usize]
        .split(|c| *c == 0)
        .filter(|s| !s.is_empty())
    {
        let path = PathBuf::from(OsString::from_wide(wide));
        let wide: Vec<_> = wide.iter().copied().chain(Some(0)).collect();
        // SAFETY: drive path is a NUL-terminated UTF-16 string.
        let kind = match unsafe { GetDriveTypeW(wide.as_ptr()) } {
            DRIVE_FIXED => SourceKind::Local,
            DRIVE_REMOVABLE => SourceKind::Removable,
            DRIVE_REMOTE => SourceKind::Network,
            DRIVE_CDROM => SourceKind::Optical,
            _ => SourceKind::Unknown,
        };
        let mut source = from_path(path, kind, None);
        if source.available {
            let mut filesystem = vec![0_u16; 256];
            let mut serial = 0;
            // SAFETY: all non-null buffers have their advertised writable length.
            if unsafe {
                GetVolumeInformationW(
                    wide.as_ptr(),
                    std::ptr::null_mut(),
                    0,
                    &mut serial,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    filesystem.as_mut_ptr(),
                    filesystem.len() as u32,
                )
            } != 0
            {
                let end = filesystem
                    .iter()
                    .position(|n| *n == 0)
                    .unwrap_or(filesystem.len());
                source.filesystem = Some(String::from_utf16_lossy(&filesystem[..end]));
                identify(&mut source, &serial.to_le_bytes());
            }
        }
        let (mut free, mut capacity) = (0, 0);
        // SAFETY: input and output buffers are valid for the duration of the call.
        if unsafe {
            GetDiskFreeSpaceExW(
                wide.as_ptr(),
                &mut free,
                &mut capacity,
                std::ptr::null_mut(),
            )
        } != 0
        {
            source.capacity = Some(capacity);
            source.free_bytes = Some(free);
        }
        let mut guid = vec![0_u16; 128];
        // SAFETY: guid has its advertised length; input is NUL-terminated.
        if unsafe {
            GetVolumeNameForVolumeMountPointW(wide.as_ptr(), guid.as_mut_ptr(), guid.len() as u32)
        } != 0
        {
            let end = guid.iter().position(|n| *n == 0).unwrap_or(guid.len());
            source.volume_identity = Some(String::from_utf16_lossy(&guid[..end]));
        }
        if let Some(identity) = source.volume_identity.clone() {
            identify(&mut source, identity.as_bytes());
        }
        result.push(source);
    }
    Ok(result)
}

fn identify(source: &mut Source, identity: &[u8]) {
    let mut hash = blake3::Hasher::new();
    hash.update(source.id.as_bytes());
    hash.update(&[0]);
    hash.update(identity);
    source.id = hash.finalize().to_hex().to_string();
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn discover() -> io::Result<Vec<Source>> {
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(all(test, target_os = "linux"))]
mod tests {
    use super::*;
    #[test]
    fn mounts_preserve_escaped_and_native_paths_without_inventing_device_ids() {
        let mounts = parse_mountinfo(b"1 0 8:1 / / rw - ext4 /dev/a rw\n2 1 0:2 / /proc rw - proc proc rw\n3 1 0:3 / /media/my\\040disk rw - cifs //nas/share rw\n4 1 0:4 / /media/\xff rw - ext4 /dev/b rw\nbad\n");
        assert_eq!(mounts.len(), 3);
        assert!(
            mounts
                .iter()
                .any(|(s, _)| s.path.display == "/media/my disk" && s.kind == SourceKind::Network)
        );
        assert!(mounts.iter().any(|(s, _)| s.path.raw.ends_with(&[255])));
        assert!(mounts.iter().all(|(s, _)| s.volume_identity.is_none()));
    }
}
