use anyhow::Result;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AutoPasteOutcome {
    Pasted,
    AccessibilityPermissionNeeded,
    Failed(String),
}

/// Copies UTF-8 text to the OS system clipboard without external crate dependencies.
pub fn copy_text_to_clipboard(text: &str) -> Result<()> {
    #[cfg(target_os = "windows")]
    {
        win32_clip::set_clipboard_unicode(text)
    }

    #[cfg(target_os = "macos")]
    {
        macos_clip::set_clipboard_pbcopy(text)
    }

    #[cfg(target_os = "linux")]
    {
        linux_clip::set_clipboard(text)
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        let _ = text;
        Ok(())
    }
}

/// Simulates `Ctrl+V` (Windows/Linux) or `Cmd+V` (macOS) into the currently focused application.
/// Callers should copy text via [`copy_text_to_clipboard`] first so the user never loses text
/// even if OS accessibility permissions block synthetic keystrokes.
pub fn simulate_auto_paste() -> AutoPasteOutcome {
    #[cfg(target_os = "windows")]
    {
        win32_clip::send_ctrl_v()
    }

    #[cfg(target_os = "macos")]
    {
        macos_clip::send_cmd_v()
    }

    #[cfg(target_os = "linux")]
    {
        linux_clip::send_ctrl_v()
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
    {
        AutoPasteOutcome::Pasted
    }
}

#[cfg(target_os = "windows")]
mod win32_clip {
    use super::{AutoPasteOutcome, Result};
    use anyhow::anyhow;
    use std::ptr;
    use std::thread;
    use std::time::{Duration, Instant};

    const CF_UNICODETEXT: u32 = 13;
    const GMEM_MOVEABLE: u32 = 0x0002;
    const INPUT_KEYBOARD: u32 = 1;
    const KEYEVENTF_KEYUP: u32 = 0x0002;

    const VK_SHIFT: i32 = 0x10;
    const VK_CONTROL: u16 = 0x11;
    const VK_MENU: i32 = 0x12;
    const VK_V: u16 = 0x56;
    const VK_LWIN: i32 = 0x5B;
    const VK_RWIN: i32 = 0x5C;

    #[derive(Copy, Clone)]
    #[repr(C)]
    struct MouseInput {
        dx: i32,
        dy: i32,
        mouse_data: u32,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[derive(Copy, Clone)]
    #[repr(C)]
    struct KeybdInput {
        w_vk: u16,
        w_scan: u16,
        dw_flags: u32,
        time: u32,
        dw_extra_info: usize,
    }

    #[derive(Copy, Clone)]
    #[repr(C)]
    pub(super) union InputUnion {
        mi: MouseInput,
        ki: KeybdInput,
    }

    #[derive(Copy, Clone)]
    #[repr(C)]
    pub(super) struct Input {
        input_type: u32,
        u: InputUnion,
    }

    #[link(name = "user32")]
    extern "system" {
        fn OpenClipboard(hwnd_new_owner: *mut core::ffi::c_void) -> i32;
        fn CloseClipboard() -> i32;
        fn EmptyClipboard() -> i32;
        fn SetClipboardData(u_format: u32, h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        fn GetAsyncKeyState(v_key: i32) -> i16;
        fn SendInput(c_inputs: u32, p_inputs: *const Input, cb_size: i32) -> u32;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GlobalAlloc(u_flags: u32, dw_bytes: usize) -> *mut core::ffi::c_void;
        fn GlobalLock(h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        fn GlobalUnlock(h_mem: *mut core::ffi::c_void) -> i32;
        fn GlobalFree(h_mem: *mut core::ffi::c_void) -> *mut core::ffi::c_void;
        fn GetLastError() -> u32;
    }

    pub fn set_clipboard_unicode(text: &str) -> Result<()> {
        let wide: Vec<u16> = text.encode_utf16().chain(std::iter::once(0)).collect();
        let byte_len = wide.len() * std::mem::size_of::<u16>();

        let mut opened = false;
        for _ in 0..6 {
            if unsafe { OpenClipboard(ptr::null_mut()) } != 0 {
                opened = true;
                break;
            }
            thread::sleep(Duration::from_millis(15));
        }
        if !opened {
            let err = unsafe { GetLastError() };
            return Err(anyhow!("OpenClipboard failed (win32 error {})", err));
        }

        let res = unsafe {
            let _ = EmptyClipboard();
            let hmem = GlobalAlloc(GMEM_MOVEABLE, byte_len);
            if hmem.is_null() {
                Err(anyhow!("GlobalAlloc failed for clipboard payload"))
            } else {
                let dst = GlobalLock(hmem) as *mut u16;
                if dst.is_null() {
                    let _ = GlobalFree(hmem);
                    Err(anyhow!("GlobalLock failed for clipboard payload"))
                } else {
                    ptr::copy_nonoverlapping(wide.as_ptr(), dst, wide.len());
                    let _ = GlobalUnlock(hmem);
                    let placed = SetClipboardData(CF_UNICODETEXT, hmem);
                    if placed.is_null() {
                        let err = GetLastError();
                        let _ = GlobalFree(hmem);
                        Err(anyhow!("SetClipboardData failed (win32 error {})", err))
                    } else {
                        Ok(())
                    }
                }
            }
        };

        unsafe {
            let _ = CloseClipboard();
        }
        res
    }

    fn key_down(vk: i32) -> bool {
        (unsafe { GetAsyncKeyState(vk) } as u16 & 0x8000) != 0
    }

    fn make_key_event(vk: u16, flags: u32) -> Input {
        Input {
            input_type: INPUT_KEYBOARD,
            u: InputUnion {
                ki: KeybdInput {
                    w_vk: vk,
                    w_scan: 0,
                    dw_flags: flags,
                    time: 0,
                    dw_extra_info: 0,
                },
            },
        }
    }

    pub fn send_ctrl_v() -> AutoPasteOutcome {
        // Wait briefly for shortcut modifiers (Alt / Shift / Win) to release so Ctrl+V isn't
        // interpreted as Ctrl+Alt+V or Ctrl+Shift+V by the focused application.
        let deadline = Instant::now() + Duration::from_millis(320);
        while Instant::now() < deadline {
            if !key_down(VK_MENU)
                && !key_down(VK_SHIFT)
                && !key_down(VK_LWIN)
                && !key_down(VK_RWIN)
            {
                break;
            }
            thread::sleep(Duration::from_millis(14));
        }
        thread::sleep(Duration::from_millis(25));

        let inputs = [
            make_key_event(VK_CONTROL, 0),
            make_key_event(VK_V, 0),
            make_key_event(VK_V, KEYEVENTF_KEYUP),
            make_key_event(VK_CONTROL, KEYEVENTF_KEYUP),
        ];

        let sent = unsafe {
            SendInput(
                inputs.len() as u32,
                inputs.as_ptr(),
                std::mem::size_of::<Input>() as i32,
            )
        };
        if sent == inputs.len() as u32 {
            AutoPasteOutcome::Pasted
        } else {
            let err = unsafe { GetLastError() };
            AutoPasteOutcome::Failed(format!("SendInput sent {}/4 (win32 error {})", sent, err))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn test_win32_input_struct_abi_size() {
            #[cfg(target_pointer_width = "64")]
            assert_eq!(std::mem::size_of::<Input>(), 40);
            #[cfg(target_pointer_width = "32")]
            assert_eq!(std::mem::size_of::<Input>(), 28);
        }
    }
}

#[cfg(target_os = "macos")]
mod macos_clip {
    use super::{AutoPasteOutcome, Result};
    use anyhow::anyhow;
    use std::io::Write;
    use std::process::{Command, Stdio};
    use std::thread;
    use std::time::Duration;

    const K_CG_HID_EVENT_TAP: u32 = 0;
    const K_CG_EVENT_SOURCE_STATE_HID_SYSTEM: i32 = 1;
    const K_VK_ANSI_V: u16 = 0x09;
    const K_CG_EVENT_FLAG_MASK_COMMAND: u64 = 0x0010_0000;

    type CGEventRef = *mut core::ffi::c_void;
    type CGEventSourceRef = *mut core::ffi::c_void;

    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXIsProcessTrusted() -> u8;
        fn CGEventSourceCreate(state_id: i32) -> CGEventSourceRef;
        fn CGEventCreateKeyboardEvent(
            source: CGEventSourceRef,
            virtual_key: u16,
            key_down: bool,
        ) -> CGEventRef;
        fn CGEventSetFlags(event: CGEventRef, flags: u64);
        fn CGEventPost(tap: u32, event: CGEventRef);
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        fn CFRelease(cf: *const core::ffi::c_void);
    }

    pub fn set_clipboard_pbcopy(text: &str) -> Result<()> {
        let mut child = Command::new("/usr/bin/pbcopy")
            .env("LANG", "en_US.UTF-8")
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| anyhow!("Failed to launch pbcopy: {}", e))?;

        if let Some(mut stdin) = child.stdin.take() {
            stdin
                .write_all(text.as_bytes())
                .map_err(|e| anyhow!("Failed to write to pbcopy stdin: {}", e))?;
        }
        let status = child
            .wait()
            .map_err(|e| anyhow!("Failed waiting for pbcopy: {}", e))?;
        if status.success() {
            Ok(())
        } else {
            Err(anyhow!("pbcopy exited with status {}", status))
        }
    }

    pub fn send_cmd_v() -> AutoPasteOutcome {
        if unsafe { AXIsProcessTrusted() } == 0 {
            return AutoPasteOutcome::AccessibilityPermissionNeeded;
        }
        thread::sleep(Duration::from_millis(45));

        unsafe {
            let source = CGEventSourceCreate(K_CG_EVENT_SOURCE_STATE_HID_SYSTEM);
            let down = CGEventCreateKeyboardEvent(source, K_VK_ANSI_V, true);
            let up = CGEventCreateKeyboardEvent(source, K_VK_ANSI_V, false);

            if down.is_null() || up.is_null() {
                if !down.is_null() {
                    CFRelease(down);
                }
                if !up.is_null() {
                    CFRelease(up);
                }
                if !source.is_null() {
                    CFRelease(source);
                }
                return AutoPasteOutcome::Failed("CGEventCreateKeyboardEvent returned null".into());
            }

            CGEventSetFlags(down, K_CG_EVENT_FLAG_MASK_COMMAND);
            CGEventSetFlags(up, K_CG_EVENT_FLAG_MASK_COMMAND);
            CGEventPost(K_CG_HID_EVENT_TAP, down);
            thread::sleep(Duration::from_millis(14));
            CGEventPost(K_CG_HID_EVENT_TAP, up);

            CFRelease(down);
            CFRelease(up);
            if !source.is_null() {
                CFRelease(source);
            }
        }

        AutoPasteOutcome::Pasted
    }
}

#[cfg(target_os = "linux")]
mod linux_clip {
    use super::{AutoPasteOutcome, Result};
    use anyhow::anyhow;
    use std::io::Write;
    use std::process::{Command, Stdio};
    use std::thread;
    use std::time::Duration;

    fn pipe_to_command(program: &str, args: &[&str], text: &str) -> Result<bool> {
        let mut child = match Command::new(program)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            Ok(c) => c,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(false),
            Err(e) => return Err(anyhow!("failed to spawn {}: {}", program, e)),
        };

        if let Some(mut stdin) = child.stdin.take() {
            stdin.write_all(text.as_bytes())?;
        }
        let status = child.wait()?;
        if status.success() {
            Ok(true)
        } else {
            Err(anyhow!("{} exited with status {}", program, status))
        }
    }

    pub fn set_clipboard(text: &str) -> Result<()> {
        let is_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        let candidates: &[(&str, &[&str])] = if is_wayland {
            &[
                ("wl-copy", &["--type", "text/plain;charset=utf-8"]),
                ("xclip", &["-selection", "clipboard"]),
                ("xsel", &["--clipboard", "--input"]),
            ]
        } else {
            &[
                ("xclip", &["-selection", "clipboard"]),
                ("xsel", &["--clipboard", "--input"]),
                ("wl-copy", &["--type", "text/plain;charset=utf-8"]),
            ]
        };

        let mut last_err: Option<anyhow::Error> = None;
        for (prog, args) in candidates {
            match pipe_to_command(prog, args, text) {
                Ok(true) => return Ok(()),
                Ok(false) => continue,
                Err(e) => last_err = Some(e),
            }
        }

        Err(last_err.unwrap_or_else(|| {
            anyhow!("No Linux clipboard utility found (install wl-clipboard, xclip, or xsel)")
        }))
    }

    fn run_paste_cmd(program: &str, args: &[&str]) -> Option<Result<(), String>> {
        match Command::new(program)
            .args(args)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
        {
            Ok(status) if status.success() => Some(Ok(())),
            Ok(status) => Some(Err(format!("{} exited with status {}", program, status))),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
            Err(e) => Some(Err(format!("failed to run {}: {}", program, e))),
        }
    }

    pub fn send_ctrl_v() -> AutoPasteOutcome {
        thread::sleep(Duration::from_millis(45));
        let is_wayland = std::env::var_os("WAYLAND_DISPLAY").is_some();
        let candidates: &[(&str, &[&str])] = if is_wayland {
            &[
                ("wtype", &["-M", "ctrl", "v", "-m", "ctrl"]),
                ("ydotool", &["key", "29:1", "47:1", "47:0", "29:0"]),
                ("xdotool", &["key", "--clearmodifiers", "ctrl+v"]),
            ]
        } else {
            &[
                ("xdotool", &["key", "--clearmodifiers", "ctrl+v"]),
                ("wtype", &["-M", "ctrl", "v", "-m", "ctrl"]),
                ("ydotool", &["key", "29:1", "47:1", "47:0", "29:0"]),
            ]
        };

        let mut last_err: Option<String> = None;
        for (prog, args) in candidates {
            match run_paste_cmd(prog, args) {
                Some(Ok(())) => return AutoPasteOutcome::Pasted,
                Some(Err(e)) => last_err = Some(e),
                None => continue,
            }
        }

        AutoPasteOutcome::Failed(last_err.unwrap_or_else(|| {
            "No auto-paste helper found (install wtype/ydotool on Wayland or xdotool on X11)"
                .into()
        }))
    }
}
