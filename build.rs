fn main() {
    println!("cargo:rerun-if-changed=assets/ace.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }

    // The GUI is a Windows-subsystem application: launching it from Explorer or Start
    // must never create/attach a visible console. The separate ace CLI keeps the
    // default console subsystem because this linker argument is scoped to ace-gui.
    println!("cargo:rustc-link-arg-bin=ace-gui=/SUBSYSTEM:WINDOWS");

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
