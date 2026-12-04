//! The barrier around the main window (spec ch. 12, C-PAGE, PG1): the main
//! window never leaves the app's own page. A refused navigation leaves the page
//! as it was; a web link is handed to the system's browser only through the
//! question the page asks (PG2), never by navigating this window.

use url::Url;

/// The label Tauri gives the window declared without one in `tauri.conf.json`.
const MAIN: &str = "main";

/// Whether the main window may navigate to `url`: only the app's own page,
/// `http://tauri.localhost/…` (Android, Windows) or `tauri://localhost/…`
/// (Linux, macOS), with no port and no user name or password.
pub fn main_window_may_navigate(url: &Url) -> bool {
    let own = match url.scheme() {
        "http" => url.host_str() == Some("tauri.localhost"),
        "tauri" => url.host_str() == Some("localhost"),
        _ => false,
    };
    own && url.port().is_none() && url.username().is_empty() && url.password().is_none()
}

/// A debug build is served by the development server (`devUrl`).
#[cfg(debug_assertions)]
fn dev_server(url: &Url) -> bool {
    url.scheme() == "http" && url.host_str() == Some("localhost") && url.port() == Some(1420)
}

/// The plugin that puts the barrier on the main window's navigation.
pub fn plugin<R: tauri::Runtime>() -> tauri::plugin::TauriPlugin<R> {
    tauri::plugin::Builder::new("page-guard")
        .on_navigation(|webview, url| {
            if webview.label() != MAIN {
                return true;
            }
            #[cfg(debug_assertions)]
            if dev_server(url) {
                return true;
            }
            let may = main_window_may_navigate(url);
            if !may {
                tracing::warn!("the main window was kept on the app's page (a navigation was refused)");
            }
            may
        })
        .build()
}
