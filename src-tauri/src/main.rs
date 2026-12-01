// Hide the console window on Windows release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    linux_webview_workarounds();
    blind_rank_lib::run()
}

/// WebKitGTK on Wayland with NVIDIA's driver crashes at startup with
/// "Error 71 (Protocol error) dispatching to Wayland display", caused by explicit sync.
/// Turning explicit sync off keeps WebKit's fast GPU (DMA-BUF) renderer. The older fix,
/// WEBKIT_DISABLE_DMABUF_RENDERER=1, also works but makes rendering very slow.
/// Anything the user sets themselves wins.
fn linux_webview_workarounds() {
    #[cfg(target_os = "linux")]
    {
        const NVIDIA_DRIVER: &str = "/proc/driver/nvidia";
        const NV_EXPLICIT_SYNC: &str = "__NV_DISABLE_EXPLICIT_SYNC";
        if std::path::Path::new(NVIDIA_DRIVER).exists() && std::env::var_os(NV_EXPLICIT_SYNC).is_none() {
            // SAFETY: runs first thing in main, before any other thread exists.
            unsafe { std::env::set_var(NV_EXPLICIT_SYNC, "1") };
        }
    }
}
