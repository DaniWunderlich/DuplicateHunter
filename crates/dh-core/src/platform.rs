use crate::{FileIdentity, StorageInfo};
#[cfg(not(target_os = "linux"))]
use std::fs::OpenOptions;
use std::{
    fs::{self, File, Metadata},
    io,
    path::{Component, Path, PathBuf},
    time::SystemTime,
};

/// Reject symlink/reparse components before canonicalisation, including roots.
pub fn path_without_links(path: &Path) -> io::Result<PathBuf> {
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()?.join(path)
    };
    let mut cursor = PathBuf::new();
    for part in absolute.components() {
        if matches!(part, Component::CurDir) {
            continue;
        }
        cursor.push(part.as_os_str());
        // A Windows drive prefix (especially \\?\C:) is not a filesystem
        // object until its root separator has been appended.
        if matches!(part, Component::Prefix(_)) {
            continue;
        }
        let metadata = fs::symlink_metadata(&cursor)?;
        if is_link(&metadata) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "symbolic links/reparse points are not followed",
            ));
        }
    }
    fs::canonicalize(absolute)
}

pub(crate) fn is_link(metadata: &Metadata) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        metadata.file_attributes()
            & windows_sys::Win32::Storage::FileSystem::FILE_ATTRIBUTE_REPARSE_POINT
            != 0
    }
    #[cfg(unix)]
    {
        metadata.file_type().is_symlink()
    }
}

/// Read-only, non-following leaf open. Nonblocking avoids hanging on a FIFO swap.
pub fn open_readonly(path: &Path) -> io::Result<File> {
    #[cfg(target_os = "linux")]
    {
        use std::{
            ffi::CString,
            os::{fd::FromRawFd, unix::ffi::OsStrExt},
        };
        #[repr(C)]
        struct OpenHow {
            flags: u64,
            mode: u64,
            resolve: u64,
        }
        let path = CString::new(path.as_os_str().as_bytes())?;
        // NO_SYMLINKS and NO_MAGICLINKS apply to all path components atomically.
        let how = OpenHow {
            flags: (libc::O_RDONLY | libc::O_CLOEXEC | libc::O_NONBLOCK | libc::O_NOFOLLOW) as u64,
            mode: 0,
            resolve: 0x04 | 0x02,
        };
        // SAFETY: both pointers are live for the syscall; OpenHow matches Linux ABI.
        let fd = unsafe {
            libc::syscall(
                libc::SYS_openat2,
                libc::AT_FDCWD,
                path.as_ptr(),
                &how,
                std::mem::size_of::<OpenHow>(),
            )
        };
        if fd < 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: successful openat2 returns a new owned file descriptor.
        let file = unsafe { File::from_raw_fd(fd as i32) };
        if !file.metadata()?.is_file() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a regular file",
            ));
        }
        Ok(file)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let mut options = OpenOptions::new();
        options.read(true);
        #[cfg(unix)]
        {
            use std::os::unix::fs::OpenOptionsExt;
            options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
        }
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            use windows_sys::Win32::Storage::FileSystem::*;
            options
                .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT)
                .share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE);
        }
        let file = options.open(path)?;
        let metadata = file.metadata()?;
        if !metadata.is_file() || is_link(&metadata) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "not a regular file",
            ));
        }
        Ok(file)
    }
}

pub fn file_identity(file: &File) -> io::Result<Option<FileIdentity>> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let m = file.metadata()?;
        Ok(Some(FileIdentity {
            volume: m.dev(),
            index: m.ino(),
        }))
    }
    #[cfg(windows)]
    {
        use std::{mem::MaybeUninit, os::windows::io::AsRawHandle};
        use windows_sys::Win32::Storage::FileSystem::{
            BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
        };
        let mut info = MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
        // SAFETY: the borrowed File owns a live handle; the API initialises info on success.
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), info.as_mut_ptr()) } == 0 {
            return Ok(None);
        }
        // SAFETY: GetFileInformationByHandle succeeded above.
        let info = unsafe { info.assume_init() };
        Ok(Some(FileIdentity {
            volume: u64::from(info.dwVolumeSerialNumber),
            index: (u64::from(info.nFileIndexHigh) << 32) | u64::from(info.nFileIndexLow),
        }))
    }
}

/// Link count of the opened object, used to keep state writes away from source aliases.
pub fn file_link_count(file: &File) -> io::Result<u64> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        Ok(file.metadata()?.nlink())
    }
    #[cfg(windows)]
    {
        use std::{mem::MaybeUninit, os::windows::io::AsRawHandle};
        use windows_sys::Win32::Storage::FileSystem::{
            BY_HANDLE_FILE_INFORMATION, GetFileInformationByHandle,
        };
        let mut info = MaybeUninit::<BY_HANDLE_FILE_INFORMATION>::uninit();
        // SAFETY: File owns a live handle and the API initialises the struct on success.
        if unsafe { GetFileInformationByHandle(file.as_raw_handle(), info.as_mut_ptr()) } == 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: successful call above initialised the struct.
        Ok(u64::from(unsafe { info.assume_init() }.nNumberOfLinks))
    }
}

pub(crate) fn storage(file: &File) -> StorageInfo {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let Ok(metadata) = file.metadata() else {
            return StorageInfo::default();
        };
        let allocated_size = metadata.blocks().checked_mul(512);
        StorageInfo {
            allocated_size,
            // Block allocation alone cannot distinguish holes from compression/reflinks.
            sparse: None,
            compressed: None,
        }
    }
    #[cfg(windows)]
    {
        use std::{
            mem::MaybeUninit,
            os::windows::{fs::MetadataExt, io::AsRawHandle},
        };
        use windows_sys::Win32::Storage::FileSystem::*;
        let attributes = file.metadata().ok().map(|m| m.file_attributes());
        let allocated_size = attributes.and_then(|attributes| {
            if attributes & (FILE_ATTRIBUTE_SPARSE_FILE | FILE_ATTRIBUTE_COMPRESSED) != 0 {
                let mut info = MaybeUninit::<FILE_COMPRESSION_INFO>::uninit();
                // SAFETY: the live file handle and output buffer match this info class.
                let ok = unsafe {
                    GetFileInformationByHandleEx(
                        file.as_raw_handle(),
                        FileCompressionInfo,
                        info.as_mut_ptr().cast(),
                        std::mem::size_of::<FILE_COMPRESSION_INFO>() as u32,
                    )
                };
                if ok == 0 {
                    return None;
                }
                // SAFETY: successful query initialised info.
                u64::try_from(unsafe { info.assume_init() }.CompressedFileSize).ok()
            } else {
                // CompressionInfo returns the logical length for ordinary files,
                // not their cluster allocation (and misses resident NTFS data).
                let mut info = MaybeUninit::<FILE_STANDARD_INFO>::uninit();
                // SAFETY: the live file handle and output buffer match this info class.
                let ok = unsafe {
                    GetFileInformationByHandleEx(
                        file.as_raw_handle(),
                        FileStandardInfo,
                        info.as_mut_ptr().cast(),
                        std::mem::size_of::<FILE_STANDARD_INFO>() as u32,
                    )
                };
                if ok == 0 {
                    return None;
                }
                // SAFETY: successful query initialised info.
                u64::try_from(unsafe { info.assume_init() }.AllocationSize).ok()
            }
        });
        StorageInfo {
            allocated_size,
            sparse: attributes.map(|a| a & FILE_ATTRIBUTE_SPARSE_FILE != 0),
            compressed: attributes.map(|a| a & FILE_ATTRIBUTE_COMPRESSED != 0),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Snapshot {
    pub size: u64,
    pub modified: Option<SystemTime>,
    pub identity: Option<FileIdentity>,
    pub change_marker: Option<(i64, i64)>,
}

impl Snapshot {
    pub fn from_file(file: &File) -> io::Result<Self> {
        Self::from_metadata(&file.metadata()?, file_identity(file)?)
    }

    pub fn from_metadata(metadata: &Metadata, identity: Option<FileIdentity>) -> io::Result<Self> {
        #[cfg(unix)]
        let change_marker = {
            use std::os::unix::fs::MetadataExt;
            Some((metadata.ctime(), metadata.ctime_nsec()))
        };
        #[cfg(windows)]
        let change_marker = None;
        Ok(Self {
            size: metadata.len(),
            modified: metadata.modified().ok(),
            identity,
            change_marker,
        })
    }
}
