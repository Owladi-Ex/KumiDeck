//! Ikon dan keterangan versi untuk `KumiDeck.exe`.

fn main() {
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=../../assets/icon.ico");
    println!("cargo:rerun-if-changed=../../assets/tray32.rgba");
    println!("cargo:rerun-if-changed=../../public");

    #[cfg(target_os = "windows")]
    {
        let ikon = std::path::Path::new("../../assets/icon.ico");
        let mut res = winresource::WindowsResource::new();
        if ikon.exists() {
            res.set_icon(ikon.to_string_lossy().as_ref());
        }
        res.set("ProductName", "KumiDeck");
        res.set("FileDescription", "KumiDeck");
        res.set("CompanyName", "Owladi");
        res.set("LegalCopyright", "Owladi");
        res.set("OriginalFilename", "KumiDeck.exe");
        /* Versi angkanya diisi winresource dari Cargo.toml. */
        let versi = env!("CARGO_PKG_VERSION");
        res.set("ProductVersion", versi);
        res.set("FileVersion", &format!("{versi}.0"));
        if let Err(e) = res.compile() {
            println!("cargo:warning=ikon exe tidak tertanam: {e}");
        }
    }
}
