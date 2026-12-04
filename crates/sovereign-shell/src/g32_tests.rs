//! A lane in time order (spec ch. 03, C-DOC, G32; v0.0.14), the desktop's half: the front card of a deck is the
//! latest in the service's one order, and no sort of the shell's canvas compares an edit or a creation time.
//! Decided by the project owner (2026-11-25). Written before the code, by another author than the contract's and the
//! code's: whoever implements it makes these pass **without editing this file**; a test that looks wrong is reported
//! on the channel. The service's own guarantees are held in `sovereign-functions-test` (`tests/lane_in_time.rs`);
//! the phone's half in `frontend/src/lib/components/mobile/MobileCanvas.g32.svelte.test.ts`.
//!
//! **Readings chosen:** the deck is read as the canvas builds it (`load_workspace_full`, then `compute_deck_roles`),
//! at the zoom where two cards of one second share a place. « Within the same second, a few milliseconds apart » is
//! made by creating two documents a few milliseconds apart in one second: the later edit is the newer document.
//! Through v0.0.13 the desktop compared whole seconds and put the oldest created in front of such a deck, the wrong
//! card. The narrow scan reads `canvas.rs` and `app.rs`, the files that build and draw the canvas: no `sort…(..)`
//! call whose text names `modified_at` or `created_at`. Sorting by place (`x`), to group decks, is not concerned.

use std::sync::Arc;
use std::time::Duration;

use sovereign_ai::docs_host::{build_document_service, new_user_document, testing};
use sovereign_db::traits::GraphDB;

/// G32, on the desktop: of two documents edited within the same second a few milliseconds apart, the front card of
/// their deck is the later edit.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn g32_the_front_card_of_a_deck_is_the_later_edit_within_one_second() {
    let store = testing::encrypted_memory_store("g32-front").await;
    let docs = build_document_service(store.clone(), Some(testing::account_key()), "desktop".into());
    let lane = docs.thread_create("Work", "").await.unwrap();

    let mut pair = None;
    for attempt in 0..20 {
        let older = docs.create(new_user_document(format!("Older {attempt}"), &lane, "Text.")).await.unwrap().id;
        tokio::time::sleep(Duration::from_millis(3)).await;
        let newer = docs.create(new_user_document(format!("Newer {attempt}"), &lane, "Text.")).await.unwrap().id;
        let (o, n) = (docs.read(&older).await.unwrap(), docs.read(&newer).await.unwrap());
        if o.modified_at.timestamp() == n.modified_at.timestamp() && o.modified_at < n.modified_at {
            pair = Some((newer, older));
            break;
        }
        docs.trash(&older).await.unwrap();
        docs.trash(&newer).await.unwrap();
    }
    let (later_edit, earlier_edit) = pair.expect("two edits within one second, in twenty tries");

    let db: Arc<dyn GraphDB> = store.clone();
    let mut shaper = crate::text::TextShaper::new();
    let ws = crate::canvas::load_workspace_full(&db, Some(&docs), &mut shaper).await.expect("the workspace loads");
    let at = |id: &str| ws.cards.iter().position(|c| c.id == id).unwrap_or_else(|| panic!("{id} is on the canvas"));
    let (i_later, i_earlier) = (at(&later_edit), at(&earlier_edit));
    let roles = crate::canvas::compute_deck_roles(&ws.cards, 1.0);
    assert_eq!(roles[i_later].front_idx, roles[i_earlier].front_idx, "the two cards share a deck");
    assert_eq!(
        ws.cards[roles[i_later].front_idx].id, later_edit,
        "G32: the front card is the later edit in the service's order"
    );
}

/// The text of each `name(` .. matching `)` in `text`, with its line.
fn calls<'a>(text: &'a str, name: &str) -> Vec<(usize, &'a str)> {
    let mut out = Vec::new();
    let mut from = 0;
    while let Some(i) = text[from..].find(name) {
        let start = from + i;
        from = start + name.len();
        let open = start + name.len() - 1;
        let mut depth = 0i32;
        let mut end = open;
        for (k, ch) in text[open..].char_indices() {
            match ch {
                '(' => depth += 1,
                ')' => {
                    depth -= 1;
                    if depth == 0 {
                        end = open + k;
                        break;
                    }
                }
                _ => {}
            }
        }
        out.push((text[..start].matches('\n').count() + 1, &text[start..=end]));
    }
    out
}

/// The sorts in `text` that compare an edit or a creation time.
fn time_sorts(text: &str) -> Vec<String> {
    let mut found = Vec::new();
    for name in [".sort_by(", ".sort_by_key(", ".sort_unstable_by(", ".sort_unstable_by_key(", ".sort_by_cached_key("] {
        for (line, call) in calls(text, name) {
            if call.contains("modified_at") || call.contains("created_at") {
                found.push(format!("l. {line}: {}", call.split_whitespace().collect::<Vec<_>>().join(" ")));
            }
        }
    }
    found
}

/// G32, the narrow scan: no sort of the shell's canvas compares `modified_at` or `created_at`.
#[test]
fn g32_no_sort_of_the_canvas_compares_an_edit_or_creation_time() {
    let mut found = Vec::new();
    for file in ["canvas.rs", "app.rs"] {
        let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file);
        let text = std::fs::read_to_string(&p).unwrap();
        found.extend(time_sorts(&text).into_iter().map(|f| format!("{file} {f}")));
    }
    assert!(found.is_empty(), "G32: the canvas sorts by time itself:\n{}", found.join("\n"));
}

#[test]
fn the_scan_finds_what_it_looks_for() {
    let sample = "v.sort_by(|a, b| a.modified_at.cmp(&b.modified_at));\nv.sort_by_key(|d| d.created_at);\ncards.sort_by(|a, b| a.x.partial_cmp(&b.x).unwrap());\n";
    assert_eq!(time_sorts(sample).len(), 2);
}
