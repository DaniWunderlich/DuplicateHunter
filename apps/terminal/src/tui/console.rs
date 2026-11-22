use std::io;

/// Crossterm can also enable Windows VT output processing. Restore both modes,
/// including output flags, after all final escape sequences have been written.
#[derive(Clone, Copy)]
pub struct ConsoleModes {
    #[cfg(windows)]
    streams: [(usize, u32); 2],
}
impl ConsoleModes {
    pub fn capture() -> io::Result<Self> {
        #[cfg(windows)]
        {
            use windows_sys::Win32::System::Console::{
                GetConsoleMode, GetStdHandle, STD_INPUT_HANDLE, STD_OUTPUT_HANDLE,
            };
            let mut streams = [(0, 0); 2];
            for (index, stream) in [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE]
                .into_iter()
                .enumerate()
            {
                // SAFETY: standard handles are borrowed for the life of the TUI.
                let handle = unsafe { GetStdHandle(stream) };
                let mut mode = 0;
                // SAFETY: mode is a valid writable u32 and handle is checked by the API.
                if unsafe { GetConsoleMode(handle, &mut mode) } == 0 {
                    return Err(io::Error::last_os_error());
                }
                streams[index] = (handle as usize, mode);
            }
            Ok(Self { streams })
        }
        #[cfg(not(windows))]
        {
            Ok(Self {})
        }
    }
    pub fn restore(self) {
        #[cfg(windows)]
        for (handle, mode) in self.streams {
            // SAFETY: these are the still-borrowed standard handles captured on entry.
            let _ =
                unsafe { windows_sys::Win32::System::Console::SetConsoleMode(handle as _, mode) };
        }
    }
}
