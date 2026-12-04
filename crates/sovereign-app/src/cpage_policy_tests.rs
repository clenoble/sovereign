//! C-PAGE PG5 (spec ch. 12, *Links in what the app shows*): the page's policy
//! names only what the host serves.
//! - On the phone, the content security policy names no address on the device
//!   (no `127.0.0.1` port): the phone runs no sidecar.
//! - On both, `form-action` restricts where a form may be sent to the app's own
//!   page (`'self'`).
//! - The desktop Tauri app keeps the two sidecar ports it uses (`9100`, `9101`).
//!
//! Written before the code, by another author than its implementer: whoever
//! implements lot P makes these pass without editing this file.
//!
//! Its limit: these tests read the policy as configured, the phone's as Tauri
//! builds it (`tauri.conf.json` with `tauri.android.conf.json` merged over it,
//! as a JSON merge patch). PG5 holds the policy **as applied**: what the page's
//! web view reports, measured on the phone's release candidate (the release
//! checklist). A file that the build does not read would pass here and fail
//! there.

use serde_json::Value;

const BASE: &str = include_str!("../tauri.conf.json");
const ANDROID: &str = include_str!("../tauri.android.conf.json");

/// RFC 7396, the merge Tauri applies to a platform's configuration file.
fn merge_patch(target: &mut Value, patch: &Value) {
    match patch {
        Value::Object(p) => {
            if !target.is_object() {
                *target = Value::Object(Default::default());
            }
            let t = target.as_object_mut().expect("an object");
            for (k, v) in p {
                if v.is_null() {
                    t.remove(k);
                } else {
                    merge_patch(t.entry(k.clone()).or_insert(Value::Null), v);
                }
            }
        }
        other => *target = other.clone(),
    }
}

fn csp_of(config: &Value) -> String {
    config
        .pointer("/app/security/csp")
        .and_then(Value::as_str)
        .expect("the configuration names a content security policy (app.security.csp)")
        .to_string()
}

fn desktop_csp() -> String {
    csp_of(&serde_json::from_str(BASE).expect("tauri.conf.json parses"))
}

fn phone_csp() -> String {
    let mut c: Value = serde_json::from_str(BASE).expect("tauri.conf.json parses");
    let p: Value = serde_json::from_str(ANDROID).expect("tauri.android.conf.json parses");
    merge_patch(&mut c, &p);
    csp_of(&c)
}

/// The sources a directive names, or `None` when the policy lacks it.
fn directive(csp: &str, name: &str) -> Option<Vec<String>> {
    csp.split(';').map(str::trim).find_map(|d| {
        let mut words = d.split_whitespace();
        (words.next()? == name).then(|| words.map(str::to_string).collect())
    })
}

#[test]
fn pg5_the_phone_names_no_address_on_the_device() {
    let csp = phone_csp();
    assert!(!csp.contains("127.0.0.1"), "the phone's policy names a device address: {csp}");
    assert!(!csp.contains("[::1]"), "the phone's policy names a device address: {csp}");
    for d in ["img-src", "connect-src", "default-src", "media-src", "frame-src"] {
        for s in directive(&csp, d).unwrap_or_default() {
            assert!(
                !(s.contains("localhost:") || s.starts_with("http://localhost") || s.starts_with("ws://localhost")),
                "{d} names a port on the device: {s}"
            );
        }
    }
}

#[test]
fn pg5_both_restrict_forms_to_the_apps_own_page() {
    for (host, csp) in [("the phone", phone_csp()), ("the desktop app", desktop_csp())] {
        let fa = directive(&csp, "form-action")
            .unwrap_or_else(|| panic!("{host}'s policy has no form-action: {csp}"));
        assert_eq!(fa, vec!["'self'".to_string()], "{host}'s form-action must be 'self' only");
    }
}

#[test]
fn pg5_the_desktop_app_keeps_its_two_sidecar_ports() {
    let csp = desktop_csp();
    for d in ["img-src", "connect-src"] {
        let sources = directive(&csp, d).unwrap_or_else(|| panic!("the desktop policy has no {d}: {csp}"));
        for port in ["http://127.0.0.1:9100", "http://127.0.0.1:9101"] {
            assert!(sources.iter().any(|s| s == port), "the desktop app's {d} lost {port}");
        }
    }
}
