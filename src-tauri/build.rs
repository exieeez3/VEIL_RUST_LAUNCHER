fn main() {
    // VEIL RUST Launcher is distributed as a single self-contained .exe.
    // On GNU targets (e.g. x86_64-pc-windows-gnu) WebView2Loader.dll is linked
    // dynamically, so the exe only starts when WebView2Loader.dll sits next to
    // it — a lone .exe fails immediately with "WebView2Loader.dll is missing".
    // The MSVC target links the WebView2 loader statically, so require it for
    // Windows builds instead of silently producing a broken single-file exe.
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.contains("windows") && target.contains("gnu") {
        panic!(
            "VEIL RUST Launcher must be built for x86_64-pc-windows-msvc: the GNU \
             target links WebView2Loader.dll dynamically and the resulting lone \
             .exe won't start (\"WebView2Loader.dll is missing\"). Install the \
             MSVC toolchain (rustup default stable-x86_64-pc-windows-msvc) and rebuild."
        );
    }

    tauri_build::build()
}
