// Embeds assets/icon.ico into the Windows .exe so Explorer and the taskbar show the app icon.
// The window icon itself is set at runtime in main.rs (all platforms).
fn main() {
    println!("cargo:rerun-if-changed=assets/icon.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icon.ico");
        res.compile().expect("failed to embed Windows icon resource");
    }
}
