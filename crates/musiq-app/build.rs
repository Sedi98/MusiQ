//! Writes the icon and version information into the Windows `.exe`.

fn main() {
    let icon = "../../packaging/icons/musiq.ico";
    println!("cargo:rerun-if-changed={icon}");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    let mut resource = winresource::WindowsResource::new();
    resource.set_icon(icon);
    resource.set("ProductName", "MusiQ");
    resource.set("FileDescription", "MusiQ");
    if let Err(error) = resource.compile() {
        // Without a resource compiler the app is built without an icon.
        println!("cargo:warning=could not embed the icon: {error}");
    }
}
