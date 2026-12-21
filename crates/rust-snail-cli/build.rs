fn main() {
    #[cfg(windows)]
    {
        let mut resource = winres::WindowsResource::new();
        resource.set_icon("../../assets/branding/rust-snail-icon.ico");
        resource.set("ProductName", "Rust Snail");
        resource.set("FileDescription", "Rust Snail application toolkit");
        resource.set("OriginalFilename", "rust-snail.exe");
        if let Err(error) = resource.compile() {
            println!("cargo::warning=Failed to embed Rust Snail icon: {error}");
        }
    }
}
