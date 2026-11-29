fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    if std::path::Path::new("assets/app.ico").is_file() {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/app.ico");
        res.set("ProductName", "Nue McBot");
        res.set("FileDescription", "Nue McBot - Minecraft AFK Bot");
        res.compile().expect("Failed to embed Windows icon resource");
    }
}
