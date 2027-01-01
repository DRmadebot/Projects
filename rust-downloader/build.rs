fn main() {
    // Run this again only when the icon changes.
    println!("cargo:rerun-if-changed=assets/bytedown.ico");

    // Only Windows programs can carry an icon this way.
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("assets/bytedown.ico")
            .compile()
            .expect("failed to add the icon");
    }
}
