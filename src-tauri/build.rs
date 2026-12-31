fn main() {
    // Tauri embeds icons in the build script; without these dependencies Cargo
    // does not rebuild puredesk.exe when `npm run icon` replaces them.
    for icon in [
        "icons/icon.ico",
        "icons/icon.icns",
        "icons/icon.png",
        "icons/32x32.png",
        "icons/128x128.png",
        "icons/128x128@2x.png",
    ] {
        println!("cargo:rerun-if-changed={icon}");
    }
    tauri_build::build()
}
