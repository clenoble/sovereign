//! The engine's report after a fetch (CM8b): more mail waiting, folders left out, more than 100
//! messages too large. The seams are in `main.rs`.

use sovereign_comms::mail::FetchReport;

use crate::bound_support::*;
use crate::support::*;

fn report(persona: &Persona, account: &Account) -> FetchReport {
    persona.store.last_fetch(&account.id).expect("CM8b: after a fetch that ended, the engine reports what the inbox and the form say")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_more_mail_waiting_is_reported_after_the_fetch_that_leaves_some_and_not_after_the_one_that_brings_the_rest() {
    let servers = Servers::start().await;
    servers.one.deliver(USER_ONE, "INBOX", &small("cm8b report earlier", ago(2)), ago(2));
    let device = Device::new("cm8b-report-waiting", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    assert_eq!(persona.store.last_fetch(&account.id), None, "no report before any fetch");
    account.sync().await;
    assert!(!report(&persona, &account).more_waiting, "CM8b: a fetch that brought every new message reports nothing more waiting");

    let mails = (0..1_500).map(|i| (small(&format!("cm8b report waiting {i:05}"), ago(1)), ago(1), None)).collect();
    servers.one.deliver_many(USER_ONE, "INBOX", mails);
    account.sync().await;
    assert!(report(&persona, &account).more_waiting, "CM8b: while a folder has more waiting (1,500 new, 1,000 brought), the fetch reports it");
    account.sync().await;
    assert!(!report(&persona, &account).more_waiting, "CM8b: the fetch that brought the 500 left reports nothing more waiting");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_more_mail_waiting_is_reported_at_a_folder_s_first_fetch_too() {
    let servers = Servers::start().await;
    let mails = (0..1_001).map(|i| (small(&format!("cm8b report first {i:05}"), ago(1)), ago(1), None)).collect();
    servers.one.deliver_many(USER_ONE, "Archive", mails);
    let device = Device::new("cm8b-report-first", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    assert!(report(&persona, &account).more_waiting, "CM8b: 1,001 new in a folder's first fetch: one is left, and the fetch reports it");
    account.sync().await;
    assert!(!report(&persona, &account).more_waiting, "CM8b: the next fetch brings the one left and reports nothing more waiting");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_folders_left_out_past_200_are_reported() {
    let servers = Servers::start().await;
    // Her spam and trash stay: they do not count among the 200 (v2.0.270).
    for f in ["Sent", "Archive"] {
        servers.one.remove_mailbox(USER_ONE, f);
    }
    for i in 1..300 {
        servers.one.add_mailbox(USER_ONE, &format!("Folder {i:03}"), None, 3_000 + i as u32);
    }
    servers.one.list_last(USER_ONE, "INBOX");
    let device = Device::new("cm8b-report-300", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    assert!(report(&persona, &account).folders_left_out, "CM8b: 300 folders, 200 fetched: the fetch reports folders left out");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_a_folder_left_out_for_its_name_is_reported_and_none_when_none_is() {
    let servers = Servers::start().await;
    servers.one.add_mailbox(USER_ONE, &"M".repeat(NAME_BOUND), None, 4_002);
    servers.two.add_mailbox(USER_TWO, &"L".repeat(NAME_BOUND + 1), None, 4_001);
    let device = Device::new("cm8b-report-name", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut one = persona.account(&servers.one, USER_ONE);
    let mut two = persona.account(&servers.two, USER_TWO);
    one.sync().await;
    two.sync().await;
    assert!(!report(&persona, &one).folders_left_out, "CM8b: a name of 1,024 bytes leaves no folder out: nothing to report");
    assert!(report(&persona, &two).folders_left_out, "CM8b: a folder whose name is longer than 1,024 bytes is left out, and the fetch reports it");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_more_than_100_messages_too_large_is_known_and_100_is_not_past_it() {
    for (n, past) in [(100usize, false), (101, true), (150, true)] {
        let servers = Servers::start().await;
        let mails = (0..n).map(|i| (small(&format!("cm8b report large {i}"), ago(1)), ago(1), Some(too_large_size(i)))).collect();
        servers.one.deliver_many(USER_ONE, "INBOX", mails);
        let device = Device::new(&format!("cm8b-report-large-{n}"), &servers);
        let persona = device.persona(A, MAIL_KEY_A);
        let mut account = persona.account(&servers.one, USER_ONE);
        account.sync().await;
        assert_eq!(
            persona.store.too_large_past_kept(&account.id),
            past,
            "CM8b: {n} messages too large: « past 100 » is {past}"
        );
        let kept = persona.store.all_too_large().into_iter().filter(|(a, _, _)| *a == account.id).count();
        assert_eq!(kept, n.min(TOO_LARGE_LINES), "CM8b: the lines shown are the 100 kept");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_a_listing_read_to_its_10000th_name_reports_folders_left_out() {
    let servers = Servers::start().await;
    ten_thousand_and_one(&servers.one, USER_ONE);
    let device = Device::new("cm8b-report-10001", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    assert!(report(&persona, &account).folders_left_out, "CM8b: a listing read no further than its 10,000th name leaves the rest out, and the fetch reports it");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cm8b_spam_and_trash_alone_leave_no_folder_out() {
    let servers = Servers::start().await;
    let device = Device::new("cm8b-report-spam-trash", &servers);
    let persona = device.persona(A, MAIL_KEY_A);
    let mut account = persona.account(&servers.one, USER_ONE);
    account.sync().await;
    assert!(!report(&persona, &account).folders_left_out, "CM5, CM8b: spam and trash are not fetched, and that is no folder left out");
}
