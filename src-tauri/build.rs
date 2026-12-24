fn main() {
    tauri_build::build();

    // `tauri-build` emits `rustc-link-arg-bins` for `resource.lib` (which embeds the
    // Common Controls v6 manifest required by `tauri-plugin-dialog`/`rfd` on Windows),
    // but does not attach it to test binaries. Link it for test targets too so
    // `cargo test` runs cleanly on Windows without STATUS_ENTRYPOINT_NOT_FOUND.
    #[cfg(target_os = "windows")]
    if let Ok(out_dir) = std::env::var("OUT_DIR") {
        let resource_lib = std::path::Path::new(&out_dir).join("resource.lib");
        if resource_lib.exists() {
            println!("cargo:rustc-link-arg-tests={}", resource_lib.display());
        }
    }
}
