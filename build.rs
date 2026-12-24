fn main() {
    println!("cargo:rerun-if-changed=assets/ace.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    let mut resources = winresource::WindowsResource::new();
    resources
        .set_icon("assets/ace.ico")
        .set("FileDescription", "ACE — Adaptive Copy Engine")
        .set("ProductName", "ACE — Adaptive Copy Engine")
        .set("OriginalFilename", "ace-gui.exe");
    resources
        .compile()
        .expect("failed to embed the ACE Windows icon resource");
}
