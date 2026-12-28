fn main() {
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() == Ok("msvc") {
            println!("cargo:rustc-link-arg-bins=/MANIFEST:NO");
        }
        winresource::WindowsResource::new()
            .set_icon("assets/vesper.ico")
            .set_manifest_file("packaging/windows/vesper.manifest")
            .set("ProductName", "Vesper VPS")
            .set("FileDescription", "Vesper VPS SSH Client")
            .compile()
            .unwrap();
    }
}
