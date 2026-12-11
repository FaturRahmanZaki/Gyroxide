// rust-embed needs `web/dist` to exist at compile time. Create it empty when
// the front end has not been built yet, so `cargo build` still works; the
// server then answers dashboard pages with a "not built" notice.
fn main() {
    let dist = std::path::Path::new("web/dist");
    if !dist.exists() {
        let _ = std::fs::create_dir_all(dist);
    }
    println!("cargo:rerun-if-changed=web/dist");
}
