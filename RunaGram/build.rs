fn main() {
    #[cfg(windows)]
    {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("icon.ico");
        res.set("ProductName", "RunaGram");
        res.set("FileDescription", "RunaGram — Native Telegram Client");
        res.set("CompanyName", "rxzsu");
        res.set("LegalCopyright", "Copyright (c) rxzsu");
        res.compile().expect("failed to compile Windows resources");
    }
}
