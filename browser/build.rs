use std::io;

fn main() -> io::Result<()> {
    println!("cargo:rerun-if-changed=assets/kestrel.ico");
    println!("cargo:rerun-if-changed=assets/kestrel-64.rgba");
    println!("cargo:rerun-if-changed=assets/kestrel-32.b64");
    println!("cargo:rerun-if-changed=ui/styles/global.css");

    if std::env::var_os("CARGO_CFG_WINDOWS").is_some() {
        let version = env!("CARGO_PKG_VERSION");
        let mut res = winresource::WindowsResource::new();
        res.set_icon("assets/kestrel.ico")
            .set("ProductName", "Kestrel Browser")
            .set("FileDescription", "Kestrel Browser — Native Windows Chromium")
            .set("ProductVersion", version)
            .set("InternalName", "kestrel-browser.exe")
            .set("OriginalFilename", "kestrel-browser.exe");
        res.compile()?;
    }

    Ok(())
}
