# 13 — Communications

Email, Signal and WhatsApp in one place, organized around people rather than apps, stored
encrypted like every other piece of the user's data. The engine exists; no shipped build
connects to a mail server or a messaging network yet.

*Consolidates:* specification v1.3 Appendix A ("Unified Comms ✅ Implemented" — corrected
below) and the comms mentions in v1.3 §Relationship Model; the project's archived plans
(private: the email deferral, COMMS-001); code in `crates/sovereign-comms`,
`crates/sovereign-shell/src/comms.rs`, the comms commands and PII hooks in
`crates/sovereign-app`, and the message/contact storage in `crates/sovereign-db`.

**Status:** ◐ Partial — **dormant**. The channel engine, the contact-centric inbox and
encrypted storage are built; no shipped build constructs a channel. Email, with its hardening,
is for v0.0.14, the email release; Signal and WhatsApp come later (ch. 15, *Roadmap*).

*Replaces v1.x:* Appendix A listed Unified Comms as "✅ Implemented — Email, Signal, WhatsApp
channels with sync engine". The engine was implemented and unit-tested, but no running
application used it until email briefly went live in the native shell during the v0.0.9 cycle;
it was turned off again before the release, unhardened (see *Email*).

---

## Channel model

**Status:** ✅ Built — engine only (code: `crates/sovereign-comms/src/channel.rs`,
`sync_engine.rs`, `config.rs`).

Every channel implements one trait, `CommunicationChannel`:

| Method | Purpose |
|---|---|
| `connect` / `disconnect` / `status` | Session with the remote service |
| `fetch_messages(since)` | New messages since a timestamp |
| `send_message(OutgoingMessage)` | Send; returns the external message id |
| `sync` | One full cycle: fetch, persist, update conversations |
| `resolve_contact(address)` | Map an address to a contact, creating a stub contact if new |

- `CommsSync` polls the registered channels (default every **300 s**) and emits sync-complete
  and sync-error events. The new-messages and contact-discovered events are defined but never
  emitted, and every channel reports zero new contacts.
- Configuration lives in `comms.toml` in the Sovereign directory: host, port, username,
  display name, phone number — **never a password or token**.
- Each channel is a cargo feature of `sovereign-comms`: `email`, `signal`, `whatsapp`.

## Channels

### Email

**Status:** ◐ Partial — IMAP/SMTP engine built and tested; **disabled at runtime since v0.0.9**
(code: `crates/sovereign-comms/src/channels/email.rs`, `crates/sovereign-shell/src/comms.rs`).

*Release numbers in this section.* Céline's decisions of 2026-11-13 say « v0.0.13 ». At that time
v0.0.13 was the email release. The same day she split it into two releases, one after the other:
v0.0.13 for consolidation, and v0.0.14 for email, read-only. She answered « et oui pour les 2
releases successives » to this question: « La coupe en deux releases successives, v0.0.13 pour la
consolidation et v0.0.14 pour le courrier en lecture seule, tes décisions du 13/11 marquées
« v0.0.13 » suivant le courrier. » So the decisions below apply to **v0.0.14**. Her words are
quoted as she said them.

**Decided 2026-11-13 (Céline): each device fetches its own mail by IMAP, as the target.** Her words:
« je veux que chaque machine soit autonome ».
- **Sync between devices** is secondary, « uniquement lorsque l'IMAP ne répond pas ou est cassé »
  (her direction of 2026-10-30).
- **The email release starts there** (Céline, 2026-11-13: « La cible dès v0.0.13 »): each device fetches for
  itself, and no device is designated to fetch for the others. What travels between devices
  besides the mail itself (the user's additions, such as favourites and filing) is for the contract
  C-COMMS to name.

**Decided 2026-11-13 (Céline): email is read-only in its first release, v0.0.14** (« Lecture seule en v0.0.13 »).
Sending comes in a later release.
- **No write to the server at all** (« Aucune écriture au serveur »): nothing is sent, marking a
  message read stays on the device, and deleting a message hides it on the device. Nothing changes
  on the server.
  - This replaces, for v0.0.14, her decision of 2026-10-30 that marking read goes back to the
    server.
  - **Read state:** Sovereign reads the server's « read » flag and never sets it (Céline,
    2026-11-13: « ok »). What she has read in another mail client shows as read. What she reads in
    Sovereign stays local to the device, which is a known limit of v0.0.14.
  - *As built,* the dormant engine opens `INBOX` only, read-write, and fetches messages in a way
    that marks them read on the server. The email release changes both (C-COMMS).
- **Folders:** every folder is fetched, except spam and trash for now. Céline: « l'ensemble des
  dossiers, pas seulement la boîte de réception […] tous les courriers doivent être lisibles »,
  then « non pour spam et corbeille pour le moment, je veux voir à l'usage si c'est vivable. je
  pense que oui ».
- **The account's password, on each device** (« Au choix de l'utilisateur »): the user chooses
  whether the password is entered on each device or kept account-wide, encrypted, and synced.
  This is the same choice as for the keys of model providers (ch. 01, P17b).
- The design of v0.0.14 is still to be contracted. It will carry the decisions of 2026-11-13
  (ch. 01, P1–P3, P14 and P15):
  - a message is an immutable event, and a gesture promotes it into a document. What is immutable
    is the message as received (Céline, 2026-11-13: « L'original reçu »): its raw original, kept
    encrypted. The stored body is tokenised at ingest, as for documents (ch. 09);
  - how often one interacts counts deliberate acts only, over a sliding 30-day window whose start
    is shown;
  - the Sent folder is fetched from the first version, so that messages sent can count;
  - a contact has a nature (person, organisation, automatic);
  - no link in a mail is visited automatically;
  - mail leaves and arrives through the one network gate (ch. 02, *Network egress*).

- IMAP over TLS (default port 993) fetches by date; SMTP with STARTTLS (default port 587)
  sends; messages are parsed into the common `Message` model.
- **Credential:** the account password is held in the **PII vault** — a `PiiRecord` of kind
  `Password`, encrypted under the AccountKey (ch. 09) — never in `comms.toml`.
- **Dormant.** The native shell compiles the engine behind a runtime flag that is off; with it
  off, no channel is created, no connection is opened, no mail is fetched. The Tauri backend
  can save an email configuration but never creates a channel; its desktop app is frozen and
  not shipped, and the mobile build excludes comms.

**Deferral (decided 2026-07-06; confirmed at the v0.0.9 release gate, 2026-07-19).** Email
wiring was deferred to one coherent comms release (originally v0.0.10; on 2026-10-10 a later, unnumbered release; from 2026-10-30, v0.0.13; since 2026-11-13, v0.0.14, ch. 15) with the comms findings of the
v0.0.8 review. Email is not the migration channel either: the user's own documents would arrive
through the data plane as external content, and through a cloud detour (migration is
stub-first bulk import, ch. 03). Email nevertheless went live in the shell during the v0.0.9
cycle and was caught at the release gate — the comms findings had been deferred on the premise
that email was dormant. Decision: ship nothing on email, unwire it, keep the deferral.

**Required before email is re-enabled (the comms release), in the native shell** — the only desktop UI
(the Tauri desktop app is frozen; the mobile build excludes comms):

- every synced and sent message passes through the PII pipeline (message, contact and share
  hooks — ch. 09) before it is used anywhere;
- TLS certificate pinning for the configured servers;
- correct handling of raw addresses;
- OAuth2 (XOAUTH2) sign-in for providers that require it;
- a sync cursor persisted per account, so each sync fetches only what is new. **Status:** ○ —
  the shell builds a fresh channel for every sync, so the cursor is never kept and each sync
  starts over from the first messages of the mailbox;
- sent mail stored in its conversation, so the outbound hooks fire and the sharing ledger
  (ch. 09) records it. **Status:** ○ — the shell's compose sends without a conversation, and
  the sent message is not stored.

Deduplication by Message-ID is built: a synced message whose Message-ID is already stored is
skipped (code: `crates/sovereign-comms/src/channels/email.rs`).

### Email, read-only — contract (C-COMMS)

**Status:** ◐ Built in the desktop shell (2026-11-28); **reading switched on in v0.0.14** (CM23; decided by the
project owner, 2026-12-03, after the project owner's four checks on real mail, 2026-12-01 to 2026-12-03); **CM8b, for
v0.0.15, built 2026-12-10** in the engine, the structure survey and the desktop shell, its two sentences in the
tree, not heard; **CM27's line « nor laid out », for v0.0.15, built 2026-12-10** in the desktop shell. CM1 to CM28
are held by
their tests: the engine, its store and the gate in `crates/sovereign-comms`, the assistant's two mail tools in
`sovereign-ai`, and in the desktop shell the host that constructs the engine through the gate and gives the assistant
its mail source, the account form, the inbox and her gestures in it. Sending stays compiled off. The lines that say
what a screen reader says are « in the tree, not heard » until someone hears them on a candidate; this status turns to
« built » then. Mail on the phone is out of this contract. Decided by the project owner:
the decisions of 2026-10-30 and 2026-11-13 quoted above and in ch. 01 (P1, P2, P3, P14, P15, P17b, D3, D16), and the
scope of 2026-11-26 (« premier lot + email »). It turns the requirements above, « required before email is
re-enabled », into numbered guarantees, each one a test. Its gate is LG (ch. 02, *Network egress*): mail leaves and
arrives only through it. **Out of this contract:** sending, OAuth2 (each provider takes an app password), Signal and
WhatsApp, mail on the phone, the embedded browser.

**Its threat model.** A mail is external content, written by anyone, and it lives in the data plane (ch. 08, *Data
plane and control plane*). Its sender chooses its headers, its Message-ID, its subject, its addresses and its links.
Nothing a sender chooses decides a message's identity, a visit, or what reaches the model unmasked. What a sender
claims (the address it is from, the messages it answers) is shown as a claim: a contact is « who the mail claims to be
from », threading is for display, and nothing is inherited through either. A sender the provider did not verify is
never mixed with a contact (CM24). The server is trusted to hold the mail, not to be written to.

**Read-only, by structure**
- **CM1 — Nothing is written to a mail server: the engine sends a closed list of commands.** It sends only
  `CAPABILITY`, `LOGIN`, `LIST` (with its special-use extension), `EXAMINE`, `UID SEARCH`, `UID FETCH`, `NOOP` and
  `LOGOUT`, and `UID FETCH` asks only for `BODY.PEEK[…]`, `BODYSTRUCTURE`, `FLAGS`, `RFC822.SIZE`, `INTERNALDATE` and
  the server's own message id where it offers one. Every mailbox is opened with `EXAMINE`, which the server itself
  holds read-only, and `BODY.PEEK` never sets `\Seen`. Through v0.0.13 the dormant engine used `SELECT` and
  `RFC822`, and a fetch marked a month of mail as read. Nothing is sent by SMTP: LG refuses any egress whose purpose
  is sending (LG3).
  - **Its test:** a recording IMAP server, given every path of the engine (a first sync, a later sync, a new folder, a
    changed `UIDVALIDITY`, a promotion), records no command outside the list and no flag change.
- **CM2 — Read state and place are the server's, read only.** Sovereign shows as read what the server marks `\Seen`,
  read elsewhere, and never sets it. What the person reads in Sovereign is read on that device only (a known limit of
  v0.0.14, for the notes).
  - **Sovereign follows where a message is** (the project owner, 2026-11-26). At each sync, for the messages already
    known, the flags and the folders they are in are read again (`UID SEARCH` and `UID FETCH FLAGS` per folder, within
    CM1's list): a cursor on new UIDs alone would never see a change. A message moved between fetched folders keeps
    its identity (CM7) and changes its folders. A message no longer in any fetched folder (deleted, or now only in
    spam or trash) is hidden on the device as CM3 hides it: undoable, its original kept.
  - **Her undo outlasts the server's place:** a message she brings back stays shown, even while the server still
    holds it only in spam or trash, until it moves again on the server. A message that comes back into a fetched
    folder by itself is shown again by itself.
- **CM3 — Deleting a message in Sovereign hides it on that device.** Nothing is deleted on the server or on another
  device; the hide is local, and it can be undone from the device. A message she hid stays hidden when the server
  moves it back into a fetched folder, until she brings it back; CM2's « shown again by itself » is for what the
  server hid.

**What is fetched, and how**
- **CM4 — Each device fetches its own mail, by IMAP, through LG.** Messages do not travel by device sync: IMAP is
  their source. No device fetches for another. Sync between devices as a fallback, when IMAP does not answer, is
  later (the project owner's direction of 2026-10-30).
- **CM5 — Every folder, but spam and trash.** Each account's folders are listed. Every folder is fetched except those
  the server marks `\Junk` and `\Trash`, and the provider's equivalents by name where the server marks nothing (the
  project owner, 2026-11-13: « non pour spam et corbeille pour le moment »). In v0.0.14 those names are English
  ones only: a server that marks neither folder and names them in another language has them fetched. A known limit,
  for the notes, accepted by the project owner (2026-11-26): Sovereign is in English only for now.
- **CM6 — A cursor per account and per folder, on UIDs.** Each folder's `UIDVALIDITY` and its cursor, a UID, are kept,
  per account and persona. A later sync fetches the messages above the cursor only, whatever their date; re-reading
  the flags and folders of messages already known (CM2) fetches no message. **The first sync of a folder goes back one
  month** (`SINCE`), never the whole mailbox. After it, the folder's cursor is the highest UID the folder held then
  (`UIDNEXT` less one, as the server announces it on opening the folder; where it announces none, the last UID
  fetched), so a later sync fetches only what arrived after it. Where the server announces `UIDNEXT`, no message
  older than the month is ever fetched; where it announces none, an old message holding the folder's highest UID is
  fetched by the next sync (a known limit). A changed `UIDVALIDITY` discards that folder's cursor and fetches its
  month again, without duplicating what is stored (CM7). Through v0.0.13 the dormant engine fetched the fifty oldest
  messages, then the whole mailbox.
- **CM7 — A message's identity is computed from what it is, never chosen by its sender.** A message is identified by
  a keyed hash of its raw bytes as fetched, within its account, under a key of the persona that her devices share. An
  account is its IMAP server's name, in the one form the gate reads it (ch. 02, LG4), and its login in lower case,
  nothing else folded (dots and a `+` suffix stay as written): not its display name, its port, or anything about
  sending. Unlike a contact's address (CM14), a login's case is folded: a login typed in another case on another
  device must name the same account, or the two devices would compute two identities for each message. Only the
  account's name is folded: the login is sent to the server as she typed it. A plain hash would be the same in every persona and for anyone who holds the mail, and would link two personas'
  stores. The Message-ID, which the sender chooses, decides nothing: not identity, not deduplication, not filing.
  One message found in several folders (on Gmail, a message under several labels, the ordinary case) is stored once,
  with the folders it is in. Where the server offers its own message id, it may tell that a message is already
  fetched, since the server is trusted to hold the mail. **Two devices compute the same identity** for the same
  message, so what the person adds to it (CM15) is found on every device. That the two providers return the same
  bytes for one message in two folders is held by a test on samples of both.
  - **One message received on both accounts is two messages,** each shown with its account named (the project owner,
    2026-11-26).
- **CM8 — Fetched whole, kept whole; shown as text only, by a MIME walk.** Each message is fetched whole, once, by
  `BODY.PEEK[]`, and its original is kept whole and encrypted, attachments included (CM10). « Text only » is about
  what is parsed and shown: the body shown is the first `text/plain` part of the message's tree that is not an
  attachment (no `Content-Disposition: attachment`, no file name), failing one, its first such `text/html` part
  turned into plain text. No HTML is kept apart, and no remote content (an image, a font, a
  style) is ever loaded. Charsets and transfer encodings are decoded; a part that cannot be decoded is said as such,
  never shown as empty (ch. 03, *What cannot be read is never shown as empty*). Attachments are listed by name, type
  and decoded size, and a promotion reads one from the kept original (CM12): no second trip to the server, which may no longer
  hold it. Decision made by Claude Fable 5.2 (2026-11-26), based on principles set by the project owner (2026-11-14):
  the original as received is whole.
  - **A sender cannot exhaust the device.** A message's size, its parts' depth and number, and its decoded size are
    bounded. A bound reached is said in the message's place, never a crash or a hang.
    - **Every reading of a message goes through the one bounded walk:** the body, its text, its links, its
      attachments, at fetch, at the sweep and at opening. No parser is handed a message or a part the walk has not
      bounded, and a header is read the same way by the walk and by any parser after it. **The walk alone decides
      where a part's header ends and what it says,** whatever its line ends (CR LF, a lone LF, a lone CR, or a mix of
      them), and a parser after it is handed only what the walk read, rebuilt from that reading, never the raw part to
      read again; so the two cannot end a header in different places. A header's reading costs time in proportion to
      its length, as the body's does.
    - **Only what is needed is read from a header; the rest is ignored** (the project owner, 2026-11-29: « seulement
      chercher dans l'en-tête ce dont il a besoins, et juste ignoré le reste »):
      - **in a part's header, three fields and no other:** its type (with its boundary, its charset, and the file's
        name some mail programs write there), its transfer encoding, its disposition (with the file's name);
      - **at a message's top, the fields the code uses and no other:** `From`, `To`, `Cc`, `Bcc`, `Subject`, `Date`,
        `Message-ID`, `In-Reply-To`, `References` and `Authentication-Results`;
      - **a field not listed is never decoded nor handed to any reader:** it is skipped to its end, whatever its size;
      - **in a value, only the needed parameters are read,** the first occurrence of each, in one pass, by Sovereign's
        own reader; the rest of the value is not looked at. A file's name written in pieces is read when its pieces
        are ten or fewer, in that one pass; otherwise the attachment is listed with no name;
      - **the mail parser leaves the reading path:** a leaf's body is decoded by Sovereign (its transfer encoding,
        then its charset), with the libraries the project already uses for base64 and charsets and its own reader for
        quoted-printable; a charset no library knows leaves the part said as one that cannot be read, never guessed.
        **A text part that names no charset** is read as UTF-8 when its bytes are valid UTF-8, and as windows-1252
        otherwise: one pass to know, then one decoding, as most mail programs do; a charset that is named is never
        overruled by it. Decision made by Claude Fable 5.2 (2026-11-30), based on principles set by the project owner
        (2026-11-14). The
        one call kept is the date's, handed the `Date` value only, within its bound.
    - **Every field read has a bound on its length, and every list read from a field a bound on its items:** 2,048
      bytes for each of a part's three fields; 4,096 bytes for a listed top field, the date's 256; 100 addresses
      read from each of `To`, `Cc` and `Bcc`; 100 message ids read from `References`. **A value the bound cuts is
      never interpreted;** only whole items and shown text survive a cut.
      - **Two steps, in this order, for every listed field** (the project owner, 2026-11-30: « identifier la première
        balise, puis appliquer la limite de bytes »): **first, which occurrence is read is decided, whatever its
        length** (the first; for the provider's lines, the topmost bearing its identifier and, for a provider that writes
        several, those that follow it at once (CM24), each known from the line's first item, read within 256 bytes, since a host's name is at most 253
        long, a longer first item making the line not the provider's; for `From`, every occurrence counted); **then that occurrence's
        bound is applied.** An occurrence past its bound keeps its place: no other occurrence of the field, lower or
        beside it, ever takes it. Decision made by Claude Fable 5.2 (2026-11-30), based on principles set by the
        project owner (2026-11-14).
      - one of a part's three fields past its bound makes the message one that cannot be read safely (below);
      - past its bound, one of the provider's lines leaves the message **not verified**; a `From` leaves it **with no
        sender** (and more than one `From`, of any length, gives none: CM14); a recipient field gives no address; and
        `Message-ID` or `In-Reply-To` gives no id. Nothing is said;
      - a list of whole items (`References`, and the addresses of a recipient field within its bound) keeps the whole
        items within the bounds; an item the bound cuts is dropped;
      - `Subject`, a text only shown, is cut at its bound, on a character; `Date` past its bound gives no date.
      - **An encoded word** (RFC 2047, in a name or a subject) is decoded when it is at most 1,024 bytes long; a
        longer one stays as written. The standard's limit is 75, and some senders write longer ones: until
        2026-12-02 the reader stopped at 75 and such a name was shown encoded (the project owner's second check on
        real mail). The bound only limits how far the end of a word is looked for, so the reading stays linear.
        Decision made by Claude Fable 5.2 (2026-12-02), based on principles set by the project owner (2026-11-14).
      So a sender cannot place a cut to make a value say what it does not. The values may be changed by the structure
      survey of real mailboxes; the rule does not change. Decision made by Claude Fable 5.2 (2026-11-29), based on
      principles set by the project owner (2026-11-14).
    - **Nothing a sender writes can panic or abort,** in the walk, in the HTML's turning into text (a cut never
      falls inside a character) or in the reading of links. A message that cannot be read within the bounds is kept,
      its original whole, and shown in its place as that (CM8's line); the fetch goes on with the next message and
      the next folder.
    - **A fetch that fails is said,** never silent: on its account's line in the form (CM26) and once as a status in
      the inbox (CM27), whatever made it fail.
    - **Its tests** hold each reading against messages built to exceed the bounds or to break the text's turning, at
      fetch and at opening.
  - **A message past the size bound is not fetched whole, so it has no identity (CM7) and is not stored.** In its
    place the inbox shows one line: a message too large, with its size, its date and its folder, in an entry of its
    own (CM27), since with no identity it has no sender to be listed under. Nothing guesses an identity for it.
  - **One damaged original does not close the store.** A message whose kept original is missing or cannot be read
    stays in the list, said unreadable; every other message opens as before, and nothing is deleted for it. Decision
    made by Claude Fable 5.2 (2026-11-26), based on principles set by the project owner (2026-11-14).
  - **A message that cannot be read safely** (the walk reached a bound before it could finish) is shown as a damaged
    original is, one more cause. A part the walk reads to its end but cannot decode does not make the message one: the
    message is read, and that part is said as such (above).
    - it keeps its place in the list, its line ending with « could not be read safely », after « unread » when both
      apply, and when opened it shows one
      sentence where its text would be: « This message could not be read safely. Its original is kept. », whatever
      the cause, none named;
    - what the walk read before it stopped (the sender, the date, the subject) is shown under the rules and marks of
      any message (CM14, CM19b), and its sender's verdict is never better than those rules give: with no provider's
      line read, it is not verified (CM24);
    - nothing it wrote reaches the assistant: the mail tools give it only Sovereign's line in its place, as for a
      message whose walk yields no text (CM11); and no document is made from it nor from its attachments: « Make a
      document » offers them as unavailable and says why, as for an attachment with no text (CM28);
    - her gestures on it work: hide, bring back, file one message;
    - in the accessibility tree as on screen; « in the tree, not heard » until someone hears it.
    Decision made by Claude Fable 5.2 (2026-11-29), based on principles set by the project owner (2026-11-14).
  - **Its tests:** synthetic mails that imitate both providers' structures (the project owner, 2026-11-13: « Des mails
    synthétiques d'abord »), mails past each bound, then the structure survey of her two mailboxes, and her check on
    real mail before the release candidate (below); an encoded word of 76 bytes decoded, one of 1,025 bytes left as
    written.
- **CM8b — A server cannot exhaust the device either** (v0.0.15; specified 2026-12-09; ◐ built 2026-12-10, its
  sentences in the tree, not heard). The server is
  trusted to hold the mail, not with the device's memory, its disk or its stability: what it sends is read within
  bounds, as a sender's message is (CM8), whoever answers at the account's address. Decided for v0.0.15 by the project
  owner (2026-12-03).
  - **A bound reached ends the fetch, said as a fetch that fails** (CM8), on the account's line and once in the inbox,
    in CM26's words for any other failure, « This account could not be fetched. », never as a crash or a hang. What
    earlier fetches kept stays, the folders already done this fetch keep what they brought, and nothing is deleted
    for it.
  - **An answer the fetch decides on counts only when its tagged OK was read** (decided by the project owner,
    2026-12-11; the rule: decision made by Claude Fable 5.2 (2026-12-11), based on principles set by the project
    owner (2026-11-14)). A search of a folder's new messages, at its first sync (the month) or later, and the
    answer that gives their sizes are read up to the command's own tagged status. An answer cut by the end of the
    connection, or a `NO` or a `BAD`, is a failed fetch of that folder, said as a bound reached is (above): **the
    folder's cursor and its first sync's month stay as they were,** so the next fetch asks again and nothing is
    skipped. **So are the folder listing and the flags of the messages already known** (decision made by Claude
    Fable 5.2 (2026-12-19), based on principles set by the project owner (2026-11-14)): a listing or a flags' answer
    cut, or answered `NO` or `BAD`, is a failed fetch, and no folder is taken as gone and no message as removed for
    it.
  - **Every answer is read within bounds before any library reads it:** a line, outside a message's bytes, of at
    most 4 MiB; a message's bytes of at most the size bound (CM8); lists nested at most 100 deep, the answer's own
    outermost list counting as the first. Past one, no command follows but the session's end, and the fetch is said
    as failed. The same holds for every reader of a server's answers: the fetch, and the structure survey that
    measures her mailboxes. **A status answer whose line ends with a size in braces is refused** as a bound passed,
    tagged or not, whatever its tag: the grammar lets one carry a message's bytes inside its bracketed code
    (`BADCHARSET`'s list), and the reader does not choose between two readings of where such an answer ends
    (decision made by Claude Fable 5.2 (2026-12-19), based on principles set by the project owner (2026-11-14)).
  - **One fetch holds a bounded share of a folder at once:** the messages' bytes are asked and kept in groups of at
    most 64 MiB, each group kept before the next is asked, so what is held in memory does not follow the folder's
    size. A group is counted by the bytes as they arrive, whatever size the server announced for them: a message
    whose bytes would take its group past 64 MiB is not kept by this fetch, nor any after it in the folder; the
    cursor stands before it, and the next fetch asks for it again. Nothing is lost between two groups: a fetch that
    ends after a group has kept it, and the folder's cursor (CM6) stands after the last message kept.
  - **One fetch brings at most 1,000 new messages per folder,** the oldest first by their UIDs; messages too large
    count among them, since each is met. The cursor stands after the last one, and the next fetch goes on from there,
    so none is skipped and none is fetched twice. While a folder has more waiting, the inbox says it once, after the
    fetch: « More mail is waiting on the server. It comes with the next fetch. »
    - **A first sync that stops at its 1,000th is not over:** the next fetch goes on with the same month (counted from
      the day that first sync began), above the cursor, and only when nothing of that month is left does the cursor
      move to the highest UID the folder holds, as CM6 says of a first sync's end. So CM6's rule holds: where the
      server announces `UIDNEXT`, no message older than the month is fetched.
  - **The folders:** at most 200 per account are fetched: the inbox always, asked for by its name whether the listing
    names it or not, then the others in the order the server lists them; spam and trash, which are not fetched
    (CM5), do not count among them. A folder whose name is longer than 1,024 bytes is not fetched, and a listing is read no further than its
    10,000th name. When any of these leaves a folder out, the account's line in the form says it: « Some folders
    were not fetched: too many, or a name too long. » A bound never takes away the one folder every account has.
  - Decisions made by Claude Fable 5.2 (2026-12-09), based on principles set by the project owner (2026-11-14), for
    the count of new messages per fetch and its sentence, the folders left out and the inbox kept, the inbox asked
    for by its name, and the first 100 lines too large.
  - **Messages too large** (CM8, CM27): at most 100 lines are kept per account, the first met; each folder's name is
    kept once, not once per line. Past 100, the entry says « Messages too large, more than 100 », and the lines
    shown are the 100 kept.
  - **What a fetch costs grows with what it brings, never with its square:** telling which known messages a folder
    still holds, and which lines too large are still there, takes time in proportion to their number, and the store
    is never held for longer than one group's keeping. **Held by reading,** at the second run: no step of a fetch
    compares each item of a list the server sizes with each item of another, and the store's lock is taken per
    group. A test that times a fetch at two sizes could not tell the square from the rest in a test build at a size
    a test can afford, so none is asked.
  - **Its tests,** against a scripted server: an answer nested past its depth (101 with its outermost list, and far
    past it), a line past its bound and a message's bytes past the size bound each end the fetch, said as failed,
    with nothing aborted and what was kept before still there; an answer nested exactly 100 deep read as before; the
    same nestings given to the survey; 1,500 new messages in a folder, of which a fetch keeps 1,000 and says more is
    waiting, the next keeps the 500 left, none twice and none skipped; a first sync stopped at its 1,000th whose
    next fetch brings the month's rest and no older message above the cursor; three messages of 30 MiB, kept in
    groups of at most 64 MiB; five messages announced at 1 KiB and sent at 30 MiB each, of which no group keeps more
    than 64 MiB, the cursor standing before the first not kept, and the next fetches bringing the rest, none skipped
    and none twice; a fetch that fails after its first group keeps that group, and its cursor stands after it; 300
    folders with the inbox listed last, of which the inbox and 199 others are fetched and the form says the rest; a
    folder named with 1,025 bytes not fetched; a listing of 10,001 names read to its 10,000th, the form saying the
    rest, and the inbox fetched when it is the 10,001st or not listed at all; 150 messages too large, of which 100
    are listed and the entry says « more than 100 »; at a first sync and at a later one, the search closed before
    its answer, answered `NO` or `BAD`, or cut before its tagged status, and the sizes' answer closed or cut: the
    fetch fails, nothing of the folder is kept, its cursor is as before, and the next fetch brings what was waiting;
    the folder listing answered `NO` or `BAD` after part of its names or none, or cut, and the flags of the known
    messages answered `NO` or `BAD` after part of their answers, or cut: the fetch fails and every message stays in
    its folder; a status answer ending with a size in braces, untagged or under a long foreign tag, in small letters,
    with a long code, or with a `BADCHARSET` literal, each followed by an answer nested far past the bound or a line
    past its bound: the fetch and the survey end, said as failed, with nothing aborted.
    What the inbox and the form say is in the tree, not heard.
- **CM9 — A fetch saves its keys once.** The keys a fetch mints for its new messages, contacts and conversations are
  saved together, once, before any row is stored. Through v0.0.13 each new message rewrote the whole key file with a
  flush, so a first sync of a thousand messages wrote about 170 MB. The rule that no row is stored under a key not yet
  saved holds (ch. 07).

**The message as received, and the personal data in it**
- **CM10 — The original is immutable** (P1: « L'original reçu »). A message's raw original is kept encrypted under its
  persona and never changed. The body Sovereign stores is its tokenised form, and **the inbox shows each token by
  its label**, never the raw token (through v0.0.13 the shell drew the stored body as it was). That body is written
  once at ingest (ch. 09, the ingest invariant), or after the person's confirmation for what the sweep finds.
  - **Ingest on every device converges:** a personal-data record found in a message is keyed by the message's identity
    (CM7) and the value's first span, one record per value in a message, as for a document, so two devices that
    ingest the same message make the same record and the same token, and both occurrences of a value take that token.
  - **A message that could not be scanned** (its persona's key absent, or the hook failed) is stored as « not
    scanned » and retried at each fetch; until then it reaches the model masked at read (CM11).
  - **Showing a stored body follows the number of its tokens:** each token is found by its record once, whatever the
    number of records, so a body of many tokens is shown, and masked toward the assistant, in the time its length
    takes (decision made by Claude Fable 5.2 (2026-12-19), based on principles set by the project owner
    (2026-11-14)). Its test: a body of 2,000,000 characters of tokens, with 3,000 records, shown and masked within
    twenty times what the same length with no token takes.
  - **A message whose walk yields no text** (undecodable, no text part, a bound reached) is ingested with nothing and
    stored as scanned. What reaches the model in its place is the line shown in its place (CM8), which Sovereign
    wrote.
  - **Its records take ch. 09's review threshold,** as a document's do: under it, unreviewed, the value left readable
    and masked at read; at or above it, tokenised.
  - **Detection is by patterns only** (ch. 09: no named-entity model at ingest). The notes say so.
- **CM11 — Mail reaches the model only when the person asks about mail, masked and fenced.**
  - **Mail arriving causes no model call and no action.** Nothing reads mail to a model by itself; the personal-data
    sweep reads mail by patterns, with no model.
  - **The paths:** the assistant's tools that read mail, a closed list in v0.0.14 (`search_messages`,
    `list_contacts`), called when the person's request is about mail; a promoted message or attachment, which becomes
    an external document (ch. 04). No mail is given as context to a turn that is not about mail (a count,
    such as the number of unread conversations, is not mail: it carries nothing a sender chose). The rule is about
    what reads mail: the assistant's own answers are the conversation's history, read again by later turns, as its
    answers about an external document already are.
  - **Each path** returns the tokenised body, masks what is not yet scanned, and fences the text as external content,
    so the injection defences apply (ch. 08, *Injection detection and surfacing*). A message's provenance says when
    its sender was not verified (CM24): « sender not verified by {provider} », the provider named as the inbox names
    it (CM27: « Gmail », « Fastmail », else the account's configured identifier), or « sender not verified » alone
    where it is not known. A contact's address reaches the model masked
    too, by its label, as a body's personal data does.
  - **Each path reads what the inbox shows on that device:** a message hidden there, by her (CM3) or by its place on
    the server (CM2), is not found, until it is shown again; `list_contacts` lists the contacts the inbox lists. Decision
    made by Claude Fable 5.2 (2026-11-27), based on principles set by the project owner (2026-11-14).
  - **The assistant does nothing to mail by itself:** an act on mail asked of it (promote, file, favourite, hide) goes
    through the action gate (ch. 08).
  - **Its test** lists the paths by a source scan and holds each.
- **CM12 — A gesture promotes a message or an attachment into a document** (P1). The document is external content,
  with the message's provenance, in the thread the person chooses; nothing is promoted by itself. A skill reads
  messages and writes only documents. **An assistant's trace is not a way in:** the trace of a turn that stopped
  keeps nothing of a mail it read (ch. 08, *the trace*). Decided by the project owner (2026-11-27).
- **CM13 — No link in a mail is visited automatically** (P15). Not by the inbox, not by the assistant, not by a
  preview. A link is opened only by the person's own gesture, in the browser, as any other address (ch. 10). **It
  shows the address it opens:** in a text made from HTML a label and its target can differ, so the real address is
  shown before it is opened.

**Contacts, conversations, the inbox**
- **CM14 — A contact is found by its address, handled as an address.** A contact stub's identity is derived from its
  normalised address (`addr-spec`), never from a display name. **Normalised** means the domain in lower case and the
  local part exactly as written: nothing a provider may fold (dots, a `+` suffix, case) is folded, since a rule too
  wide would merge two correspondents into one contact. An address field is parsed by the mail address rules
  (display names, encoded words, groups, quoted local parts), so that a header cannot smuggle a second address or
  pass a display name for an address. A contact is who the mail claims to be from, and its address
  is always shown beside its name. **Who sent a message is decided once,** and the name shown and the address come
  from that one decision: where it gives no sender (more than one `From`, of any length; a `From` past its bound, CM8),
  no name is shown either, and nothing of either `From` is given to the assistant as its sender. Decision made by
  Claude Fable 5.2 (2026-11-30), based on principles set by the project owner (2026-11-14). **A domain with an empty
  label (two dots in a row) is no address,** as one that begins or ends with a dot: a `From` that holds one gives no
  sender. The domain only: the local part is read as written. Decision made by Claude Fable 5.2 (2026-12-03), based
  on principles set by the project owner (2026-11-14). A contact has a nature, chosen by the person: a person, an organisation, or
  automatic (P3).
- **CM15 — What the person adds travels; what the server holds does not.** Favourites, a contact's nature, the filing
  choices and the promotions are the person's additions. They travel by device sync, keyed by a message's identity
  (CM7) or a contact's (CM14), never by a local record id. **They are rows of a table of their own** (`mail_addition`,
  ch. 03), which device sync carries like any other: one row per addition, its undoing a tombstone that travels, the
  previous value kept when a peer overwrites it (ch. 05, *Previous values*). Not entities, which the vault, the
  personal-data hooks and the assistant's prompt read. Decision made by Claude Fable 5.2 (2026-11-28), based on
  principles set by the project owner (2026-11-14). Messages, conversations and contact stubs derived from
  a fetch are not synced: each device derives them from its own fetch. **Its test is a behaviour:** two devices fetch
  the same new mail and end with one contact and one conversation each. Through v0.0.13 contacts and conversations
  were created at fetch with local ids and synced, so two fetching devices would have made one correspondent into
  two contacts.
- **CM16 — Conversations are threaded by `In-Reply-To` and `References`,** never by subject. They are a sender's
  claims, so the threading is for display: nothing (a filing, a promotion) is inherited through it; a favourite is a
  contact's, never a message's (D3). The Sent folder is
  fetched (CM5), so that a reply the person sent elsewhere is in its conversation. A message whose sender was not
  verified (CM24) is threaded only with others in « Not recognized », never into a contact's conversation. **A
  conversation is one within a persona, whatever accounts its messages were fetched from;** each message is shown with
  its account (CM7), and both copies of a message received on two accounts are in it. Two personas share no
  conversation. Decision made by Claude Fable 5.2 (2026-11-27), based on principles set by the project owner
  (2026-11-14).
- **CM17 — Filing into a thread is the person's choice** (the project owner, 2026-11-13: « le classement du courrier
  dans les fils n'est pas systématique. Au choix de l'utilisateur, il peut se faire pour un contact / provenance, ou
  pour un seul message »). Never automatic, never by a thread's name. A filing rule for a contact applies to that
  contact's later messages too, and the person can undo it.
  - **When both reach a message, her filing of that message wins** over her rule for its contact: it is the more
    precise of her two choices. A rule files the mail its contact sent, never her own (her Sent and Drafts, CM24),
    and never a message of « Not recognized ».
  - **A provenance is a registered contact or an institution** (a company, an administration). **In v0.0.14 filing is
    by contact,** or for one message (the project owner, 2026-11-26: « Pour cette release, on peut se contenter de
    classer par contact. »). Filing by institution is later.
- **CM18 — The inbox is ordered by how often the person acts, with favourites** (D3, P2). The count is of deliberate
  acts only: messages sent (from the Sent folder) and documents linked to the contact. It runs over a sliding 30-day
  window whose start is shown. Opening a message counts for nothing. **Favourites come first,** ordered among
  themselves by their acts, then every other contact by its acts; being a favourite is a place, not an act counted,
  so a favourite stays in view however rare. Decided by the project owner (2026-11-28). **The order, the count and the filing are computed in the crate the shell links,** tested without a
  window (D16), and the inbox only draws them.
  - **A message sent counts once for each contact it addresses,** in `To`, `Cc` or `Bcc` as her Sent copy holds
    them, by the address normalised as CM14 does: addressing someone in copy is a deliberate act too. Her drafts count
    for nothing. It is placed in the window by the date her server stored her Sent copy (`INTERNALDATE`), failing
    that by the `Date` her own client wrote, which is hers and not a sender's claim.
  - **A document linked to a contact,** in v0.0.14, is a promotion of one of that contact's messages or attachments
    (CM12), the only gesture that links one; it counts at the time of the promotion.
  - **Every contact stub is an entry,** those with neither an act in the window nor a favourite after the others, so
    a correspondent never disappears from the inbox.
- **CM19 — Mail arriving is said once, in Sovereign's own words.** A sync that brings new mail shows a notice, says it
  to a screen reader once (C-SAY's rule), and never takes the focus. The notice says how many messages arrived and
  for which account: no subject and no name, which a sender writes.
- **CM19b — What a sender wrote stays inside the message.** Control and direction-override characters in a subject, a
  name, an address or an attachment's name are shown as marks, never obeyed, so a name cannot be made to read backwards. The
  subject and the attachments' names are scanned for personal data as the body is. **They are stored in their
  tokenised form beside the body,** by the ingest at fetch and by the sweep, and a finding in them is keyed by its
  field as well as its span (ch. 09, SW2: « within its field »), so equal spans in two fields make two records; the
  body's findings keep the keys they have. They are built with the inbox that shows them, since nothing before it
  shows or reads a subject.
- **CM24 — A sender the provider did not verify is never mixed with a contact** (the project owner, 2026-11-26: « on
  ne peut pas se permettre de mélanger les provenances, ce serait trahir la confiance de l'utilisateur »). The inbox is
  organised by contacts; a message whose visible sender nobody verified would otherwise sit among a real contact's.
  - **Her own mail is known by where the server holds it, never by its `From`.** A message in the folder the server
    marks `\Sent` is hers (or, where the server marks no folder `\Sent`, in the folder named so in English, as CM5
    does for spam and trash; the same for `\Drafts`), since the server is trusted to hold the mail: it carries no verdict, since her provider never
    received it, and it sits in its conversation (CM16) and counts for the order (CM18). Her drafts are hers too, and
    count for nothing. A received message that names her own address as its sender is not « sent by her »: it gets its
    verdict like any other.
  - **The verdict is for received mail, and it is the provider's.** Sovereign reads the `Authentication-Results` header that the person's own
    provider added on receiving the message, recognised by the provider's identifier, which each account's
    configuration names. **How a known provider writes its results is part of what Sovereign knows of it, beside its
    identifier,** and which lines are read follows from it:
    - **The provider's line is the topmost `Authentication-Results` field of the whole header, whatever its
      identifier** (◐ built 2026-12-11, held by its tests at a second run, the host read; decided by the project owner,
      2026-12-11). If it
      bears the provider's identifier, it is read, as below. If it bears another identifier, the message is not
      verified, even when a line lower in the header bears the provider's: a line bearing the provider's identifier
      anywhere lower is a sender's claim, and it is never read. Measured on her mailboxes (2026-12-11): neither Gmail
      nor Fastmail writes its line as the header's first field; each writes it as the topmost `Authentication-Results`,
      under fields it writes itself on receiving: for Gmail, `Received-SPF` right above it in 108,226 of 109,715
      messages; for Fastmail's `mx6`, an `ARC-Authentication-Results`, its `Received` or an `X-` field in 2,036 of
      2,036. Fastmail's other receiving servers are not yet positioned. Through the first step, the topmost line
      bearing the provider's identifier was read wherever it stood.
    - **A provider that writes one line** (Gmail): that topmost line, alone. No line under it is read, whatever it says
      and whatever identifier it bears.
    - **A provider that writes several lines one after the other** (Fastmail): **that topmost line, and the lines
      that follow it at once,** read as one: the topmost `Authentication-Results` line, bearing the provider's
      identifier, then each line of the same field bearing the provider's identifier that follows it **with no other
      field between them**; for a provider known by its domain, the lines need not bear the same host under it. The
      first field that is anything else, or an `Authentication-Results` line with another identifier, ends them; no
      line below is read, whatever it says and whatever identifier it bears. Fastmail writes its results over several
      such lines, the DMARC result in none but the last (read in the headers of a received Fastmail message,
      2026-12-01); until then the topmost line alone was read, and such a message was never verified.
    - **An identifier the account's configuration names,** for a provider Sovereign knows nothing else of: read as
      one line, the topmost alone, as for a provider that writes one. That a provider writes several lines is a fact
      Sovereign holds of a provider it names (Fastmail today), never read from the identifier's shape, a domain or a
      name: a provider whose order has not been read may put its line right above what the sender wrote, and one
      line is the reading a sender cannot extend. Decision made by Claude Fable 5.2 (2026-12-01), based on principles
      set by the project owner (2026-11-14).
    - **A provider not known** (no identifier): nobody is verified (below).

    **The bounds:** a line among those read too long to be read leaves the message not verified, and nothing around
    it is read instead (CM8); more than eight lines in a run leave it not verified. `ARC-Authentication-Results` and a
    provider's other fields of its own are not read: judging them is another contract. **What « verified » rests
    on:** the provider's own line, known by where it stands. The provider writes it when it receives the message,
    above what the sender wrote, and nothing else in a message tells it from a line a sender wrote. A sender can write
    a line with the provider's identifier only in its own message: for a provider that writes one line, no line under
    it is read; for one whose lines are read as a run, the provider's record of the message's reception stands between
    its lines and what the sender wrote. It also rests on each provider keeping what a sender wrote out of the line it
    writes itself, which has not been measured. Where each provider puts its lines is its own habit, read for each
    provider Sovereign knows in the headers of received messages (Fastmail's and Gmail's on 2026-12-01, one message
    each), and it rests on that reading until a structure survey of real mailboxes measures it. Decision made by
    Claude Fable 5.2 (2026-12-01), based on principles set by the project owner (2026-11-14). A pass declared for a
    parent domain (below) rests, besides, on the provider declaring a pass only for the domain whose policy the
    message passed, read in one Gmail message (2026-12-03) until the same survey measures it. Decision made by Claude
    Fable 5.2 (2026-12-03), based on principles set by the project owner (2026-11-14).
    **What it does not cover in v0.0.14:** a message that did not pass the provider's reception, such as one imported
    from elsewhere or placed in a folder by another program, carries no line of the provider's own, and « verified »
    on such a message is not a guarantee; and a verdict is judged once, when the message is fetched, so a message kept
    from before a change of these rules keeps the verdict it had. These limits are said in the release's notes and
    are to be mended in v0.0.15. Decided by the project owner (2026-12-02). In v0.0.15 the second is mended (a kept
    verdict is judged again when the rule changes); the first stays, measured and said (the second step, below). The identifier is matched whole, never as
    a part of a longer name. **For a provider whose receiving servers each sign their own name, the identifier is the
    provider's domain:** a line's identifier is the provider's when it is that domain, or ends with a dot and that
    domain, so `ams-mx-02.messagingengine.com` is Fastmail's and `messagingengine.com.example` or
    `xmessagingengine.com` is not. Known in v0.0.14: `imap.gmail.com` by the name `mx.google.com`, one line;
    `imap.fastmail.com` by the domain `messagingengine.com` (read in the headers of received Fastmail messages,
    2026-11-28; the structure survey counts it), several lines. Decision made by Claude Fable 5.2 (2026-11-28; how each
    writes its lines, 2026-12-01), based on principles set by the project owner (2026-11-14). Any such header bearing another identifier is a sender's claim and is ignored. For an
    account whose provider's identifier is not known, every sender is « not verified » and its mail is in « Not
    recognized »: the safe side, said in the account's form. A receiving provider must delete incoming headers that claim its own
    identifier (RFC 8601, §5); the contract does not lean on it, and the structure survey of real mailboxes, which
    prints these headers' names and identifiers without their values, tells whether both providers do.
  - **Verified,** in v0.0.14, means the provider's DMARC pass for the visible `From` address's domain **or for a
    parent domain of it**, and nothing else: **exactly one** DMARC result among the provider's lines read above, and a
    pass; none, or more than one, is not verified: the provider has done the alignment, and Sovereign compares two
    domains. A parent is accepted since a provider may declare its pass for the organisation's domain while the
    sender writes from a subdomain of it (read in one Gmail message, 2026-12-03); such a sender was not verified until
    then. Decided by the project owner (2026-12-03).
    - **A parent is matched at a label's boundary:** the `From`'s domain is the domain the result declares, or ends
      with a dot and that domain. `example.com` is a parent of `mail.example.com`; `ample.com` is not a parent of
      `example.com`; neither a sibling (`other.example.com` for `mail.example.com`) nor a child (`a.mail.example.com`
      for `mail.example.com`) is.
    - **A declared domain of one label is never accepted** (`com`, `fr`): it holds at least one dot, once a dot at its
      end is dropped.
    - **The same rule for every provider,** those Sovereign knows and an identifier a configuration names.
    - **No list of public suffixes:** a suffix of two labels under which anyone registers a domain (`co.uk`) is not
      told apart from an organisation's domain. The rule rests on the provider declaring a pass only for the domain
      whose policy the message passed (above, what « verified » rests on).
    - **The comparison stays,** a parent accepted, so that a message whose `From` Sovereign reads otherwise than the
      provider did is never verified under another organisation's pass.
    - Decision made by Claude Fable 5.2 (2026-12-03), based on principles set by the project owner (2026-11-14).

    **A DMARC result is a result of the method `dmarc`** (with its optional version); a result of another method,
    such as an earlier hop's verdict a provider relays (`x-arc-dmarc`), is not one: it verifies nobody and is not
    counted. Decision made by Claude Fable 5.2 (2026-12-03), based on principles set by the project owner
    (2026-11-14). A DMARC result is counted
    when white space or a comment stands before or after its equals sign (RFC 8601 allows both). A dot at the end of
    the declared domain is ignored. The two domains are compared with the case of ASCII letters
    ignored, and only theirs: no other character is turned into a letter (the Kelvin sign is not a `k`). Decision made
    by Claude Fable 5.2 (2026-12-01), based on principles set by the project owner (2026-11-14). SPF alone never verifies: it names
    the envelope, not the sender she sees. Anything else is « not verified »: no line bearing the provider's
    identifier, a DMARC result that is not a pass, none or more than one; with the limit said above for a message that
    did not pass the provider's reception. A sender
    that signs but publishes no DMARC policy is therefore not verified; counting it as verified would need a list of
    organisational domains, a new dependency, which comes back with the survey's count of such mail. Decision made by
    Claude Fable 5.2 (2026-11-26), based on principles set by the project owner (2026-11-14).
  - **A message from a sender not verified** is not shown among a contact's messages, not counted for the inbox's
    order (CM18), not filed by a rule (CM17), and makes no contact stub of its address (CM14). It is reached in the
    inbox's own entry, « Not recognized » (below), marked as not verified, its address shown. The model is told it too: its provenance says « sender not verified by
    {provider} » (CM11).
  - **Its mends in v0.0.15, first step** (decided by the project owner, 2026-12-02: the open limits of v0.0.14's
    verdict are mended in v0.0.15, kept verdicts are judged again when the rule changes, and each provider's order is
    measured; **◐ built 2026-12-09:** in the mail engine, the survey and the desktop's inbox, held by their tests, the
    hosts read at a second run; the inbox's sentences, in the tree, not heard):
    - **A line's items are read as the standard writes them** (RFC 8601 and the grammar it builds on): a quoted string
      is one item, whatever it holds, a semicolon, a space or a parenthesis included; a comment ends at its own
      closing parenthesis, comments within it counted. A quoted string or a comment that is never closed leaves the
      line unread, and the message not verified, as a line past its bound does; nothing after it is read instead.
    - **A verdict is judged again when the rule changes.** Each kept message records the version of the rule that
      judged its sender. When the store is next opened under a newer rule, every message judged by an older one is
      judged again from the message as kept (its original is kept sealed, CM8), nothing fetched again, and it moves
      where its new verdict puts it: into its contact's messages, or into « Not recognized », with the contact stub,
      the order (CM18) and the rules' filing (CM17) following. A message whose original cannot be opened is not
      verified: after the opening, every kept message is judged by the current rule or is not verified (decision made
      by Claude Fable 5.2 (2026-12-09), based on principles set by the project owner (2026-11-14)).
      - **No verdict of an older rule is used:** while a store is judged again, the inbox shows none of its messages,
        and until it is judged again a message counts as not verified for everything else that reads its verdict
        (the assistant's provenance, CM11; a document made of a message); no contact stub that only such messages
        made is kept meanwhile.
      - **The inbox says it,** where it says what Sovereign does with mail (CM27: drawn under « Fetch mail », each
        sentence its own status in the tree, taking no focus), and only when there is something to judge again: «
        Checking the senders of your mail again, by an updated rule. Your messages are kept and will show when it is
        done. » When it ends and some kept messages could not be opened, it says so once, in the same place: « 3
        messages could not be checked again: their sender is shown as not verified. » (« 1 message could not be
        checked again: its sender is shown as not verified. »). What is set aside is shown to the person; a line of
        the shell's own log may stand beside it. Decision made by Claude Fable 5.2 (2026-12-09), based on principles
        set by the project owner (2026-11-14).
      - **An opening cut short resumes:** the version is kept per message, so a store closed half judged judges the
        rest at its next opening, and none twice.
      Through v0.0.14 a verdict was judged once, at the fetch.
    - **The structure survey measures each provider's order,** still printing names and counts, never a value nor an
      address: for each provider identifier it meets, how its lines stand among the message's fields. The project
      owner runs it on her own mailboxes. Through v0.0.14 it read the topmost line of any identifier
      only.
    - **The second step, from that measure** (her survey of 2026-12-11; ◐ built 2026-12-11, held by its tests at a second run):
      - **the provider's line is the topmost `Authentication-Results` field, whatever its identifier** (above; decided
        by the project owner, 2026-12-11). The rule's version moves, so every kept verdict is judged again at the
        store's next opening, as above;
      - **what it does not close:** a message the provider never received (imported, placed in a folder by another
        program, or received with no line of the provider's own) carries whatever its writer put at its top, and
        nothing in its bytes tells that apart. A rule on the fields around the line would be imitated by that same
        writer. It stays a known limit, said in the release's notes;
      - **the folded line:** where a provider's line is the last field it writes, as Gmail's is (a field the sending
        side writes, a `DKIM-Signature` or a `From`, stands right under it in 75,058 of 109,715 messages), a sender's
        first field beginning with white space would be joined to it. Fastmail's line is followed by fields it writes
        itself in 1,902 of 2,036. Whether Gmail keeps such a field as it was sent is measured by the project owner's
        test messages before any rule is written; until then a known limit, said in the release's notes;
      - **the survey's next counts:** the names under each provider's domain (Gmail's topmost line bears another
        name under `google.com` in about 18,070 copies, not yet named), and the position for each of them, bounded
        to each folder's recent messages.
  - **Its tests,** on synthetic mails, the verdict being a function of the headers and the account's identifier:
    - each verdict, a DKIM pass without a DMARC pass (not verified), and a DMARC pass for another domain than the
      visible `From`'s or a parent of it, which is not a pass for this mail;
    - a pass declared for a parent of the `From`'s domain verifies, and a pass for the equal domain still does; a pass
      for a sibling, for a child, for a name that ends the `From`'s domain within a label (`ample.com` for
      `example.com`), or for a domain of one label does not; two DMARC results, one of them for a parent, leave the
      sender not verified; the case of ASCII letters and a dot at the declared domain's end do not change a parent's
      verdict; the same for a provider read as one line and for one read as a run; a `From` whose domain holds two
      dots in a row gives no sender (CM14), and no pass verifies it;
    - for a provider that writes several lines, its lines at the top read as one: four consecutive lines, the DMARC
      pass in the last, verify; one line still does; a provider's line after any other field is not read; a line with
      another identifier among them ends them; two DMARC results, a line past its bound, or nine lines leave the
      sender not verified; the `ARC-` and the provider's other fields are not read;
    - for a provider that writes one line, in its order (its reception lines, then its line last, then the sender's
      first field): its one line with a pass verifies; a sender's line right under it is not read, whatever it says;
      its line with no DMARC result and a sender's pass under it leave the sender not verified; four consecutive lines
      under its name, the pass in the last, do not verify; an identifier a configuration names reads one line the
      same way;
    - a DMARC result spelled with white space or a comment around its equals sign is counted; a `From` domain with a
      character outside ASCII that some rules would turn into a letter does not match;
    - a relayed `x-arc-dmarc=pass` among the provider's lines, beside its own `dmarc=none` or with no `dmarc` result,
      leaves the sender not verified; beside its own `dmarc=pass`, the sender is verified, one result and not two; for
      a provider read as a run and for one read as one line;
    - SPF passing alone leaves the sender not verified;
    - a message in `\Sent` with no verdict sits in its conversation and counts; a received mail with her address as
      `From` and no DMARC pass is in « Not recognized »;
    - an identifier that only contains the provider's (`mx.provider.com.example`) is not the provider's;
    - **the first step's mends:** a quoted string holding a semicolon, a space or a parenthesis is one item; a
      comment holding a quote, and comments within
      a comment, end where the standard ends them; a quoted string or a comment never closed leaves the sender not
      verified; for a provider read as a run and for one read as one line;
    - a store with messages judged by an older rule, opened under the new one: each is judged again from its kept
      original, a sender verified before and not now leaves its contact for « Not recognized », and the other way,
      the contact stubs and the order following; a message judged by the current rule is not judged again; an
      original that cannot be opened leaves its message not verified; the inbox shows no message before the judging
      ends, and says the first sentence meanwhile, in the place and the tree's status of CM27, and only then; when
      originals could not be opened, the second sentence with their number, singular and plural; a store closed half
      judged judges the rest at its next opening, none twice;
    - **the second step's position:** a line bearing the provider's identifier under a topmost `Authentication-Results`
      field of another identifier, with a DMARC pass, leaves the sender not verified, for a provider read as one line,
      for one read as a run, and for an identifier a configuration names; the same line topmost verifies; a message
      judged under the first step's rule is judged again;
    - the survey, on synthetic headers, prints counts and field names only, never a value nor an address.
- **CM25 — The mail commands' report, in her chat.** When she asks to see her contacts or her messages (the commands
  `list_contacts` and `view_messages`), the answer is Sovereign's outcome line in the chat (ch. 08, *An action reports
  what happened*: *reported*), built from what the assistant's tools read (CM11), and shown for her:
  - **Newest first,** by the date her server received each message (`INTERNALDATE`, which CM1 allows; the earliest of
    its folders' where it is in several), never by its `Date` header, which its sender writes. The store keeps that
    date with the message. A message whose date is not known comes after the dated ones.
  - **Without the fence's lines,** which are written for the model. What the fence does to the text stays: a
    redacted injection attempt is shown as redacted, and the provenance « sender not verified » (CM24) stays with its
    message. A sender's control and direction characters are shown as marks in every text of the report, a body and an
    address as well as a subject or a name (CM19b), and a sender's line breaks become spaces, so one item stays one
    line.
  - **Masked as the model reads it:** a body's personal data by its labels, a body not yet scanned masked by the
    patterns (CM11). A contact's address is shown, since it is what the report lists. How the inbox shows the
    personal data of her own mail is the inbox's (CM8, CM14), not this report's.
  - **In the accessibility tree,** the report is nodes of the chat's log, in drawn order: a first node that says, in
    Sovereign's words, what is listed and how many, then one node per message or contact listed, so a screen reader
    moves from one to the next. Each node is heard with the prefix the chat's other outcome lines have. Its arrival
    is announced once, politely, by its first node only; the rest is read when she moves to it. It has no key of its
    own: the chat's log is read as it is for any message (ch. 12, C-SAY).
  - **Its tests:** a message whose `Date` header is later than every other's but which the server received first is
    listed last; no line of the chat's text is a fence's line; the tree holds the first node and one node per item, in
    order, and the announcement is the first node's text only.

**Accounts, credentials, stores**
- **CM20 — Two accounts.** The configuration holds a list of accounts, each with its own credential, cursors and
  folders, under its persona.
- **CM21 — The password, as the person chooses** (the project owner, 2026-11-13: « Au choix de l'utilisateur »,
  P17b's pattern): an app password per device, which stays on it and can be revoked at the provider, or one password
  kept account-wide, encrypted, which travels by device sync. The account-wide password is a record of the
  personal-data vault (ch. 09), which travels; the per-device one is kept in the device's own encrypted store, under
  its persona, and never synced. Neither is ever in a configuration file or in a log.
- **CM22 — Every store this contract creates names its persona and its deletion rule:**
  - the accounts' configuration, which no longer holds an address in clear in the shared directory (through v0.0.13
    `comms.toml` held the address in clear, read by any persona);
  - the messages, their originals and the folders' cursors;
  - the contacts, their nature and the favourites;
  - the filing choices and the promotions;
  - the local hides (CM3);
  - the personal-data sweep's review queue for messages, which belongs to its persona as for documents (ch. 09, SW4).

  **Deleting the persona** removes all of them. **Deleting an account on a device** removes, on that device, what its
  fetch derived and what is that device's own:
  - its entry in the accounts' configuration, and its per-device password (CM21);
  - its messages, their originals, its folders' cursors and the local hides of those messages;
  - the contact stubs and conversations that only its messages name; one another account's message still names stays.

  **Its account-wide password (CM21) is removed on every device** of the persona: a secret she removes is removed, and
  no device keeps it in Previous values (ch. 05). A
  device that still has the account keeps it and its mail, and says, in Sovereign's own words, that the password is
  no longer kept and asks for it again; it does not fail a fetch in silence. Decided by the project owner
  (2026-11-27).

  **What the person added stays until the persona goes** (a contact's nature, favourites, filing choices,
  promotions): it travels (CM15), so one device cannot take it back from the others. An addition whose message is gone
  points at nothing and is not shown; a promoted document stays, being a document. The sweep's review queue loses that
  account's entries.

  The walk of the stores by persona (ch. 07) runs again at the release gate, over every store named here.
- **CM23 — Mail is switched on by a release's decision, for reading only.** One switch turns fetching and the account
  form on; compose and send stay compiled off and unreachable (through v0.0.13 one constant gated all four; from
  v0.0.15 a switch of their own turns them on, C-SEND SN1). Whether
  the sending library stays linked is read at the build. The release check holds that the sending library is at a
  version without the known advisories (0.11.24 or later), or is not linked at all. The
  release gate checks that reading is on because the release decided it, and that sending's switch agrees with its
  own line of the record (C-SEND SN1; through v0.0.14, that sending was off; v0.0.9's slip, above). **The decision is a line of the release's record** (its checklist), naming the release and the project
  owner's word that mail is read in it. The gate reads the switch's value in the source it builds and that line, and
  fails when they differ: reading on with no such line, or the line with reading off. The switch's value alone is
  never taken as the decision.
- **CM26 — The account form.** It opens by `e` on the canvas, as « Email setup » did, only while mail is switched on
  (CM23). Through v0.0.13 it asked for an SMTP server too, and kept the password for the session only.
  - **What it shows:** the title « Email accounts », then one line per account (at most two, CM20): its address, its
    server, where its password is kept (« Password on this device » or « Password on all your devices »), and the
    authority its connection trusts, in words (LG4). Each line has two buttons, « Change password » and « Delete on
    this device ». « Add an account » is shown while she has fewer than two. Last comes « Close », drawn and in the
    tree, which closes the form as Escape does, keeping nothing typed: a pointer can leave the form too.
  - **The authority an account's line names is the true one:** for a provider the gate pins (LG4), its pinned
    authority (« Trusts Google Trust Services », « Trusts Let's Encrypt »), from the moment it is added; for a server
    the gate does not pin, before its first connection, « At its first connection, Sovereign will trust the authority
    {server} presents, and name it here. », and after it the authority it was pinned to (« Trusts {authority} »). The
    first-connection sentence is never said of a pinned provider. Decision made by Claude Fable 5.2 (2026-12-01),
    based on principles set by the project owner (2026-11-14).
  - **Its lines follow what happened:** they are read again after every fetch and every step on an account, also
    while the form is open, so a fetch refused is on its account's line at once.
  - **A failure belongs to its account,** not to its server: two accounts on one server each have their own line, and
    one's success does not remove the other's failure. **Saving a new password for an account removes that account's
    failure line,** which told of a fetch made with the password before; the form still connects to nothing by
    itself, and the next « Fetch mail » or unlock says whether the new password is right. Through v0.0.14's
    development the line was kept by server and stayed after the password was corrected, until a fetch succeeded
    (the project owner's second check on real mail, 2026-12-02). Decision made by Claude Fable 5.2 (2026-12-02),
    based on principles set by the project owner (2026-11-14). **Deleting an account forgets its failure line** as
    well. Decision made by Claude Fable 5.2 (2026-12-03), based on principles set by the project owner (2026-11-14).
  - **Adding an account** shows three fields, « Address », « Mail server » and « Password », with the port, 993,
    written beside the server and not asked (LG4: implicit TLS only), and the password's two choices (CM21) as two
    radio buttons in a group named « Where the password is kept »: « On this device only (an app password you can
    revoke at your provider) » and « On all my devices (encrypted, it travels with your other data) ». **Neither is
    chosen when the form opens:** it is her choice (CM21), and a choice made in advance is the one most people keep, so
    « Add » says « Choose where the password is kept » until one is chosen, and adds nothing. Decision made by Claude
    Fable 5.2 (2026-11-28), based on principles set by the project owner (2026-11-14). « Change password » and « Enter password » show the password field and the
    two choices for that account, the current choice chosen, with the buttons « Save password » and « Cancel »; « Save
    password » keeps the password typed and, when the choice changed, moves it (CM21); « Cancel » and Escape change
    nothing.
  - **The password field works as the locked screens' secret fields do** (ch. 12, L4): Ctrl+V pastes the
    clipboard's text, trimmed, into the focused field, the password's included; a button beside the password field,
    « Show password » or « Hide password », drawn and in the tree, and Alt+F8 from any field of the form, show or
    hide what is typed; the drawn hint under the field says « Alt+F8 to show », and the field's description in the
    tree is that hint. Shown or hidden, the field exposes to the tree only its number of characters. Decision made by
    Claude Fable 5.2 (2026-12-01), based on principles set by the project owner (2026-11-14).
  - **The address is the login.** An account is its server and its login (CM7), and the form asks no login apart: it
    takes the address. That holds for the providers Sovereign is checked with; a server whose login is not the
    address cannot be added, a known limit.
  - **What the form says, in Sovereign's words, before she adds:** for a server whose provider's identifier is not
    known, « Sovereign does not know how {server} checks senders, so all its mail will be in « Not recognized ». »
    (CM24); the identifiers known are those of the providers the gate's built-in configuration names (LG4's pinned
    providers). For a server on another provider than the pinned ones, « At its first connection, Sovereign will trust
    the authority {server} presents, and name it here. »: nothing connects before « Add », so the authority is named
    after, on the account's line (LG4). For a server on her own network, « {server} is on your own network.
    Sovereign does not reach mail servers there. » (LG5), and « Add » adds nothing; it names no version, so that it
    holds from one release to the next, and « mail servers », since the sync of her devices does reach her own
    network (decision made by Claude Fable 5.2 (2026-12-11), based on principles set by the project owner
    (2026-11-14)).
  - **Where the focus starts:** on the first field when adding; otherwise on the first account's « Change password »,
    or on « Add an account » when there is none.
  - **A refusal of the gate** other than a new authority (a certificate that fails normal validation, a server that
    does not answer, a login refused) is said on the account's line, in Sovereign's words: which and why (LG4, LG5).
    The fetch of that account stops; the others go on.
    - **The reason is written for a person,** on the account's line (« {server} could not be fetched at {time}: … »)
      and in the sentence under « Fetch mail » (CM27), whatever refused, the gate or the server: « The server refused
      the address or the password. » (a login refused); « The server's certificate did not pass validation. »; « The
      server's name has no address. »; « The server could not be reached. »; « The server did not answer in time. »;
      « The server's address is not a public address. »; and, for any other failure, « This account could not be
      fetched. », which claims nothing about a connection: some refusals of the gate come before any. When the
      server gave a text of its own, it may follow, quoted: « The server said: « … » », shown
      with the marks of a sender's text and cut at 256 characters (CM8), since it is neither hers nor ours. **Nothing
      of a library's own notation** reaches her (`code:`, `None`, `Some(…)`, an error's type name). Through v0.0.14's
      development a refused login was shown as the IMAP library wrote it (the project owner's second check on real
      mail, 2026-12-02). Decision made by Claude Fable 5.2 (2026-12-02), based on principles set by the project owner
      (2026-11-14).
  - **Adding is her consent** (LG2): the account's consent is written when she presses « Add », and only then.
    Nothing else writes a consent, a fetch included.
  - **A password removed elsewhere** (CM22): the account's line says « The password is no longer kept here. Enter
    it again to fetch this account's mail. », with the button « Enter password ». A fetch of that account does not
    run in silence: it shows the same sentence once, as a notice that does not take the focus (CM19's kind), and
    nothing is asked of the server.
  - **Deleting on this device** asks first, in a dialog of the kind of SQ1 (ch. 12), named « Delete {address} on
    this device? »: « Its messages, their originals and its folders' place on this device are deleted, with the
    contacts and conversations that only its messages name. », and, when the password is kept on all her devices,
    « Its password is removed from all your devices; the others will ask for it again. », else « Its password on this
    device is deleted. », then « Nothing changes on the server. » (decided by the project owner, 2026-12-04). Its
    buttons are « Cancel » and « Delete »; the focus starts on « Cancel », and Escape
    cancels. **Answered by « Cancel » or Escape, the focus returns to the « Delete on this device » that opened it**,
    so a screen reader resumes where it was. Decided by the project owner (2026-12-04).
  - **A new authority** (LG4) is a dialog of the kind of SQ1: the title « {server} presented another authority »,
    the authority presented and the one expected, and the buttons « Refuse » and « Trust {authority} for {server} »;
    the focus starts on « Refuse », and Escape refuses. Nothing is fetched until she answers. After « Refuse », that
    account is not fetched; her next fetch asks again, as the server presents the same chain.
  - **These two dialogs are windows of their own** for a screen reader, as the shell's other dialogs are (ch. 12,
    C-SAY SY5): each is a dialog node named by its question, given anew each time it opens, with the focus inside it
    in the frame that shows it; the form's own node keeps its name while no dialog is shown. Decided by the project
    owner (2026-12-04), after her pass with Narrator on the first candidate.
  - **In the accessibility tree:** the form is a dialog named « Email accounts ». Its lines are labels spoken by
    their value (ch. 12, L1); each field is a text input named by its drawn label; the password field exposes only
    its number of characters, as the login's does; the two choices are radio buttons inside a group named as drawn,
    the chosen one checked; each button is named as drawn and takes a screen reader's Click and Focus; the sentence
    under « Add » and the form's status are a status region, read once when they change. The two dialogs are in the
    tree as SQ1 asks, and on top, alone (SQ2).
  - **The keys:** Tab and Shift+Tab move through the fields, the choices and the buttons, and stay inside the form;
    the arrow keys move between the two choices and Space chooses; Enter presses the focused button, and in a field
    presses « Add »; Escape closes the form, keeping nothing typed. A line of the form says its keys (SQ4). An
    answer by a key or a screen reader goes through the same check as a click (SQ5).
  - **Its tests,** through the tree and its actions: the form and both dialogs named and focused as above; « Add »
    with no choice adds nothing and says why; a consent exists after « Add » and none before, and a fetch writes
    none; the asking line and the notice after a removal elsewhere, with no request to the server; the deletion's
    sentence on every device present only for a password kept on all of them; the new authority's dialog refuses by
    Escape and by its focused button; the keys move and press as said; « Close » drawn and in the tree, closing the
    form by a click and by a screen reader's Click, keeping nothing typed; Ctrl+V pastes into the password field, and
    « Show password » (a click, a screen reader's Click) and Alt+F8 show and hide it, the tree giving its number of
    characters only, shown or not, and its description the drawn hint; a pinned provider's line names its pinned
    authority and never the first-connection sentence, a server not pinned names the sentence before its first
    connection and its authority after; a fetch refused while the form is open shows on its account's line.

- **CM27 — The inbox, reading.** With mail switched on (CM23), the inbox (`i`) lists the persona's mail from the mail
  store, computed in the crate (CM18, D16); the graph's contacts and messages of v0.0.13 no longer fill it.
  - **Mail is fetched** when she presses « Fetch mail », at the top of the inbox, and once at each unlock, for every
    account whose password is kept; the account's consent (LG2) covers both. Nothing fetches on a timer in v0.0.14.
    Decided by the project owner (2026-11-28). A
    fetch that brings mail says it as CM19 does; an account that cannot be fetched says why on its line in the form
    (CM26), and once in the inbox as a status, which takes no focus.
  - **A message's date is shown in local time** (decided by the project owner, 2026-12-23): every date of a message
    that Sovereign shows or writes (its line in an entry, the opened message's « Date », a conversation's lines, a
    message too large, the first line of a document made from a message, the Messages panel's times) is the moment
    the server received it, in the device's local time, in History's format (`YYYY-MM-DD HH:MM`). Through the second
    candidate of v0.0.15 it was written in universal time, with nothing to say so. Its test: a message received at
    08:59 UTC, the local offset fixed at +05:30 by the tests' seam, reads « 14:29 » in its line and in its « Date »,
    and « 08:59 » nowhere; a test that compared with the machine's own zone would prove nothing on a machine at
    offset zero.
  - **What Sovereign says about mail is drawn in the inbox,** under « Fetch mail »: every sentence said since the
    last fetch began, or since the last gesture that said one (mail arrived, CM19; a fetch that failed; « Document
    made in … »; a gesture that could not be done), each on its own line, in the order said. One fetch of several
    accounts may say several; none replaces another. The start of the next fetch, whoever starts it, the next
    gesture that says a sentence, and the inbox's close remove them; no timer does, and they take no focus. Each is
    its own status in the tree, read once when it comes, and a sentence said again by a later fetch is read again,
    so what a screen reader hears is also drawn, and stays to be read. Decision made by Claude Fable 5.2 (2026-12-01
    and 2026-12-02), based on principles set by the project owner (2026-11-14).
  - **Settings › Comms** (ch. 12), with mail switched on, shows how many accounts there are (« Accounts: 2 »,
    « Accounts: none ») and « Email accounts: press e », and follows a change: an account added or deleted while
    Settings is open shows there at once. Decision made by Claude Fable 5.2 (2026-12-01), based on principles set by
    the project owner (2026-11-14).
  - **The list:** her contacts in CM18's order, then « Not recognized » (CM24) when it holds mail, hidden messages
    included, so that its « Hidden messages » stays reachable (CM28). A contact's entry
    shows its name as its latest message claims it, its address beside it (CM14), its nature when she set one,
    « Favourite » when it is one, and how many of its messages are not read (CM2). « Not recognized » shows how many
    messages it holds. **A verified sender carries no word:** in v0.0.14 verification is the default, and only its
    absence is said, by the sender's place (last, in « Not recognized ») and by « Sender not verified by
    {provider} » on its messages, so that the reading of verified mail is not crowded. Decided by the project owner
    (2026-12-02).
  - **Messages too large** (CM8): after « Not recognized », while any message was past the size bound, an entry of
    its own, « Messages too large, {n} » (« 1 message too large » for one; past 100, CM8b). Opened, one line per such
    message: « A message too large to fetch: {size} MB, received {date}, in {folder} ({account}) », its size in
    megabytes of a
    million bytes with one decimal (« 34.0 MB »), so that a message just past the bound does not read as the bound,
    its date the server's in the inbox's own format, its account as an opened message names it (decision made by
    Claude Fable 5.2 (2026-11-30), based on principles set by the project owner (2026-11-14)). Its folder is named
    by the server, a text neither hers nor ours: whole up to 256 characters as the server wrote them, past them its
    first 256 and « … », then shown with the marks of a sender's text (CM8), the bound counted before the marks. A
    folder's name with characters outside ASCII is shown as the server writes it (« Envoy&AOk-s »): its modified
    UTF-7 is not decoded yet (decision made by Claude Fable 5.2 (2026-11-30 and 2026-12-01), based on principles
    set by the project owner (2026-11-14)). Such a
    message has no identity, so no sender and no contact; its line cannot be opened, hidden or filed, and its original
    stays on the server, untouched. In the accessibility tree, the entry and each line are list items named as drawn;
    the keys are the list's. Decision made by Claude Fable 5.2 (2026-11-30), based on principles set by the project
    owner (2026-11-14).
  - **A contact's messages,** newest first by the date the server received them (CM25), each line with who sent it
    (« You » for her own), its date, its subject, « unread » when it is, and its account when she has two (CM16). A
    message is « unread » until the server marks it `\Seen` or she opens it on this device, which marks it on this
    device only (CM2). « Not recognized » lists its messages the same way, each with its address and « Sender not
    verified by {provider} » (CM24). **{provider} is named as a person knows it:** « Gmail » and « Fastmail » for the
    providers Sovereign knows, the identifier the account's configuration names for another, and « Sender not
    verified » alone when there is none. The model's provenance line (CM11) names them the same way.
  - **A message,** opened: who it claims to be from, with the address and the provenance line when the sender was not
    verified; whom it was sent to; the date; the account; the subject; the body as text (CM8), each token shown by its
    label (CM10); the attachments by name, type and decoded size; and, under it, the other messages of its
    conversation, newest first (CM16). A sender's control and direction characters are marks everywhere (CM19b).
    **So are an address's:** every address the inbox draws (on a message's line, in a contact's entry, beside
    « Sender not verified », in « From: » and « To: » of an opened message, and a link's address) shows them as marks,
    and the tree's names with it. The address kept, compared and opened is the one written. Decision made by Claude
    Fable 5.2 (2026-12-03), based on principles set by the project owner (2026-11-14).
  - **A link** is shown as its text followed by the address it opens, « {text} — {address} », and nothing else is
    done with it (CM13): Enter on it, or a click, opens that address in Sovereign's browser (ch. 10). **A link is a
    link the message made** (an HTML anchor); an address written as plain text in a body stays text, and Sovereign
    makes no link of it, so nothing a sender types becomes a gesture's target unless the message itself says so.
  - **The inbox scrolls, in every view** (the list, a contact's messages, an opened message, a dialog), as the shell's
    other lists do (ch. 12, the Alerts window, AL5) and in no way of its own:
    - **held at the top of the body,** never scrolled: « Fetch mail » and the sentences said under it (above), so a
      failure said is never scrolled out of sight and the fetch is always one click away; in a dialog, its name.
      Everything under them scrolls, the keys line included, which stays the last line;
    - **the wheel** scrolls the rest; **a scrollbar** is drawn when it does not fit, and dragging it scrolls;
    - **the focused line is always drawn whole:** after every move of the focus (the arrows, Tab and Shift+Tab, Page
      Up and Page Down), the least scroll that brings it wholly into view; Page Up and Page Down move the focus by as
      many lines as the view holds; a key that acts on the focused line acts only on one drawn whole;
    - **a line outside the view is not drawn,** so what is not seen costs nothing to draw, however long the list or the
      message; a click is resolved against what was drawn;
    - **nor laid out** (v0.0.15; specified and ◐ built 2026-12-10, in the desktop shell): a line of an opened message is laid out only when
      it is in the view or near it, within a window's height above and below, as a document's runs are placed
      (ch. 12, C-READ RD2); a line laid out is not laid out again while it stays near the view and the message, the
      window's width and the text's size stay the same, two lines of the same text included; a line that leaves the
      view's neighbourhood lets its layout go; and a frame copies neither a line's layout nor its text to keep what it
      laid out. So what one frame costs, in work and in memory, follows the view, not the message: opening a message
      of a million lines costs what its window shows. Decided for v0.0.15 by the project owner (2026-12-03);
      - **a line not yet laid out counts by an estimated height** for the scroll's reach and the scrollbar, replaced
        by its true height when it comes near. **What is drawn in the view does not move when an estimate settles:**
        the view stays held to its top line, and the thumb and the reach take the difference, also on the frame of a
        gesture itself, so that a wheel turn up moves the text exactly as far as a turn down; scrolled to the
        bottom, the last line is drawn, and stays drawn while the last estimates settle. In a message of long
        paragraphs the thumb may shift, and the end move by a few lines, as she scrolls; the text she reads does
        not. Decision made by Claude Fable 5.2 (2026-12-10), based on principles set by the project owner
        (2026-11-14);
    - **a line of an opened message longer than 1,000 characters is drawn as several lines,** each piece cut at its
      last white space when it has one, else at 1,000 characters, so that one long paragraph is never one line too
      large to draw. The cut is for the drawing only: the body kept, a document made from the message and the body's
      text in the tree are unchanged. An attachment's line and a link's line are cut the same way. Decision made by
      Claude Fable 5.2 (2026-12-03), based on principles set by the project owner (2026-11-14);
    - a refresh (a fetch that brings mail, a gesture) keeps the focused line and the scroll where they were, as the
      Alerts window's AL7 does.
    - **Why:** through v0.0.14's development the inbox drew every line from its top and did not scroll: a list or a
      message longer than the window was cut, « Not recognized » and « Messages too large », which stand last, could
      not be reached, and the arrows moved a focus nobody could see (the project owner's second check on real mail,
      2026-12-02: « Je ne peux pas descendre la liste, ni au clavier avec les flèches, ni à la souris en scrollant et
      pas de scrollbar »). What cannot be reached is not built. Decision made by Claude Fable 5.2 (2026-12-02), based
      on principles set by the project owner (2026-11-14).
  - **In the accessibility tree:** the window is named « Inbox »; the list's entries are list items named as drawn
    (« {name}, {address}, {n} unread, Favourite, {nature} », the parts that apply; « Not recognized, {n} messages »,
    « Not recognized, 1 message » for one);
    a message's line is a list item named « {sender}, {subject}, {date}, unread » (the parts that apply), its account,
    when she has two, in the item's description, which a screen reader reads after the name; an opened
    message's parts are labels spoken by their value, the body included; each link is a link named
    « {text} — {address} »; « Fetch mail » and « Back » are buttons named as drawn. CM19's notice is said once and
    takes no focus.
  - **The keys:** Up and Down move in a list, Enter opens the entry or the message, Backspace or « Back » goes back one
    level, Escape closes the inbox; Tab moves between the list and the buttons and, in an opened message, through its
    links in order. A line of the window says its keys (SQ4). Each key does what a click does (SQ5).
  - **Its tests,** through the tree and its actions, over a fixture store: the list's order and names, « Not
    recognized » last and only with mail; a contact's messages newest first by the server's date; « unread » cleared by
    opening, on this device only, with no flag sent (CM1); a link's node names its address, and opening it reaches the
    browser with that address and nothing before the gesture; marks for a right-to-left override in a subject and a
    name; « Fetch mail » fetches every account with a password; the notice said once without the focus; the keys as
    said; the sentences about mail drawn under « Fetch mail », each on its line and each its own status, a fetch that
    failed among them; one fetch that says two keeps both; the next fetch's start removes them, also when it says
    nothing, and so does the inbox's close, with no timer; Settings › Comms gives the number of accounts
    and follows an account added or deleted while it is open; a list and an opened message longer than the window:
    the wheel, the scrollbar, the arrows and Page Up and Page Down reach their last line, the focused line drawn whole
    after every move, « Fetch mail » and the sentences held at the top, and no line outside the view drawn; « Inbox »
    in the header while a dialog is shown; a refused login said in words, with no library notation; an address with a
    right-to-left override shown with marks in each place an address is drawn, and in the tree's names, the address
    kept unchanged; a body line of more than 1,000 characters drawn as several lines, cut at white space, and one with
    no white space cut at 1,000, the body's text in the tree unchanged; a deleted account's failure line gone; a
    message of 200,000 lines, all of the same text, opened, scrolled to its end and back: at no frame are more lines
    laid out, or more layouts kept, than three window heights hold, and a frame with nothing changed lays out none;
    the lines drawn, the scroll's reach and the body's text in the tree as before; distinct lines long enough to wrap,
    the view in the middle, lines above it coming near: the lines drawn in the view keep their place as heights above
    settle, and once the bottom is reached the last line is drawn at every frame.
- **CM28 — Her gestures in the inbox.** Each is hers, done by a button, and each can be undone; none is done by the
  assistant without the action gate (CM11), and none writes to the server (CM1).
  - **On an opened message,** three buttons: « Hide on this device », « Make a document » and « File into a thread ».
  - **Hiding** (CM3) takes the message out of the lists on this device and shows a toast « Message hidden on this
    device. » with « Undo (Ctrl+Z) », as the trash's toast does (ch. 12, SQ7). A contact's view, and « Not
    recognized », end with « Hidden messages ({n}) » while it holds any; it lists them, each with « Bring back ».
  - **« Make a document »** (CM12) opens a dialog of the kind of SQ1 named « Make a document from this message »: what
    to make it from, as radio buttons (« The message's text », then each attachment by its name), the first chosen;
    the thread, as a list of her threads, none chosen; and the buttons « Cancel » and « Make the document », which
    says « Choose a thread » until one is chosen. The document is external content with the message's provenance (ch.
    04), titled by the message's subject as the inbox shows it; afterwards a notice says « Document made in
    {thread}. ». It counts as a document linked to the contact, at its time (CM18). **An attachment with no text
    Sovereign can show** (a PDF, an image) is listed by its name with « no text Sovereign can show yet », and cannot
    be chosen: nothing is made from it in v0.0.14, so no empty document lands in her thread and travels. In the
    accessibility tree its radio button is marked unavailable and takes no Click, so a screen reader says so as for
    any unavailable control; the keyboard still reaches it, to read why. Decision made by Claude Fable 5.2
    (2026-11-28), based on principles set by the project owner (2026-11-14).
  - **« File into a thread »** (CM17) opens the same thread list in a dialog named « File this message into a
    thread », with « Cancel » and « File ». A filed message's line and the opened message say « In {thread} », with
    « Undo filing » on the opened message.
  - **On a contact's view,** above its messages: « Add to favourites » or « Remove from favourites »; its nature as
    three radio buttons in a group named « This contact is », « A person », « An organisation », « Automatic », none
    chosen until she chooses (P3); and « File this contact's mail into a thread », the same thread list in a dialog
    named « File {name}'s mail into a thread », with « Cancel » and « File », after which the
    view says « {name}'s mail is filed in {thread}. » with « Stop filing ». « Not recognized » has none of the three:
    its senders are not contacts (CM24). A message opened from it keeps the opened message's three buttons: hiding,
    making a document and filing one message are hers for any message; only a rule needs a contact (CM17).
  - **Where a filing shows in v0.0.14:** in the inbox, on the lines and in the opened message. The thread's lane on
    the canvas does not show mail in v0.0.14, and the assistant's mail tools do not say it. Decided by the project
    owner (2026-11-28); cards of filed mail in a thread's lane come later. A document made from a message (above) is
    in its thread's lane as any document is.
  - **In the accessibility tree:** each button named as drawn, taking Click and Focus; the two radio groups named as
    drawn, the chosen button checked; the dialogs as SQ1 asks, on top and alone (SQ2), the focus starting on
    « Cancel »; the thread list's items as list items named by the thread's name, the chosen one selected; the toast
    as SQ7's (a status, its button a button, no focus taken); the notices as CM19's (said once, no focus).
  - **The keys:** Tab and Shift+Tab move through a view's buttons and groups and stay inside a dialog; the arrow keys
    move in a radio group or the thread list, Space chooses; Enter presses the focused button; Escape closes a dialog
    without doing anything; Ctrl+Z presses the toast's « Undo » only when a click on it would (SQ7). A line of each
    dialog says its keys (SQ4); each key does what a click does (SQ5).
  - **Its tests,** through the tree and its actions, over a fixture store: a hide and its undo by the toast and by
    « Bring back », with nothing sent to the server; a document made from the text and from an attachment, in the
    thread chosen, with the message's provenance, and nothing made without a thread chosen; a message filed and
    unfiled; a contact's rule set and stopped, applying to its later messages (CM17); a favourite added and removed;
    a nature chosen and none before; none of the three on « Not recognized »; the dialogs' focus and Escape; the keys
    as said.
- **CM29 — Mail's own files are written as Sovereign's sealed files are, and one that does not open is said** (v0.0.15;
  specified 2026-12-10 and validated by the project owner the same day; **◐ built the same day** in the mail engine
  and the desktop's shell, held by its tests at a second run, the hosts read; what the notice and the question say is
  in the tree, not heard). Through v0.0.14 mail wrote its sealed files by a writer of its own, with no flush
  to the disk, no owner-only mode, and a temporary name that replaced the file's extension, so that two files of one
  stem shared it; and when one of them did not open, mail stayed off for
  that persona with no word, at every login. Decided by the project owner (2026-12-10): mended in v0.0.15, apart from
  the other findings of the same audit, which go with the guardians.
  - **Written by the protected helper** (ch. 07, *Private file writes*): every file of a persona's mail area, the index,
    each kept message, the accounts, the passwords kept on this device and the gate's consents, is written owner-only
    where the system has modes, flushed to the disk before it takes the old file's place, under its own temporary name
    (its whole name with « .tmp » added, as the helper makes it), which no other file's write shares, the folder
    flushed after. A write cut by a power loss leaves the old file or the new one, whole.
    No file of mail is written another way.
  - **One that does not open is said.** Each of the four files mail opens at the unlock (the index, the accounts, the
    passwords kept on this device, the consents) is read then, the passwords' file included, which through v0.0.14 was
    read only at a first fetch. When one cannot be read with the persona's key, mail stays off for that persona, as
    today, and nothing of that file is read or changed. It is said in Sovereign's words, naming the file by what it holds,
    never by its name on the disk: « Your mail could not be opened: {what} cannot be read. It may have been changed
    while Sovereign was closed, or a write was cut short (a crash, a full disk). Sovereign left it as it is. », {what}
    being « its list of messages », « its accounts », « its saved passwords » or « its permissions for mail
    servers ». The sentence names the two causes as the project owner's words do for the conversation log that cannot
    be verified (ch. 08, *Session log*); decided by the project owner (2026-12-11). Through its first version it
    ended « Nothing was changed. » and named no cause. It is said once at the unlock, as mail's notices are (CM19: in the tree, read once, no focus taken; not
    SQ6's dialog, which holds the focus), and again
    wherever she reaches for mail: `e` opens the account form on that sentence, and the inbox shows it in place of
    its list.
  - **What she can do then.** Beside the sentence, « Set it aside and start again » and « Not now ». « Not now »
    changes nothing. « Set it aside and start again » asks first, saying what follows for that file: for the list of
    messages, « Your messages will be fetched again from your providers. A message no longer there is not shown
    again; it stays on this device. A message you hid is shown again. » (her filing, favourites and
    the rest of her additions live apart, by each message's identity, CM15, and come back with it; a hide is kept
    in the list itself, CM3); for the accounts, « You will add your
    accounts again. »; for the passwords, « You will type each account's password again. »; for the permissions, «
    Each mail server will ask for your permission again at its first connection. »; then « The file is kept beside
    the others, not deleted. », with « Start again » and « Cancel », the focus on « Cancel ». « Start again » renames
    the file with its date, unchanged, and opens mail with that part empty; the other files stay as they are. Each
    button is in the tree by its name and answers Enter and Space; Escape answers as « Cancel » or « Not now ». The
    sentence, the gesture and the first limit of the list's question (a message no longer at her provider): decisions
    made by Claude Fable 5.2 (2026-12-10), based on principles set by the project owner (2026-11-14), and validated
    with the clause by the project owner the same day. The second limit (a message she hid is shown again): decision
    made by Claude Fable 5.2 (2026-12-10), based on principles set by the project owner (2026-11-14), confirmed by
    the project owner (2026-12-11).
  - **Its persona's alone:** what is said and done is the persona's whose file it is (CM22); the other persona's mail
    is not touched and its session says nothing of it.
  - **Its tests:** a scan of the mail crate's and the gate's sources finds no file written but through the helper,
    with the list of what it read; on a system with modes, each of the five kinds of file owner-only after a write; a
    file cut short, one altered and one sealed by the other persona's key, for each of the four: mail off, the notice
    once at the unlock in the tree, the account form and the inbox showing the sentence with its {what}; « Not now »
    and « Cancel » leaving the file byte for byte; « Start again » keeping it under its new name, byte for byte, and
    mail opening with that part empty and the others' contents unchanged; the other persona's session saying nothing;
    the buttons by the keys. What the notice says is in the tree, not heard.
- **CM30 — « Email accounts » closes by an icon** (v0.0.15; specified 2026-12-11; **◐ built the same day** in the
  desktop's shell, held by its tests at a second run, the hosts read; in the tree, not heard). Through v0.0.14 the form
  closed by a « Close » button at its foot. Decided by the project owner (2026-12-03, among mail's cosmetic points): a
  close icon at the form's top right corner, as the desktop's windows have.
  - **Drawn:** a cross in the form's top right corner, its target at least 24 by 24 pixels (WCAG 2.5.8), its lines at
    3:1 against what is under them in both themes (WCAG 1.4.11, as RD4 measures), its focus drawn with the outline.
    The « Close » button at the foot is gone.
  - **Only its drawing moves:** in the tree it is a button named « Close » (TK1's name), its bounds the icon's (SY4),
    and for Tab and the tree's order it stays where « Close » was, last, so that a stray Enter at the form's opening
    closes nothing she typed. A click, Enter or Space on it, a screen reader's Click and Escape all close the form,
    keeping nothing typed, as « Close » did; through v0.0.14 Space did not. A question open over the form (the
    authority's, CM29's) is answered first; the icon does nothing while one is. The form on CM29's sentence draws no
    icon: « Not now » is its way out.
  - **Its tests:** the icon drawn inside the form's box at its top right, its target's size, its contrast computed in
    both themes; no « Close » button at the foot; the tree's « Close » last, its bounds the icon's, Tab reaching it
    last; each of the five ways closing the form with nothing typed kept; the icon doing nothing while a question is
    open.
- **CM31 — A fetch under way is shown, and said** (v0.0.15; specified 2026-12-11; **◐ built the same day** in the
  desktop's shell, held by its tests at a second run, the hosts read; in the tree, not heard). Through v0.0.14 nothing
  showed that a fetch was under way, and a second press of « Fetch mail » started a second fetch beside the first.
  Decided by the project owner (2026-12-03, among mail's cosmetic points): a moving sign from the press until the
  new mail is shown.
  - **While under way:** from « Fetch mail » pressed, or the fetch at the unlock, until every account's fetch has
    ended (brought its mail, failed, or stopped), the inbox draws beside « Fetch mail » the word « Fetching » and
    three dots that come one after the other. A second press while one is under way starts nothing more.
  - **Motion:** the dots move at most twice a second, and do not move at all when the system asks for less motion
    (Windows' « Show animations » off; the desktop's equivalent on Linux), the word and the three dots then drawn
    still. **They stop by themselves five seconds after the press**, drawn still from then on, while « Fetching » and
    the busy button stay until the fetch ends, so that no motion lasts past five seconds on any system (WCAG 2.2.2).
    Decided by the project owner (2026-12-11). **A known limit:** the shell reads the desktop's setting on Linux; on
    Windows « Show animations » is not read in this version, so there the dots move for their five seconds even when
    the system asks for less motion.
  - **For a screen reader:** a status « Fetching mail. », said once when the fetch starts, taking no focus (as
    CM19's notices); « Fetch mail » stays a button, marked busy while the fetch lasts. At the end, what the fetch
    says is said as before (CM19, CM27); a fetch that ends with nothing to say says « Mail fetched. » once, so that
    the end is heard too. Both are mail's sentences, drawn under « Fetch mail » with the others (CM27). The words:
    decision made by Claude Fable 5.2 (2026-12-11), based on principles set by the project owner (2026-11-14).
  - **Its tests:** through the tree and the drawing, with the recording server: from the press to the end, the word
    and the dots drawn and the status in the tree, said once; a second press opening no second connection per
    account; the sign gone at the end, and « Mail fetched. » once when nothing else is said; with less motion asked
    through a seam, the dots drawn the same on every frame; from five seconds after the press, with the fetch held
    open, the dots drawn the same on every frame while the word and the busy button stay; the unlock's fetch showing
    it as well. What a screen
    reader says of it is in the tree, not heard.

**What a screen reader and the keyboard reach:** the account form, the inbox, a contact's messages and a message,
each named in the tree as drawn, reached and answered by the keyboard (C-SAY, SQ9's walk names their drawing
functions). The notice of CM19 is said once. A new root asked to be accepted (LG4) is a dialog of the kind of SQ1.
Each line that says what a screen reader says is « in the tree, not heard » until someone hears it.

**What it asks of the project owner before the release candidate** (a gate, 2026-11-13): which of her real mails may
serve as test data, which never leave the NAS; the structure survey run on her two mailboxes (`EXAMINE`,
`BODYSTRUCTURE` and `BODY.PEEK` only, structure without any value); her check on real mail.

**Where those messages are shown** (the project owner, 2026-11-26: « Il faut une entrée "Not recognized" ou quelque
chose du genre, dans laquelle tous les emails non classés sont accessibles. L'utilisateur peut (ou pourra à terme)
créer un contact ou une institution à partir d'un email de cette file. »): the inbox has an entry of its own, « Not
recognized », where they are reached.
- **In v0.0.14 it holds the mail of senders the provider did not verify** (CM24); a verified sender still makes a
  contact stub by its address (CM14). The project owner's direction (2026-11-26: « je préfère 2, mais je ne veux pas
  trop élargir le lot. Si 1 est plus simple, on commence par là. »): her target is the entry holding every mail that
  belongs to none of her contacts or institutions. That target, the gesture that creates a contact or an institution
  from one of its mails, and filing by institution come later.

### Email, sending — contract (C-SEND)

**Status:** ◐ Built 2026-12-10 in the engine and the desktop's shell, held by its tests at a second run, the hosts
read; **switched on in v0.0.15** (SN1; decided by the project owner, 2026-12-11), its hosts read again with the
switch on (2026-12-11): a message leaves only by her « Send » in the compose window, and only through the gate. What
the compose window and its questions say is in the tree, not heard; what Gmail's and Fastmail's servers do with a
message sent (their Sent copies, SN8) is seen in her trials on real accounts, on the first release candidate. Sending mail is in v0.0.15 (decided by the project owner,
2026-12-08), on the desktop, after mail's mends. It extends C-COMMS: every guarantee there still holds, and reading
stays as it is. Its gate is LG (ch. 02): a message leaves only through it. **Out of this contract:** attachments,
the phone, a message written in HTML, a hidden copy, a message sent later, sending from an account whose provider the
gate does not know (SN3).

**Its threat model.** What she sends is hers; what she replies to is a stranger's. A message she replies to chose its
headers, its addresses and its ids: nothing of it decides where her reply goes beyond the address it is shown from
(CM14), nor what her reply carries beyond the ids that thread it (SN7). The submission server is trusted to carry the
message, not to learn more of her device than the message says. The assistant reads what she shows it; it never
writes, fills or sends a message.

- **SN1 — Sending is switched on by a release's decision, apart from reading.** A second switch turns sending on;
  reading's switch (CM23) does not. The decision is a line of the release's record, as for reading, and the release
  gate reads the switch and that line and fails when they differ. **In v0.0.15 sending is switched on** (decided by
  the project owner, 2026-12-11). **Off still means unreachable,** whichever state a release ships: with the switch
  off, nothing offers to write, reply or send, and the gate refuses every sending purpose. A test that holds a state
  of the switch sets that state itself and never inherits the release's; only the release check and the test of the
  shipped gate read the release's own state (decision made by Claude Fable 5.2 (2026-12-11), based on principles set
  by the project owner (2026-11-14)). **The library** is `lettre` at 0.11.24 or later,
  its default features off, with `tokio1`, `smtp-transport` and `builder` only; its `tracing` feature stays off, so
  that nothing of the conversation with the server, the password's exchange included, can be logged. The release
  check reads both. Sending's library chosen by the project owner (2026-12-08), after a reading of its code against
  the defects known in its kind.
- **SN2 — A message leaves only through the gate, by implicit TLS on port 465.** The gate lets a sending purpose
  through only while sending is switched on, only to port 465, and with the same checks as reading (LG4, LG5): both
  validations, the persona's session open, her consent for the server. Ports 25 and 587 stay refused for every
  purpose. **The submission servers are pinned as the reading servers are:** `smtp.gmail.com` and `smtp.fastmail.com`,
  each with the roots of its provider, read in the provider's documentation and its chain before they are written.
  The library is given the gate's stream; it opens no connection of its own.
- **SN3 — Sending is offered for the providers the gate knows.** An account on Gmail or Fastmail sends through its
  provider's submission server, derived from its reading server: the form asks for nothing more, and the account's
  consent covers it, so sending writes no consent of its own. An account on another provider reads as before and does
  not send: the compose window says so when it opens from that account, « Sending from this account is not available
  yet. », and offers no « Send ». Decided by the project owner (2026-12-10), as was leaving a hidden copy out.
- **SN4 — The compose window.** It opens from the inbox, by « Write » at any level and by « Reply » on an opened
  message: two buttons beside the others, in the tree by those names, reached by Tab in the window's focus order
  after the buttons already there and pressed by Enter or Space, as the others are (decision made by Claude Fable
  5.2, 2026-12-10, based on principles set by the project owner, 2026-11-14). It has the account it sends from
  (chosen when she has two), « To », « Cc », the subject and the body, as plain text. **It is accessible from the
  start:** each field a text field named by its label in the tree; « Send » and « Cancel » buttons named as drawn; Tab
  and Shift+Tab move through them in order; Ctrl+Enter sends as « Send » does; Escape asks as « Cancel » does; a line
  of the window says its keys. **Closing it with text written asks first:** « Discard this message? », with
  « Discard », « Save the draft » and « Keep writing », the focus on « Keep writing », answered by the keyboard as by
  the pointer. **« Save the draft » makes a document of her workspace,** hers and not external: its text with « To »,
  « Cc » and the subject at its head, titled « Draft: {subject} » (« Draft » with no subject), in the thread she
  chooses as « Make a document » asks it (CM28). **It is a document like any other:** the addresses at its head and
  any personal data in its text are kept as every document's are (ch. 09), tokens at rest shown by their kind's
  label; made by the mail's path and not saved through the editor, their records are suspected and wait in the review
  queue (ch. 09, SW1). She opens it and copies from it to write again, taking an address from the personal-data window
  or typing it; it never opens in the compose window, and no store of drafts exists. Nothing written is kept once it
  is discarded or sent: a send that leaves closes the window. Decided by the project owner (2026-12-10: no draft
  system, a third answer if it is cheap); the draft kept as a document, and its personal data kept as every
  document's: decisions made by Claude Fable 5.2 (2026-12-10), based on principles set by the project owner
  (2026-11-14).
- **SN5 — What a message carries is decided by Sovereign, not by what she pasted.** Every address in « To » and
  « Cc » is read by the address parser of CM14 before anything is built: an address it does not read whole is
  refused, named in the window, and never rewritten. Only the address is sent: a name she writes with it is not.
  An address given twice is sent once and counted once. At most 100 recipients in all. The subject is one line: a
  line end in it becomes a space. The body's line ends are written as the standard's, every lone CR or LF made CRLF.
  **The headers are Sovereign's and only these:** `From` (the account's address), `To`, `Cc`, `Subject`, `Date`,
  `Message-ID`, for a reply `In-Reply-To` and `References` (SN7), and the three that say the body is plain text in
  UTF-8: `MIME-Version`, `Content-Type` (`text/plain; charset=utf-8`) and `Content-Transfer-Encoding`. **Nothing names
  her device:** the greeting to the server is the domain of the account's address, and the `Message-ID` is made on
  that domain, never on the machine's name; no header says which program sent it. **A personal-data token** she
  copied into the body from a document of hers (ch. 09) does not resolve there, since the message is not among its
  record's sources: it is shown, and sent, as its kind's label, and its value does not leave. It is not a personal
  item for SN6 and SN8: nothing of it is disclosed, so no question names it and the ledger records nothing for it. To
  send a value she writes it.
- **SN6 — Her « Send » is her confirmation; a question opens only for what she may not have seen.** The action is
  level 4, Transmit, never approved by itself (ch. 08). For a message she composed, « Send » is the confirmation,
  with no further step, unless:
  - **personal data would leave:** the message holds a value the personal-data store knows, or one newly detected
    in it (ch. 09), found by the detection that records nothing. **A value is known** when a record of this persona
    holds it as confirmed or suspected, of any kind, not deleted; a value she dismissed is not, as toward the
    assistant (ch. 09). It is found where it stands whole in the subject or the body, whatever its case, never inside
    a longer word or number; the records are read when she presses « Send », and nothing is recorded by the search.
    What a pattern finds opens the question whatever a record says: a dismissal holds for the content where she gave
    it. A known value written another way (other separators, another spelling) is not found by this clause. The question names what leaves, before anything
    does: each occurrence by its kind and by the words of her message where it stands, never a count alone (« Phone
    number: 079 555 01 23 »), cut at 80 characters with the marks of a received title (ch. 12, C-READ RD5): « This
    message contains personal items, each recorded in your sharing ledger with its recipients: » and the items, one a
    line, the list scrolling when long; then « Send it? », with « Send » and « Back to the message ». **Nothing is
    recorded before a send that left:** « Back to the message » leaves no record and no ledger entry;
  - **or a recipient is new to her:** an address with no message from it or to it in this persona's mail. The
    question names every new address, none hidden behind a count: « You have not written to these addresses before,
    and no message from them is here: », the addresses one a line (« to {address} » alone when there is one), then
    « Send it? », with the same two buttons; each address shown as the inbox shows a sender's (CM14's marks), since
    it may have been pasted. A long list scrolls.
  - When both apply, one dialog holds both, the personal data first, with one « Send » and one « Back to the
    message ». Each is answered by the keyboard as by the pointer, its lines and buttons in the tree, the focus on
    « Back to the message ».
  - Decided by the project owner (2026-12-08: her « Send » confirms; a question only where she may not have seen);
    what « known » and « new to her » mean, the questions' terms and each item shown as she wrote it: decisions made
    by Claude Fable 5.2 (2026-12-10), based on principles set by the project owner (2026-11-14).
- **SN7 — A reply joins its conversation, and goes where it is shown to go.** « Reply » fills « To » with the address
  the message is shown from (CM14); a `Reply-To` header is not read (CM8 reads it nowhere), so a sender cannot send
  her reply elsewhere than where she sees it go; the field is shown and hers to change before « Send ». A list or a
  service that asks for replies elsewhere by that header gets them at the address shown: a known limit, for the
  notes. Replying to a message she sent fills « To » with that message's « To », her own address left out whatever
  its case, and « Cc » starts empty; there is no reply to all, and both fields are hers to change. The subject is the message's,
  with « Re: » in front unless it already starts with « re: » in any case; other prefixes are left as they are.
  `In-Reply-To` is the message's own id when it has one (CM8's bounds), and `References` its references and its id,
  at most 100 ids, the oldest dropped first. The body starts empty: nothing of the message is quoted unless she
  copies it. Decision made by Claude Fable 5.2 (2026-12-10), based on principles set by the project owner
  (2026-11-14).
- **SN8 — A message sent is kept at once, in its conversation.** When the server has accepted it, it is stored, sealed
  in the persona's store as a received message is (CM10), in its conversation (CM16), shown at once as hers and
  counted for the inbox's order from the send (CM18). When the provider's own copy comes back by a fetch of its Sent
  folder, it is known by its `Message-ID` and shown once, not twice: the provider's copy then takes the place of the
  one kept at the send, with what she added to it (CM15), so that every device holds the same message under the same
  identity (CM7), the one each fetches from the server. A provider that keeps no copy leaves the one kept at the send,
  on this device only. Another device sees it by its own fetch. Decided by the project owner (2026-12-08). **The
  sharing ledger** records, with the send, one entry
  per personal item and per recipient (ch. 09): a recipient the ledger ties to a contact under that contact, and one
  it cannot tie to anyone by its address, never skipped, so that SN6's « recorded in your sharing ledger » is true
  for every recipient. **Its items are those SN6's question was built from:** what a pattern found, and each value
  her records know, under that record. Sending is the first released path that writes the ledger. **A send known to
  have failed** writes no entry; **a send whose outcome is unknown** (SN9) writes its entries, each saying that the
  send was not confirmed, so that a disclosure that may have happened stays visible. **An entry the store refuses
  after a send that left is said,** where a send's outcome is said, read once in the tree: « The message was sent. Its
  entries in your sharing ledger could not be written. » Nothing is retried in silence, and the send is not said to
  have failed. Decisions made by Claude Fable 5.2 (2026-12-10), based on principles set by the project owner
  (2026-11-14).
- **SN9 — A send that fails is said, and the message stays.** The window keeps what she wrote and says why, in
  Sovereign's words, as CM26 says a fetch's failure: the gate's refusals, the server's refusal of the login or of a
  recipient (the recipient named; a recipient refused stops the send before the message's text is given, so it
  reaches no one), « The message was not sent. » for any other. When the server's last answer did
  not come, it says « The message may not have been sent. Check your Sent folder before sending it again. »; the
  message is not stored as sent, and the window stays open with her text while she checks; if it had left, the
  provider's copy comes back by a fetch as any message does (decision made by Claude Fable 5.2, 2026-12-10, based
  on principles set by the project owner, 2026-11-14). Nothing of a library's own notation reaches her.
- **SN10 — The assistant drafts in its own window, never in the compose window.** It has no tool that opens, fills or
  sends a message, and no action of the gate is given to it for sending. A draft it writes is a reply in the Chat,
  which she copies herself: **a Chat reply can be copied** whole, by the pointer, by a key and by a screen reader's
  action. Decided by the project owner (2026-12-08).
- **SN11 — The second persona.** Every store sending creates or writes (a message sent, the ledger's entries, a
  draft saved as a document) is the persona's own, as mail's and documents are (CM22). The walk of the personas (ch. 07, AR5) gains, in a duress
  session: an account, a message written and sent to a test server, its reply, the account deleted; none of it
  reaches the other persona's area or what that persona is shown.
- **SN12 — Its tests,** against a scripted submission server on the gate's test path:
  - SN1: the switch off, set by the test itself, nothing sends and the gate refuses; the release check failing with
    the switch on and no record's line, and with `tracing` on;
  - SN2: a sending purpose to 587, to 25, to a server not pinned, without consent, all refused before any
    connection; 465 to a pinned name, through the gate's stream;
  - SN3: an account on another provider: the window's sentence, no « Send »;
  - SN4: « Write » and « Reply » in the tree, reached by Tab and pressed by Enter; the window's tree, names and keys
    in order; Ctrl+Enter; Escape and the close asking with its three answers, by the keyboard, the focus on « Keep
    writing »; « Save the draft » making the document in the thread chosen, its head and text as said, its addresses
    kept as personal data and none in clear in the stored text; nothing kept anywhere after a discard and after a
    send;
  - SN5: an address the parser refuses, named and not sent; a name written with an address not sent; an address
    given twice sent once; 101 recipients refused; a subject with CR and LF, a body with lone CR and lone LF, as the
    server receives them; the headers received, these and no other; the greeting the account's domain, and no
    machine name in it nor in the id; a personal-data token copied from a document sent as its label, its value not;
  - SN6: a message to a known address with no personal data, sent by « Send » alone; one with two personal items of
    one kind, each named by its kind and the words where it stands, told apart; one to three new addresses, each
    named, one with a right-to-left override shown with marks; both, one dialog, the personal data first; « Back to
    the message » sends nothing and records nothing; a value the store holds as confirmed that no pattern finds, in
    the body and in the subject, opening the question and named as she wrote it; one held as suspected opening it; one
    she dismissed not opening it; a known value inside a longer word not opening it;
  - SN7: a reply's `To`, `Subject`, `In-Reply-To` and `References` as the server receives them, a `Reply-To` ignored,
    101 references cut to 100; « RE: » not doubled; a reply to her own sent message going to its « To », her own
    address left out whatever its case, « Cc » empty;
  - SN8: the message stored at once, sealed, in its conversation, counted; the provider's copy fetched after it,
    shown once, under the provider's copy's identity, with an addition made before it kept; the ledger's entries, a
    recipient tied to a contact and one recorded by its address; none on a failed send; on an unknown outcome,
    entries marked not confirmed; a known value no pattern finds, one entry per recipient under her record, confirmed
    or not as the outcome says; an entry the store refuses: the sentence, the message kept as sent, nothing sent
    twice;
  - SN9: a login refused, a recipient refused (and nothing given to the server for the others), the connection cut
    before the last answer: each sentence, the message still in the window, nothing stored as sent;
  - SN10: the assistant's tools hold none that writes a message; a Chat reply copied by each hand;
  - SN11: the walk as said.
  - What the window and the questions say is in the tree, not heard.

### Signal

**Status:** ◐ Partial — built behind the `signal` feature, never enabled in a shipped build
(code: `crates/sovereign-comms/src/channels/signal.rs`).

Connects as a **linked secondary device** (like Signal Desktop) through `presage` 0.7; the
Signal protocol keys live in presage's own store under the Sovereign directory. Excluded from
the mobile build: presage's message stream is not `Send`, which the channel trait requires; a
local-executor wrapper is needed first.

**Required before Signal ships** (after email): the at-rest handling of the Signal protocol
store is reviewed against the field-encryption model (ch. 07).

### WhatsApp

**Status:** ◐ Partial — types, send path and webhook payload parsing are built behind the
`whatsapp` feature; there is no webhook receiver and no shipped build enables it (code:
`crates/sovereign-comms/src/channels/whatsapp.rs`).

Uses Meta's **WhatsApp Cloud API** (requires a WhatsApp Business account and access token).
The Cloud API is push-based: messages would arrive at a webhook, which does not exist; polling
`sync` is a no-op.

**Required before WhatsApp ships:** webhook payloads are authenticated (HMAC signature check)
before they are parsed.

---

## Contact-centric inbox

**Status:** ◐ Partial — built on desktop (native shell) and mobile (Svelte), over whatever
messages the database holds; marking messages read exists on mobile only (code:
`crates/sovereign-shell/src/panels.rs`; `frontend/src/lib/components/InboxPanel.svelte`,
`ContactPanel.svelte`; `crates/sovereign-app/src/tauri_commands/contacts.rs`).

**The inbox is a list of people, not of channels.** Contacts are sorted by unread count; opening
a contact shows their addresses, one tab per conversation (one per channel), and the unified
message thread. On mobile, opening a contact marks its unread messages read; the shell has no
mark-read (ch. 12). The shell has a compose window wired to the dormant email send path; it does
not store the mail it sends (see *Email*).

Contacts, conversations and messages are graph nodes: a contact can be linked to documents
(`contactof`, ch. 03). The orchestrator reads them through its `search_messages` and
`list_contacts` tools (ch. 08); message content returned to the model is PII-redacted.

## Encryption at rest

**Status:** ✅ Built (code: `crates/sovereign-db/src/encrypted.rs`).

Under the field-encryption decorator (ch. 07), each with its own key database:

| Record | Encrypted fields |
|---|---|
| Message | body, subject, HTML body |
| Conversation | title |
| Contact | name, notes, addresses |

Plaintext values are blanked before the first insert, so no comms content reaches the store in
clear.

## PII integration

**Status:** ◐ Partial — the hooks are defined in `sovereign-comms` and implemented in the
Tauri backend crate (`sovereign-app`) behind the `comms` feature (the message and contact hooks
also need `encryption`), which the native shell does not link; no channel is constructed with
them yet (code: `crates/sovereign-comms/src/pii_hook.rs`, `crates/sovereign-app/src/pii_*_hook.rs`).

Three hooks keep `sovereign-comms` independent of the AI crate:

- `MessageIngestHook` — after a message is persisted, scan and tokenize its body.
- `ContactIngestHook` — on a new contact, record its addresses in the PII inventory (the
  addresses themselves stay as they are: they are the identifier) and tokenize its notes.
- `ShareIngestHook` — after an outbound message, write a share record per PII token and
  recipient, building the sharing ledger (ch. 09). Inbound messages do not fire it: receiving
  personal data is not a disclosure.

Wiring all three on every channel is part of the comms-release requirement above. For the shell to
use them, the implementations have to move out of `sovereign-app` into a crate the shell
links. Their documentation counts on a background PII sweep to catch what a failed hook
missed; nothing schedules that sweep yet (ch. 15, D4).

---

## Not built

**Status:** ○ Specified, not built.

- Comms enabled in any shipped build (the comms release: email; then Signal).
- Pre-send confirmation of personal data leaving through a message (ch. 09).
- Virtual numbers and email forwarding for others (v1.3 §Identity Firewall, future).
