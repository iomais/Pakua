//! The notification-area icon.
//!
//! With "Minimize to the notification area" on, the caption's minimize button
//! hides the window and leaves the program's own icon in the notification
//! area; a double click on that icon brings the window back. The option is off
//! in Options, General, and the minimize button then does the ordinary thing.
//!
//! The icon is a hidden window on its own thread with a message loop, which is
//! what the notification area needs on Windows. Everything below is a no-op
//! elsewhere, so the crate still builds and runs on Linux.

use egui::ViewportCommand;

/// The option as the Options dialog shows it, on until it is turned off.
static OPTION_ON: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

pub fn set_option(on: bool) {
    OPTION_ON.store(on, std::sync::atomic::Ordering::SeqCst);
}

pub fn option() -> bool {
    OPTION_ON.load(std::sync::atomic::Ordering::SeqCst)
}

/// Whether a minimize should hide the window into the notification area
/// instead of the taskbar: the option has to be on, and the platform has to
/// have a notification area at all.
pub fn hides_to_tray() -> bool {
    option() && imp::AVAILABLE
}

/// True when the program went to the notification area instead of the taskbar.
pub fn to_tray(ctx: &egui::Context) -> bool {
    if !hides_to_tray() {
        return false;
    }
    imp::add_icon();
    ctx.send_viewport_cmd(ViewportCommand::Visible(false));
    true
}

/// Brings the window back if the icon was double-clicked since the last frame.
pub fn poll_restore(ctx: &egui::Context) {
    if imp::take_exit() {
        imp::remove_icon();
        ctx.send_viewport_cmd(ViewportCommand::Close);
        return;
    }
    if imp::take_restore() {
        imp::remove_icon();
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
    }
}

#[cfg(windows)]
mod imp {
    //! Shell_NotifyIconW, spelled out here so the crate keeps its small
    //! dependency list.

    use std::mem::size_of;
    use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};
    use std::sync::Once;

    pub const AVAILABLE: bool = true;

    type Hwnd = isize;
    type Hicon = isize;
    type Hinstance = isize;
    type Hmenu = isize;
    type Hbrush = isize;
    type Hcursor = isize;
    type WndProc = Option<unsafe extern "system" fn(Hwnd, u32, usize, isize) -> isize>;

    const NIM_ADD: u32 = 0;
    const NIM_DELETE: u32 = 2;
    const NIF_MESSAGE: u32 = 0x1;
    const NIF_ICON: u32 = 0x2;
    const NIF_TIP: u32 = 0x4;
    const WM_APP: u32 = 0x8000;
    const WM_LBUTTONDBLCLK: u32 = 0x0203;
    const WM_RBUTTONUP: u32 = 0x0205;
    const TPM_RETURNCMD: u32 = 0x0100;
    const TPM_RIGHTBUTTON: u32 = 0x0002;
    const TRAY_MESSAGE: u32 = WM_APP + 1;
    const HWND_MESSAGE: isize = -3;
    const TRAY_ID: u32 = 1;
    /// IDI_APPLICATION, the system's own application icon, as MAKEINTRESOURCE.
    const IDI_APPLICATION: *const u16 = 32512 as *const u16;

    #[repr(C)]
    struct WndClassExW {
        cb_size: u32,
        style: u32,
        wnd_proc: WndProc,
        cls_extra: i32,
        wnd_extra: i32,
        instance: Hinstance,
        icon: Hicon,
        cursor: Hcursor,
        background: Hbrush,
        menu_name: *const u16,
        class_name: *const u16,
        icon_small: Hicon,
    }

    /// NOTIFYICONDATAW, the full version: 976 bytes on 64-bit Windows.
    #[repr(C)]
    struct NotifyIconDataW {
        cb_size: u32,
        hwnd: Hwnd,
        id: u32,
        flags: u32,
        callback_message: u32,
        icon: Hicon,
        tip: [u16; 128],
        state: u32,
        state_mask: u32,
        info: [u16; 256],
        timeout_or_version: u32,
        info_title: [u16; 64],
        info_flags: u32,
        guid: [u8; 16],
        balloon_icon: Hicon,
    }

    #[repr(C)]
    struct Point {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: Point,
        private: u32,
    }

    const _: () = assert!(size_of::<NotifyIconDataW>() == 976);
    const _: () = assert!(size_of::<Msg>() == 48);

    #[link(name = "shell32")]
    extern "system" {
        fn Shell_NotifyIconW(message: u32, data: *mut NotifyIconDataW) -> i32;
        fn ExtractIconExW(file: *const u16, index: i32, large: *mut Hicon, small: *mut Hicon, count: u32) -> u32;
        fn LoadIconW(instance: Hinstance, name: *const u16) -> Hicon;
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassExW(class: *const WndClassExW) -> u16;
        #[allow(clippy::too_many_arguments)]
        fn CreateWindowExW(
            ex_style: u32,
            class: *const u16,
            name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: Hwnd,
            menu: Hmenu,
            instance: Hinstance,
            param: *mut core::ffi::c_void,
        ) -> Hwnd;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn PostMessageW(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> i32;
        fn GetCursorPos(point: *mut Point) -> i32;
        fn SetForegroundWindow(hwnd: Hwnd) -> i32;
        fn CreatePopupMenu() -> Hmenu;
        fn AppendMenuW(menu: Hmenu, flags: u32, id: usize, text: *const u16) -> i32;
        fn TrackPopupMenu(menu: Hmenu, flags: u32, x: i32, y: i32, reserved: i32, hwnd: Hwnd, rect: *const core::ffi::c_void) -> i32;
        fn DestroyMenu(menu: Hmenu) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Hinstance;
    }

    static STARTED: Once = Once::new();
    static RESTORE: AtomicBool = AtomicBool::new(false);
    static EXIT: AtomicBool = AtomicBool::new(false);
    static WINDOW: AtomicIsize = AtomicIsize::new(0);

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn blank() -> NotifyIconDataW {
        NotifyIconDataW {
            cb_size: size_of::<NotifyIconDataW>() as u32,
            hwnd: 0,
            id: TRAY_ID,
            flags: 0,
            callback_message: 0,
            icon: 0,
            tip: [0; 128],
            state: 0,
            state_mask: 0,
            info: [0; 256],
            timeout_or_version: 0,
            info_title: [0; 64],
            info_flags: 0,
            guid: [0; 16],
            balloon_icon: 0,
        }
    }

    fn put_tip(nid: &mut NotifyIconDataW, text: &str) {
        for (slot, ch) in nid.tip.iter_mut().zip(text.encode_utf16()) {
            *slot = ch;
        }
    }

    unsafe extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, wparam: usize, lparam: isize) -> isize {
        if msg == TRAY_MESSAGE {
            match lparam as u32 & 0xffff {
                WM_LBUTTONDBLCLK => {
                    RESTORE.store(true, Ordering::SeqCst);
                    return 0;
                }
                WM_RBUTTONUP => {
                    let mut at = Point { x: 0, y: 0 };
                    GetCursorPos(&mut at);
                    let menu = CreatePopupMenu();
                    if menu != 0 {
                        AppendMenuW(menu, 0, 1, wide("Open Pakua").as_ptr());
                        AppendMenuW(menu, 0, 2, wide("Exit").as_ptr());
                        SetForegroundWindow(hwnd);
                        let picked = TrackPopupMenu(
                            menu,
                            TPM_RETURNCMD | TPM_RIGHTBUTTON,
                            at.x,
                            at.y,
                            0,
                            hwnd,
                            std::ptr::null(),
                        );
                        DestroyMenu(menu);
                        PostMessageW(hwnd, 0, 0, 0);
                        match picked {
                            1 => RESTORE.store(true, Ordering::SeqCst),
                            2 => EXIT.store(true, Ordering::SeqCst),
                            _ => {}
                        }
                    }
                    return 0;
                }
                _ => {}
            }
        }
        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    /// Start the icon's thread the first time the program goes to the tray.
    pub fn add_icon() {
        STARTED.call_once(|| {
            std::thread::spawn(|| unsafe {
                let class = wide("PakuaTrayIcon");
                let instance = GetModuleHandleW(std::ptr::null());
                let wc = WndClassExW {
                    cb_size: size_of::<WndClassExW>() as u32,
                    style: 0,
                    wnd_proc: Some(wnd_proc),
                    cls_extra: 0,
                    wnd_extra: 0,
                    instance,
                    icon: 0,
                    cursor: 0,
                    background: 0,
                    menu_name: std::ptr::null(),
                    class_name: class.as_ptr(),
                    icon_small: 0,
                };
                if RegisterClassExW(&wc) == 0 {
                    return;
                }
                let hwnd = CreateWindowExW(
                    0,
                    class.as_ptr(),
                    class.as_ptr(),
                    0,
                    0,
                    0,
                    0,
                    0,
                    HWND_MESSAGE,
                    0,
                    instance,
                    std::ptr::null_mut(),
                );
                if hwnd == 0 {
                    return;
                }
                WINDOW.store(hwnd, Ordering::SeqCst);
                // the program's own icon, the one the exe carries
                let (mut large, mut small): (Hicon, Hicon) = (0, 0);
                if let Ok(exe) = std::env::current_exe() {
                    let exe = wide(&exe.to_string_lossy());
                    ExtractIconExW(exe.as_ptr(), 0, &mut large, &mut small, 1);
                }
                let mut nid = blank();
                nid.hwnd = hwnd;
                nid.flags = NIF_MESSAGE | NIF_ICON | NIF_TIP;
                nid.callback_message = TRAY_MESSAGE;
                let mut icon = if large != 0 { large } else { small };
                if icon == 0 {
                    // a build with no icon resource still gets a visible icon
                    icon = LoadIconW(0, IDI_APPLICATION);
                }
                nid.icon = icon;
                put_tip(&mut nid, "Pakua");
                Shell_NotifyIconW(NIM_ADD, &mut nid);
                let mut msg: Msg = std::mem::zeroed();
                while GetMessageW(&mut msg, 0, 0, 0) > 0 {
                    TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            });
        });
    }

    pub fn remove_icon() {
        let hwnd = WINDOW.load(Ordering::SeqCst);
        if hwnd == 0 {
            return;
        }
        let mut nid = blank();
        nid.hwnd = hwnd;
        unsafe {
            Shell_NotifyIconW(NIM_DELETE, &mut nid);
        }
    }

    pub fn take_restore() -> bool {
        RESTORE.swap(false, Ordering::SeqCst)
    }

    pub fn take_exit() -> bool {
        EXIT.swap(false, Ordering::SeqCst)
    }

    #[cfg(test)]
    pub fn poke_restore() {
        RESTORE.store(true, Ordering::SeqCst);
    }

    #[cfg(test)]
    pub fn poke_exit() {
        EXIT.store(true, Ordering::SeqCst);
    }
}

#[cfg(not(windows))]
mod imp {
    pub const AVAILABLE: bool = false;
    pub fn add_icon() {}
    pub fn remove_icon() {}
    pub fn take_restore() -> bool {
        false
    }
    pub fn take_exit() -> bool {
        false
    }

    #[cfg(test)]
    pub fn poke_restore() {}

    #[cfg(test)]
    pub fn poke_exit() {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_option_off_never_hides_the_window() {
        set_option(false);
        assert!(!hides_to_tray());
        let ctx = egui::Context::default();
        assert!(!to_tray(&ctx), "with the option off the window must stay in the taskbar");
        set_option(true);
    }

    #[test]
    fn hiding_needs_both_the_option_and_a_tray() {
        set_option(true);
        assert_eq!(hides_to_tray(), imp::AVAILABLE);
    }

    #[test]
    fn a_restore_is_taken_once() {
        imp::poke_restore();
        let ctx = egui::Context::default();
        poll_restore(&ctx);
        assert!(!imp::take_restore(), "the restore flag is consumed by the frame that acts on it");
    }

    #[test]
    fn the_menu_exit_is_taken_once() {
        imp::poke_exit();
        let ctx = egui::Context::default();
        poll_restore(&ctx);
        assert!(!imp::take_exit(), "the exit flag is consumed by the frame that acts on it");
    }
}
