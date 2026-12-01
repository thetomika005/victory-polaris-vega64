fn main() {
    println!("cargo:rerun-if-changed=victory-agility.def");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let definition =
            std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
                .join("victory-agility.def");
        println!("cargo:rustc-link-arg=/DEF:{}", definition.display());
    }
}