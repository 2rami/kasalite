// Windows: the exe carries the same icon as the installer's shortcuts. Without it the desktop shortcut that points at
// the exe and the running window's taskbar button showed Windows' blank program icon.
fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=wix/app.ico");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("wix/app.ico");
        if let Err(e) = res.compile() {
            println!("cargo:warning=winresource icon embed failed: {e}");
        }
    }
}
