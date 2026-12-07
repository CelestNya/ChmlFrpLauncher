// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod frpc_worker;

fn main() -> std::process::ExitCode {
    if let Some(status) = frpc_worker::run_if_requested() {
        return status;
    }

    #[cfg(target_os = "linux")]
    apply_linux_workarounds();

    app_lib::run();
    std::process::ExitCode::SUCCESS
}

#[cfg(target_os = "linux")]
fn has_nvidia_driver() -> bool {
    use std::path::Path;

    if Path::new("/dev/nvidiactl").exists() || Path::new("/dev/nvidia0").exists() {
        return true;
    }

    [
        "/usr/lib/libnvidia-glcore.so",
        "/usr/lib/libnvidia-glcore.so.1",
        "/usr/lib64/libnvidia-glcore.so",
    ]
    .iter()
    .any(|path| Path::new(path).exists())
}

#[cfg(target_os = "linux")]
fn apply_linux_workarounds() {
    use std::env;

    let on_wayland = env::var_os("WAYLAND_DISPLAY").is_some()
        || env::var_os("XDG_SESSION_TYPE")
            .map(|value| value.to_string_lossy().eq_ignore_ascii_case("wayland"))
            .unwrap_or(false);

    if on_wayland && has_nvidia_driver() && env::var_os("__NV_DISABLE_EXPLICIT_SYNC").is_none() {
        env::set_var("__NV_DISABLE_EXPLICIT_SYNC", "1");
    }
}

#[cfg(all(test, target_os = "linux"))]
mod linux_tests {
    use super::*;

    #[test]
    fn nvidia_driver_detection_does_not_panic() {
        let _ = has_nvidia_driver();
    }

    #[test]
    fn workaround_preserves_an_explicit_setting() {
        std::env::set_var("__NV_DISABLE_EXPLICIT_SYNC", "0");
        apply_linux_workarounds();
        assert_eq!(std::env::var("__NV_DISABLE_EXPLICIT_SYNC").unwrap(), "0");
        std::env::remove_var("__NV_DISABLE_EXPLICIT_SYNC");
    }
}
