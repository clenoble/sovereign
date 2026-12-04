//! C-PAGE PG2 (spec ch. 12): « Open » in the question a tapped web link asks
//! hands the address to the system's browser. The page checked it already; the
//! host checks again, so nothing but a web address ever leaves.

use tauri::Manager;
use tauri_plugin_opener::OpenerExt;
use url::Url;

/// The address `s` names when it is a web address (`http` or `https`, with a
/// host), as the parser writes it; `None` otherwise.
pub(crate) fn web_address(s: &str) -> Option<Url> {
    let url = Url::parse(s.trim()).ok()?;
    let web = matches!(url.scheme(), "http" | "https") && url.host_str().is_some_and(|h| !h.is_empty());
    web.then_some(url)
}

#[tauri::command]
pub fn open_in_browser(webview: tauri::Webview, address: String) -> Result<(), String> {
    // Only the app's own page asks; the embedded browser's outside pages never reach it.
    crate::tauri_state::require_main_webview(&webview)?;
    let url = web_address(&address).ok_or_else(|| "Only a web address can be opened in the browser.".to_string())?;
    webview.app_handle().opener().open_url(url.as_str(), None::<&str>).map_err(|e| {
        tracing::warn!("the browser could not be opened: {e}");
        "The browser could not be opened.".to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::web_address;

    #[test]
    fn only_a_web_address_is_handed_to_the_browser() {
        for s in ["https://example.org/x", "http://example.org/", "HTTPS://Example.ORG/P"] {
            assert!(web_address(s).is_some(), "{s}");
        }
        for s in [
            "", "#part", "/a/path", "//example.org/x", "mailto:a@example.org", "tel:+41000000000",
            "file:///etc/passwd", "javascript:alert(1)", "intent://x#Intent;end", "ftp://example.org/f",
            "data:text/html,x", "https://[::1",
        ] {
            assert!(web_address(s).is_none(), "{s}");
        }
    }
}
