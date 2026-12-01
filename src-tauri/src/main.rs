// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    linux_webview_workarounds();
    blind_rank_lib::run()
}

/// WebKitGTK's DMA-BUF renderer crashes on Wayland with NVIDIA drivers
/// ("Error 71 (Protocol error) dispatching to Wayland display"). Turning it off costs
/// little for an app like this. Users can still override it by setting the variable.
fn linux_webview_workarounds() {
    #[cfg(target_os = "linux")]
    {
        const VAR: &str = "WEBKIT_DISABLE_DMABUF_RENDERER";
        if std::env::var_os(VAR).is_none() {
            // SAFETY: runs first thing in main, before any other thread exists.
            unsafe { std::env::set_var(VAR, "1") };
        }
    }
}
