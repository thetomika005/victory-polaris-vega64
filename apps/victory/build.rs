fn main() {
    println!("cargo:rerun-if-changed=victory-agility.def");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        let definition =
            std::path::PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap())
                .join("victory-agility.def");
        // The SDK exports belong to the application binary only. Applying
        // this .def to integration-test executables leaves the test linker
        // with unresolved D3D12SDKPath and D3D12SDKVersion symbols.
        println!(
            "cargo:rustc-link-arg-bin=victory=/DEF:{}",
            definition.display()
        );
    }
}
