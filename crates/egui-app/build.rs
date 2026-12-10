//! The icon that goes inside the exe.
//!
//! Windows takes a program's own icon from its resource section: Explorer,
//! the taskbar, the Start menu entry and every shortcut that points at the
//! exe show it without reading a file next to the program. `icon.ico` is the
//! same artwork the installer draws (`installer.nsi`: `MUI_ICON`, the
//! shortcuts, `DisplayIcon`) and the same tile the title bars paint
//! (`assets/logo-tile.png`), so all of them agree.
//!
//! Only a Windows target has a resource section; on any other target this
//! does nothing.

fn main() {
    println!("cargo:rerun-if-changed=icon.ico");
    // the program being built is for Windows, also when the build runs on
    // another system (tools/legacy cross-compiles)
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut res = winresource::WindowsResource::new();
    res.set_icon("icon.ico");
    if let Err(e) = res.compile() {
        println!("cargo:warning=could not embed the Windows icon: {e}");
    }
}
