//! Explorer's own "Automatically hide the taskbar": an older build of the Dock turned it on and noted the user's own value in
//! `taskbar-autohide-before` in the settings folder. This build never changes it; [`release`] puts a noted value back (and removes
//! the note) so a user who had that build is not left with a taskbar that hides itself.

use std::path::{Path, PathBuf};

use windows::Win32::UI::Shell::{ABM_GETSTATE, ABM_SETSTATE, ABS_ALWAYSONTOP, ABS_AUTOHIDE, APPBARDATA, SHAppBarMessage};

/// The note of the user's own value, in the settings folder.
pub const NOTE_FILE: &str = "taskbar-autohide-before";

/// The taskbar's state flags now (`None` without Explorer's taskbar window).
fn state() -> Option<u32> {
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    use windows::core::w;
    // SAFETY: a window lookup and one shell message with a plain data block.
    unsafe {
        let tray = FindWindowW(w!("Shell_TrayWnd"), None).ok()?;
        let mut d = APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: tray, ..Default::default() };
        Some(SHAppBarMessage(ABM_GETSTATE, &mut d) as u32)
    }
}

fn set_autohide(on: bool) {
    use windows::Win32::UI::WindowsAndMessaging::FindWindowW;
    use windows::core::w;
    // SAFETY: as in `state`.
    unsafe {
        let Ok(tray) = FindWindowW(w!("Shell_TrayWnd"), None) else { return };
        let mut d = APPBARDATA {
            cbSize: size_of::<APPBARDATA>() as u32,
            hWnd: tray,
            lParam: windows::Win32::Foundation::LPARAM((if on { ABS_AUTOHIDE } else { 0 } | ABS_ALWAYSONTOP) as isize),
            ..Default::default()
        };
        SHAppBarMessage(ABM_SETSTATE, &mut d);
    }
}

fn note(dir: &Path) -> PathBuf {
    dir.join(NOTE_FILE)
}

/// What the note says the user's own value was (`None`: no note).
pub fn noted(dir: &Path) -> Option<bool> {
    std::fs::read_to_string(note(dir)).ok().map(|s| s.trim() == "1")
}

/// The noted value goes back and the note goes. Nothing is done without a note; the note is kept when Explorer is not there to ask.
pub fn release(dir: &Path) {
    let Some(before) = noted(dir) else { return };
    match state() {
        Some(now) => {
            if (now & ABS_AUTOHIDE != 0) != before {
                set_autohide(before);
            }
        }
        None => return,
    }
    let _ = std::fs::remove_file(note(dir));
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_note_reads_back_and_a_missing_note_is_none() {
        let dir = std::env::temp_dir().join(format!("rf-autohide-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        assert_eq!(super::noted(&dir), None);
        std::fs::write(dir.join(super::NOTE_FILE), "1").unwrap();
        assert_eq!(super::noted(&dir), Some(true));
        std::fs::write(dir.join(super::NOTE_FILE), "0\n").unwrap();
        assert_eq!(super::noted(&dir), Some(false));
        let _ = std::fs::remove_dir_all(&dir);
    }
}
