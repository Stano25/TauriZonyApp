fn main() {
    #[cfg(windows)]
    {
        println!("cargo:rerun-if-changed=src/assets/icon.ico");
        winresource::WindowsResource::new()
            .set_icon("src/assets/icon.ico")
            .compile()
            .expect("Nepodarilo sa vložiť ikonu aplikácie");
    }
}
