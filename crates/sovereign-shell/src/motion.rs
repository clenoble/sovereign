//! Whether the system asks for less motion (spec ch. 13, C-COMMS CM31): what moves is then drawn
//! still. Read once a process.
//!
//! On Linux, the desktop's setting (`org.gnome.desktop.interface enable-animations`, read by
//! `gsettings`); where it cannot be read, motion is not reduced. On Windows, « Show animations » is not
//! read yet: a known limit, until the shell reads it through the system's parameters.

use std::sync::OnceLock;

static LESS: OnceLock<bool> = OnceLock::new();

/// Whether the system asks for less motion, read the first time it is asked.
pub(crate) fn system_asks_less_motion() -> bool {
    *LESS.get_or_init(read)
}

#[cfg(target_os = "linux")]
fn read() -> bool {
    std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", "enable-animations"])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .is_some_and(|o| String::from_utf8_lossy(&o.stdout).trim() == "false")
}

#[cfg(not(target_os = "linux"))]
fn read() -> bool {
    false
}
