fn main() {
    // `cargo build` / `cargo test` need the folder to exist; `tauri build` fills it (scripts/web.mjs).
    let web = std::path::Path::new("../web");
    std::fs::create_dir_all(web).expect("cannot create web/");
    println!("cargo:rerun-if-changed=../web");
    // Naming the command gives it a permission (allow-update-now), so only our page can call it.
    let manifest = tauri_build::AppManifest::new().commands(&["update_now"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("tauri-build failed");
}
