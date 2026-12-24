fn main() {
    println!("cargo:rerun-if-changed=assets/ace.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let version = std::env::var("CARGO_PKG_VERSION")
        .expect("Cargo must provide the package version");
    let file_version = format!("{version}.0");
    let mut resources = winresource::WindowsResource::new();
    resources
        .set_icon("assets/ace.ico")
        .set("FileDescription", "ACE — Adaptive Copy Engine")
        .set("ProductName", "ACE — Adaptive Copy Engine")
        .set("OriginalFilename", "ace-gui.exe")
        .set("FileVersion", &file_version)
        .set("ProductVersion", &file_version);
    resources
        .compile()
        .expect("failed to embed the ACE Windows icon resource");
}
