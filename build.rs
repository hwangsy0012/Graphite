fn main() {
    println!("cargo:rerun-if-changed=assets/icons/graphite.ico");

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/icons/graphite.ico");
        res.set("ProductName", "Graphite");
        res.set(
            "FileDescription",
            "Graphite — Modernist Markdown Viewer & A4 Print Studio",
        );
        res.set("CompanyName", "Graphite");
        res.set("OriginalFilename", "graphite.exe");
        res.set("InternalName", "graphite");
        if let Err(err) = res.compile() {
            panic!("failed to embed Windows icon resource: {err}");
        }
    }
}
