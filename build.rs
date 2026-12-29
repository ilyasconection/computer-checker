use std::env;
use std::path::Path;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=aset");
    let aset = Path::new(&env::var("CARGO_MANIFEST_DIR").unwrap()).join("aset");
    let gerak = aset.join("logo.gif");
    let logo = if gerak.exists() {
        gerak
    } else {
        aset.join("ikon.png")
    };
    println!("cargo:rustc-env=LOGO={}", logo.display());
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let mut sumber = winresource::WindowsResource::new();
        sumber
            .set_icon("aset/ikon.ico")
            .set_manifest_file("aset/aplikasi.manifest")
            .set("ProductName", "Computer Checker")
            .set("FileDescription", "Computer Checker")
            .set("OriginalFilename", "computer-checker.exe")
            .set_language(0x0409);
        sumber
            .compile_for("computer-checker")
            .expect("the icon and manifest could not be added");
    }
}
