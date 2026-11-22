use crate::{
    EventKind, NativePath, ScanPhase,
    platform::{Snapshot, open_readonly, path_without_links},
    scanner::ScanControl,
};
use std::{
    io::{self, Read, Seek, SeekFrom},
    path::Path,
};

const SAMPLE: u64 = 64 * 1024;
const BUFFER: usize = 64 * 1024;

pub(crate) fn hash(
    path: &Path,
    expected: &Snapshot,
    phase: ScanPhase,
    control: &ScanControl,
) -> io::Result<String> {
    if control.is_cancelled() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    path_without_links(path)?;
    let mut file = open_readonly(path)?;
    if Snapshot::from_file(&file)? != *expected {
        return Err(changed());
    }
    let native = NativePath::new(path);
    let mut hasher = blake3::Hasher::new();
    if phase == ScanPhase::PartialHash && expected.size > SAMPLE * 2 {
        read_range(&mut file, SAMPLE, &mut hasher, control, &native, phase)?;
        file.seek(SeekFrom::Start(expected.size - SAMPLE))?;
        read_range(&mut file, SAMPLE, &mut hasher, control, &native, phase)?;
    } else {
        read_range(
            &mut file,
            expected.size,
            &mut hasher,
            control,
            &native,
            phase,
        )?;
        let mut extra = [0];
        if file.read(&mut extra)? != 0 {
            return Err(changed());
        }
    }
    if control.is_cancelled() {
        return Err(io::ErrorKind::Interrupted.into());
    }
    if Snapshot::from_file(&file)? != *expected {
        return Err(changed());
    }
    // Check the path as well as the handle: detect replacement/rename and symlink swaps.
    drop(file);
    validate(path, expected)?;
    Ok(hasher.finalize().to_hex().to_string())
}

fn read_range(
    file: &mut std::fs::File,
    mut remaining: u64,
    hasher: &mut blake3::Hasher,
    control: &ScanControl,
    path: &NativePath,
    phase: ScanPhase,
) -> io::Result<()> {
    let mut buffer = [0; BUFFER];
    while remaining > 0 {
        if control.is_cancelled() {
            return Err(io::ErrorKind::Interrupted.into());
        }
        let amount = usize::try_from(remaining.min(BUFFER as u64)).expect("bounded chunk");
        let read = match file.read(&mut buffer[..amount]) {
            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
            result => result?,
        };
        if read == 0 {
            return Err(changed());
        }
        hasher.update(&buffer[..read]);
        remaining -= read as u64;
        control.add_bytes(read as u64);
        control.emit(EventKind::HashProgress, phase, Some(path.clone()));
    }
    Ok(())
}

pub(crate) fn validate(path: &Path, expected: &Snapshot) -> io::Result<()> {
    path_without_links(path)?;
    let file = open_readonly(path)?;
    if Snapshot::from_file(&file)? != *expected {
        return Err(changed());
    }
    Ok(())
}

fn changed() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "file changed during scan")
}
