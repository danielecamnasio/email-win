fn main() {
    println!("cargo:rerun-if-changed=../assets/app-icon/sammail.ico");
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        winresource::WindowsResource::new()
            .set_icon("../assets/app-icon/sammail.ico")
            .set("ProductName", "E-mail")
            .set("FileDescription", "SamMail One UI Preview")
            .compile().expect("Windows resource compilation failed");
    }
}
