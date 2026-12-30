use std::path::PathBuf;

fn main() {
    let manifest_dir = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR").unwrap());
    let root = manifest_dir.parent().unwrap();
    let ico_path = root.join("assets").join("icons").join("graphite.ico");
    let payload_path = root
        .join(".rust-env")
        .join("target")
        .join("installer_payload")
        .join("graphite.exe.gz");

    println!("cargo:rerun-if-changed={}", ico_path.display());
    println!("cargo:rerun-if-changed={}", payload_path.display());

    if !payload_path.exists() {
        panic!(
            "Installer payload missing: {}. Run tools/build_release_artifacts.ps1 first.",
            payload_path.display()
        );
    }

    println!(
        "cargo:rustc-env=GRAPHITE_PAYLOAD_PATH={}",
        payload_path.display()
    );

    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut res = winresource::WindowsResource::new();
        res.set_icon(ico_path.to_str().unwrap());
        res.set("ProductName", "Graphite Setup");
        res.set("FileDescription", "Graphite v1.0.0 Windows 11 Installer");
        res.set("CompanyName", "Graphite");
        res.set("OriginalFilename", "Graphite_Setup_v1.0.0.exe");
        res.set("InternalName", "graphite_setup");
        if let Err(err) = res.compile() {
            panic!("failed to embed Windows setup icon resource: {err}");
        }
    }
}
