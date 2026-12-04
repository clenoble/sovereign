//! C-PAGE PG1 (spec ch. 12, *Links in what the app shows*): the app's main
//! window stays on the app. The host enforces it, as a barrier around the main
//! window, not the page's markup; a refused navigation leaves the page as it was.
//!
//! Written before the code, by another author than its implementer: whoever
//! implements lot P makes these pass without editing this file; a test that
//! looks wrong is reported, not worked around.
//!
//! What the code author provides: `crate::page_guard::main_window_may_navigate(
//! url: &url::Url) -> bool`, the barrier's rule, which the host registers on
//! the main window's navigation (Tauri's `on_navigation`), on the phone and in
//! the desktop Tauri app. It answers `true` only for the app's own page:
//! `http://tauri.localhost/…` (Android, Windows) and `tauri://localhost/…`
//! (Linux, macOS). A debug build may also let its development server through;
//! that is not tested here.
//!
//! Its limit: these tests hold the rule, not that the host registers it. That
//! the main window is guarded is checked on the phone's release candidate (a
//! tapped link stays on `tauri.localhost`, as measured on the emulator for
//! v0.0.13), and the second run reads the host for the call.

use crate::page_guard::main_window_may_navigate;
use url::Url;

fn may(s: &str) -> bool {
    main_window_may_navigate(&Url::parse(s).unwrap_or_else(|e| panic!("{s} does not parse: {e}")))
}

#[test]
fn pg1_the_apps_own_page_is_let_through() {
    for s in [
        "http://tauri.localhost/",
        "http://tauri.localhost/index.html",
        "http://tauri.localhost/#part",
        "tauri://localhost/",
        "tauri://localhost/index.html",
    ] {
        assert!(may(s), "the app's own page must stay reachable: {s}");
    }
}

#[test]
fn pg1_a_web_address_is_refused_whatever_its_form() {
    for s in [
        "https://example.org/",
        "http://example.org/x",
        "https://example.org/login?next=%2F",
        "http://10.0.2.2:8766/rel-none",
        "http://127.0.0.1:9100/probe",
        "http://localhost:8080/",
    ] {
        assert!(!may(s), "the main window must not leave the app for {s}");
    }
}

#[test]
fn pg1_a_host_that_only_looks_like_the_app_is_refused() {
    for s in [
        "http://tauri.localhost.example.org/",
        "http://example.org/tauri.localhost/",
        "https://tauri.localhost@example.org/",
        "http://tauri.localhost:8766/",
        "tauri://localhost.example.org/",
        "http://localhost/",
    ] {
        assert!(!may(s), "not the app's own page: {s}");
    }
}

#[test]
fn pg1_other_schemes_are_refused() {
    for s in [
        "file:///C:/Users/x/secret.txt",
        "file:///data/data/com.sovereign.ge/files/",
        "data:text/html,<p>x</p>",
        "javascript:alert(1)",
        "mailto:someone@example.org",
        "tel:+41000000000",
        "intent://scan/#Intent;scheme=zxing;end",
        "ftp://example.org/file",
        "asset://localhost/x",
        "http://asset.localhost/x",
        "http://ipc.localhost/x",
    ] {
        assert!(!may(s), "the main window must not navigate to {s}");
    }
}
