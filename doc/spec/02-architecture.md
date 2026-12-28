# 02 — Architecture

The system as built: the crates and what each owns, the binaries they produce, the platforms
they run on, how the user interface reaches the backend, the sidecars, and the build features
that decide what actually ships.

*Consolidates:* specification v1.3 §System Architecture Overview and Open Question 2 (tech
stack); `CLAUDE.md` (workspace architecture, sovereign-app modules); `CONTRIBUTING.md`
(architecture overview, data flow, feature table); `README.md`; `RELEASE_NOTES_v0.0.3`–`v0.0.12`;
the project's archived plans for the native-UI migration (private; D1, D2, Phase 4).

---

## Layers

**Status:** ✅ Built — the layer stack below is what the code does (code: `crates/*`).

```
┌─────────────────────────────────────────────────────────────────────┐
│ USER INTERFACE                                                        │
│  native shell (desktop)          │  Tauri + Svelte (mobile UI;        │
│  vello / parley / winit / wgpu   │  desktop frozen)                   │
│  editor (sovereign-editor)       │                                    │
│  in-process calls                │  Tauri IPC (invoke / emit)         │
├─────────────────────────────────────────────────────────────────────┤
│ AI ORCHESTRATOR  (sovereign-ai)                                       │
│  router 3–4B (resident once loaded) · reasoning 7B (on demand)        │
│  intent classification · agent loop + tools · action gate · trust    │
│  injection fencing · session log · consolidation · reliability       │
├─────────────────────────────────────────────────────────────────────┤
│ SKILLS (sovereign-skills)     │ COMMS (sovereign-comms, dormant)     │
│ 24 core skills · WASM sandbox │ IMPORT (sovereign-import)            │
├─────────────────────────────────────────────────────────────────────┤
│ DOCUMENT SERVICE  (sovereign-docs · format v2: sovereign-docformat)  │
│  create · read · save · trash · restore · purge · trust · PII ingest │
├─────────────────────────────────────────────────────────────────────┤
│ LOCAL GRAPH  (sovereign-db)                                           │
│  embedded SurrealDB · EncryptedGraphDB field-encryption decorator     │
│  documents · threads · relationships · contacts · messages · commits │
├─────────────────────────────────────────────────────────────────────┤
│ KEYS & CRYPTO (sovereign-crypto)  │ SYNC & RECOVERY (sovereign-p2p)    │
│  key hierarchy · AEAD · Shamir    │  libp2p · pairing · sync · guardians│
└─────────────────────────────────────────────────────────────────────┘
        shared types, config, security primitives: sovereign-core
```

The orchestrator does not sit *between* the UI and the store on every path: for ordinary work
(open, edit, move, pin) the UI calls the backend directly, and it goes through the orchestrator
for language requests and AI-proposed actions. Document reads and writes — create, open, save,
move to a thread, trash, restore, purge — go through the document service (ch. 03, C-DOC), the
one door for documents; a few record-level settings, such as pinning, still go to the store
directly. Every AI-proposed write passes the action gate (ch. 08).

*Replaces v1.x:* "Local graph database (JSON)" and "skill registry with native processes" —
the graph is embedded SurrealDB; skills are compiled Rust plus a WASM Component Model sandbox
(ch. 11).

## Crates

**Status:** ✅ Built — 16 workspace members, about 181k lines of Rust including tests (the
crates' tracked `.rs` files, counted 2026-11-13).

| Crate | Role |
|---|---|
| `sovereign-core` | Shared types, config, interfaces (`OrchestratorEvent`), user profile, security primitives (`ActionLevel`, bubble state), network guard. |
| `sovereign-db` | Graph store on embedded SurrealDB — documents, threads, relationships, contacts, conversations, messages, commits, PII records. `EncryptedGraphDB` decorates the raw store with field-level encryption (ch. 07). |
| `sovereign-crypto` | Key hierarchy, XChaCha20-Poly1305, Argon2id, Shamir (Recovery Key, roster, seal, store), content signing (ch. 06, ch. 07). |
| `sovereign-ai` | Orchestrator: router and reasoning models via llama.cpp, intent classification, chat agent loop and tools, action gate, trust, injection fencing, PII handling, session log, consolidation, reliability, voice, sidecar clients (ch. 08). |
| `sovereign-skills` | Skill registry, the 24 core skills, the WASM sandbox (ch. 11). |
| `sovereign-p2p` | libp2p node: pairing, encrypted sync, peer review, guardian enrollment, access-recovery driver, guardian-side release gate (ch. 05, ch. 06). |
| `sovereign-comms` | Email (IMAP/SMTP), Signal, WhatsApp types — dormant since v0.0.9 (ch. 13). |
| `sovereign-import` | Stub-first bulk import engine and its CLI (ch. 03). |
| `sovereign-docs` | The document service (contract C-DOC, ch. 03): the one door for creating, reading, saving, deleting, restoring and purging documents, with encoding, commits, personal-data ingest, provenance and trust in one place. Used by the shell, the Tauri host, the orchestrator, bulk import, and sync and backup restore (`sovereign-p2p`). |
| `sovereign-docformat` | The stored document format v2 (C-ENC, ch. 03), with no I/O and no dependencies, so the editor can use it without storage crates. It holds the editor's model; the editor re-exports it, and the document service and the orchestrator read and write through it. |
| `sovereign-editor` | The document editor component (contract C-TEXT, ch. 12): edits one v2 document in memory, owns no storage and opens no connection; the host gives it a save function. Used by the native shell. |
| `sovereign-relay` | Deployable relay and seed node with a store-and-forward mailbox; sees only ciphertext and routing metadata (ch. 05). |
| `sovereign-guardian` | Guardian-side engine: holds friends' Recovery Key shares, answers heartbeats, approves recovery (ch. 06). |
| `sovereign-guardian-app` | The friend-side desktop application (Tauri) wrapping `sovereign-guardian` (ch. 06). |
| `sovereign-app` | Tauri host and developer CLI. Builds the `sovereign_app` library used by the mobile app, and the `sovereign-tauri` desktop binary (frozen, not shipped; kept for the developer CLI). |
| `sovereign-shell` | The native desktop UI. Builds the `sovereign` binary — the desktop application (ch. 12). |

Plus two Python sidecars outside the workspace (below), and the Svelte frontend in
`frontend/`.

*Replaces v1.x:* the 10-crate workspace with the Iced-based `sovereign-ui` and
`sovereign-canvas` crates. Both were retired in v0.0.3; the crates added since are
`sovereign-shell`, `sovereign-import`, `sovereign-relay`, `sovereign-guardian`,
`sovereign-guardian-app`, `sovereign-editor`, `sovereign-docformat`, `sovereign-docs`.

## Binaries and user interfaces

**Status:** ✅ Built — one shipped desktop binary (the native shell), one mobile app; the
Tauri desktop binary still builds but is frozen (code: `crates/sovereign-shell`,
`crates/sovereign-app`, `frontend/`).

| Artifact | Built from | UI stack | Platform | Role |
|---|---|---|---|---|
| `sovereign` | `sovereign-shell` | vello 0.9 + parley 0.10 + winit 0.30 + wgpu, own widget layer; `wry` child webview for the browser | Windows, Linux (desktop) | **The desktop UI.** UI only — no CLI. |
| `sovereign-tauri` | `sovereign-app` | Tauri 2 + Svelte 5 / SvelteKit 2 | Desktop | **Frozen 2026-10-09, not shipped** (see below). Still builds: it carries the developer CLI subcommands (no subcommand = launch the UI). |
| Android app | `sovereign-app` (`sovereign_app` cdylib) + `frontend/` | Tauri 2 mobile + Svelte (touch layout) | Android | **The mobile UI.** |
| `sovereign-guardian-app` | `sovereign-guardian-app` | Tauri desktop | Desktop | The guardian's application (ch. 06). |
| `sovereign-relay` | `sovereign-relay` | none (service) | Linux server | Public relay / seed node (ch. 05). |

The shell and the frozen Tauri desktop binary are separate executables over the same backend
crates (they were already separate crates when the shell was added). The desktop store
(RocksDB) is single-process exclusive, so two processes cannot open the same workspace at once.
Data directory: the shell opens `data/sovereign.db` under the user's Sovereign directory
(`~/.sovereign` unless `SOVEREIGN_DATA_DIR` is set); the Tauri host — and therefore the
developer CLI, including bulk import — resolves a relative `[database] path` against the same
directory, and the default config path is the same `data/sovereign.db`. With the default
configuration both write the same store; a non-default `[database] path` makes the CLI write
elsewhere. On Android the mobile entry point sets `SOVEREIGN_DATA_DIR` to the app's sandbox.

*Replaces v1.x:* "UI framework: Iced 0.14" — the Iced UI was retired in v0.0.3 (Svelte + Tauri
became the sole frontend), and the native shell became the default desktop UI in v0.0.8. The
reason for the native shell: remove the web engine as the entire UI layer and remove the IPC +
serialization boundary.

### The native shell calls the backend in-process

**Status:** ◐ Partial — in-process calls built (code: `crates/sovereign-shell/src/app.rs`); not
every orchestrator event is consumed yet.

The shell links the backend crates and calls them as functions: no `invoke()`, no JSON
marshalling, no IPC surface, no content-security policy. The orchestrator's
`OrchestratorEvent` channel, which the Tauri host forwards with `emit()`, is drained directly
by the shell's event loop. The shell installs encryption the same way the Tauri host does:
after login it opens the persona's store and wraps it in `EncryptedGraphDB`, and fails closed
if that cannot be done (ch. 07).

◐ The shell does not yet consume every orchestrator event. Dropped today: suggestions and
link suggestions, sync conflicts, bubble state, reliability results, thread merge and split,
skill results other than a summary, milestone events and recovery progress events, among
others. Sync conflicts are
a correctness matter, not a display one. The work is tracked in the backlog.

### Tauri on desktop is frozen (decision 2026-10-09)

**Status:** ✅ Decided (Céline, 2026-10-09) — the native shell is the only desktop UI.

- **`sovereign-tauri` is no longer shipped on desktop** and receives no new desktop features.
  This formalises the release practice: the v0.0.9 desktop assets were already the native shell
  only (`sovereign.exe` for Windows, `cargo build -p sovereign-shell` for Linux), plus the
  Android APK.
- **Tauri remains the host of the mobile app and of the guardian app.** The Svelte frontend
  therefore stays maintained, for mobile.
- **Desktop parity with Tauri is no longer a goal.** The shell is the reference for desktop
  behaviour; where the shell lacks something Tauri had, it is a gap in the shell, measured
  against this specification, not against the Tauri UI.
- Reason: two desktop UIs over the same backend kept diverging, and several divergences were
  defects (ch. 03 content encoding and delete semantics, a security fix present in one UI and
  missing in the other). The structural cause is that part of the behaviour lives in the host
  layers rather than in shared crates; moving it is open work (backlog), to be specified before
  it is done.
- ◐ **Consequence to settle:** the developer CLI — including bulk import (ch. 03), which has no
  UI yet — lives in the `sovereign-tauri` binary, which is not among the release assets either
  (v0.0.12 release notes: bulk import is built from source). A shipped import path (a CLI binary of its own, or the shell's import window)
  is open.

### The Tauri host

**Status:** ✅ Built (code: `crates/sovereign-app/src/`) — mobile and CLI; frozen on desktop.

`sovereign-app` exposes the backend to the Svelte frontend as Tauri commands
(`tauri_commands/`) and forwards orchestrator events (`tauri_events.rs`). The embedded browser
is a Tauri child webview (`browser.rs`). The same crate holds the setup path (store creation,
crypto initialisation, orchestrator wiring) and sample-data seeding.

## Platforms and storage engines

**Status:** ✅ Built (code: `crates/sovereign-db/src/surreal.rs`).

| Platform | UI | Persistent engine | Notes |
|---|---|---|---|
| Windows | native shell | RocksDB | Daily-driver target. |
| Linux | native shell | RocksDB | The `wry` webview uses the system WebKitGTK on Linux. |
| Android | Tauri mobile | SurrealKV | RocksDB has no clean Android cross-compile; SurrealKV is pure Rust. The `mobile` feature set has no voice, email, embedded browser or local AI: llama.cpp is not linked, and loading a model fails with "local AI is not available in this build" (K12, ch. 14). |
| iOS | — | — | ○ Feature set declared (`mobile`), not built or tested. |

When both engines are compiled in, RocksDB wins. With neither, the store falls back to
in-memory and logs a warning; no shipped build is configured that way.

◐ The Android build's recipe is `scripts/build-android.sh` (`--debug` or `--release`, Linux or
WSL2 only), with its prerequisites in `doc/RELEASE.md`, *Android — the APK*. The recipe fixes the
feature set: `mobile`, without the defaults. The published APKs, v0.0.12 included, are signed with
the SDK's debug key (release notes); a `--release` build comes out unsigned (the Gradle scaffold
declares no signing config) and must be signed with a release key held outside the repository.

## Network egress

**Status:** ○ Decided 2026-11-13 (Céline, P14; ch. 01), not built. Its first part comes in
v0.0.14, the email release, with mail. The other components move behind it later; that is not scheduled.

**One gate for all network egress, in the core.**
- Every outgoing request carries a persona, a purpose and a consent: mail, remote models, search
  and checks.
- The identity firewall lives at the gate.
- Nothing leaves by another path. This makes « no communication network of its own » (Appendix C
  §1.3) verifiable.

**As built:** each component opens its own connections.
- **The components:** the P2P node; the email engine, which is dormant; the embedded browser's
  webview; and the Tauri app's web fetch, on the frozen desktop.
- **The browser and the web fetch already check every navigation** through `net_guard` (a page's subresources do not pass through it): public addresses only,
  bounded DNS (code: `crates/sovereign-core/src/net_guard.rs`).
- **Models are not downloaded by the app.**
- **The Python sidecars are reached on loopback only.** That is not egress, and the gate leaves it out.

### The gate's first part, for mail — contract (LG)

**Status:** ◐ Partial: the gate is built in the mail library (code: `crates/sovereign-comms/src/gate/`, 2026-11-26),
and mail's engine reaches the network only through it; it is wired in no host yet. Not built until a host is: LG4's
dialog, the account form naming the authority it pins, the gate's lines written to the session log, and LG7's line in
the inbox. Specified, not yet built: the three lines below decided after the gate was read (a server's name in one
form, LG4; an authority kept while another account needs it, LG6; a refusal with the session closed, LG7). For
v0.0.14, with mail (ch. 13, C-COMMS). Decided by the project owner: one gate for all network egress (P14, 2026-11-13: « Oui, dès v0.0.13 », then moved with email to v0.0.14), the
providers' authorities pinned (2026-11-13: « L'autorité du fournisseur »), and read-only (« Aucune écriture au
serveur »). Its first part carries mail only; the other components move behind it in later releases, not scheduled.
Mail's engine is written behind it from its first line.

- **LG1 — Mail reaches the network only through the gate.** The mail engine opens no socket of its own: it asks the
  gate for a connection, and the gate opens it. A source scan holds that no code of the mail engine, nor of the
  crates it links for mail, opens a TCP or TLS connection outside the gate.
- **LG2 — Every request carries a persona, a purpose and a consent.**
  - **The persona** is the one whose account it is; a request under one persona never uses another's credential,
    cursor or consent.
  - **The purpose** is one of a closed list. In v0.0.14 it holds **fetch mail** only (listing folders, examining
    them, fetching headers, bodies and an attachment the person promotes).
  - **The consent** is the person's own act that allows it: the account added in the form allows fetching that
    account's mail from its configured server.

  A request missing any of the three is refused, and nothing leaves. **No request is made for a persona whose
  session is not open:** a persona switch ends that persona's connections, as it withdraws its questions (ch. 08,
  AT13).
- **LG3 — Sending is refused.** The gate refuses any request whose purpose is sending, and any connection to a
  submission port (25, 465, 587) whatever its stated purpose. So « read-only » is a property of the build, tested
  at the gate, and not only of an interface (C-COMMS CM1, CM23). **From v0.0.15** (ch. 13, C-SEND SN2, built
  2026-12-10, sending switched off): while a release switches sending on, a sending purpose passes to port 465 only, to a
  pinned submission server, with every check of LG4 and LG5; ports 25 and 587 stay refused for every purpose, and
  with sending switched off this line holds as written.
- **LG4 — TLS from the first byte; the provider's authority pinned, on top of normal validation; the credential
  last.**
  - **Implicit TLS only** (IMAP on port 993): no plain connection, and no upgrade of a plain one in place.
  - **Normal validation first:** the server's certificate chain is checked against the system's trusted roots and
    the server's name.
  - **Then the pin, as a second validation** whose only trust anchors are the roots pinned for that provider, so
    that the answer does not depend on the path a library builds through a cross-sign.
  - **The credential leaves last,** only after both validations pass. The pin is the provider's
    certificate authority, as a **set of its roots**, never an intermediate, which rotates, and never a single root.
    Each authority adds a root generation every few years.
  - **Read from the live chains on 2026-11-26:**
    - Gmail's `imap.gmail.com` is issued by Google Trust Services (intermediate WE2, root GTS Root R4,
      cross-signed by GlobalSign Root CA);
    - Fastmail's `imap.fastmail.com` by Let's Encrypt (intermediate YR1, root ISRG Root YR, cross-signed by ISRG
      Root X1).

    The pinned sets are their authorities' published roots: the five roots Google Trust Services operates (GTS Root
    R1 to R4, and GlobalSign R4), and the Internet Security Research Group's roots. They are read again from each
    authority's own list when the gate is built (for Google, `pki.goog/roots.pem`, whose entries name their operating
    authority), never from a browser's bundle: on 2026-11-26 Google's list held GTS Root R2 and Mozilla's bundle did
    not. A chain to a root that normal validation does not know still fails the first validation.
  - **Each pinned root is held by its SHA-256 fingerprint,** so that a root swapped for another of the same name
    fails, and anyone can compare it with the authority's own list. Read on 2026-11-26 from each authority's list
    (`pki.goog/roots.pem`; `letsencrypt.org/certificates`), and compared once with the Mozilla bundle already in
    the build where it holds the root:

    | Root | SHA-256 | Also in the Mozilla bundle |
    |---|---|---|
    | GTS Root R1 | `D947432ABDE7B7FA90FC2E6B59101B1280E0E1C7E4E40FA3C6887FFF57A7F4CF` | yes, the same |
    | GTS Root R2 | `8D25CD97229DBF70356BDA4EB3CC734031E24CF00FAFCFD32DC76EB5841C7EA8` | no: Google's list alone |
    | GTS Root R3 | `34D8A73EE208D9BCDB0D956520934B4E40E69482596E8B6F73C8426B010A6F48` | yes, the same |
    | GTS Root R4 | `349DFA4058C5E263123B398AE795573C4E1313C83FE68F93556CD5E8031B3C7D` | yes, the same |
    | GlobalSign R4 (ECC Root CA - R4) | `B085D70B964F191A73E4AF0D54AE7A0E07AAFDAF9B71DD0862138AB7325A24A2` | yes, the same |
    | ISRG Root X1 | `96BCEC06264976F37460779ACF28C5A7CFE8A3C0AAE11A8FFCEE05C0BDDF08C6` | yes, the same |
    | ISRG Root X2 | `69729B8E15A86EFC177A57AFB7171DFC64ADD28C2FCA8CF1507E34453CCB1470` | yes, the same |
    | ISRG Root YR | `E57B7E6F150C419102E8D5C055729FF967B9D1A829BF00CEC89CA604EBF4A86F` | no: Let's Encrypt's list alone |
    | ISRG Root YE | `E14FFCAD5B0025731006CAA43A121A22D8E9700F4FB9CF852F02A708AA5D5666` | no: Let's Encrypt's list alone |

    A root added to an authority's list is added here by its fingerprint, with the date it was read.
  - **A server's name is read in one form:** in lower case, without a final dot. That one form is matched against the
    list of providers, the consents and the authorities kept, and given to TLS, so that `IMAP.Gmail.com.` meets
    Gmail's pinned set and is not pinned anew as another provider. Decision made by Claude Fable 5.2 (2026-11-26),
    based on principles set by the project owner (2026-11-14).
  - **A chain that ends outside the pinned set** blocks the connection. The person is told, in a dialog of the kind
    of SQ1 (ch. 12), which server, which authority it presented, and which was expected. She can accept the new
    authority for that provider, a consent kept under her persona (LG6), or refuse. Nothing is fetched until she
    answers.
  - **An account on another provider** is pinned at its first connection to the authority its chain presents, after
    that connection passes normal validation. The account's form names, in words, the authority it pins, and adding
    the account is her consent. Nothing of the credential leaves before both checks. Decision made by Claude Fable
    5.2 (2026-11-26), based on principles set by the project owner (2026-11-14).
- **LG5 — Public addresses only, and every wait bounded.** As `net_guard` already holds for the browser, a mail
  server's name that resolves to a private, loopback or link-local address is refused; the account form says so (a
  mail server on her own network is not reached in v0.0.14). Name resolution, the connection and each read have a
  time bound, so a server that stops answering holds no window and no fetch.
- **LG6 — What the gate keeps names its persona.** The consents (an account's, an accepted authority's) are kept under
  the persona that gave them, encrypted, with their date, and deleted with the persona or the account. They are
  among the stores the release gate walks (C-COMMS CM22).
  - **An authority kept for a server is deleted with an account only when no other account of that persona is on that
    server**, a server being its name in LG4's one form, whatever its port. Otherwise the account that remains would meet a first connection again, and pin whatever is presented,
    without a word. Decision made by Claude Fable 5.2 (2026-11-26), based on principles set by the project owner
    (2026-11-14).
- **LG7 — The gate keeps an account of what left.** Each request it lets through, and each it refuses, is written to
  the session log (ch. 08, *Session log*) with its persona, purpose, server and outcome, and never its content or a
  credential. A request is written in its own persona's log, never in another's. **A request with no persona** is
  refused (LG2) and belongs to no persona's log: it is written to no session log, and counted by the gate where a
  test can read it, since a line naming its server in a log another persona can read would tell that persona of an
  account. **A request refused while its persona's session is not open**, whatever the reason it is refused for, is
  held the same way, since no log of that persona is there to hold it: written to no session log, and counted by the
  gate, apart from the requests with no persona. Decision made by Claude Fable 5.2
  (2026-11-26), based on principles set by the project owner (2026-11-14). **In the shell the persona's session log
  is opened at the unlock,** with its key, and has its one writer from then; each line of the gate is written as it
  comes, whether or not she uses the assistant, and the assistant, when it is built, writes through that same writer.
  So the fetch at the unlock (C-COMMS CM27) is in her log even in a session where she never opens the chat. Decision
  made by Claude Fable 5.2 (2026-11-28), based on principles set by the project owner (2026-11-14). A refusal is also said in the inbox where
  it stops a fetch: which account, and why.

**What a screen reader and the keyboard reach:** LG4's dialog, named by its title, its description as its value, its
buttons « Refuse » and « Trust {authority} for {server} » (C-COMMS CM26, so that the button itself says what is
trusted and for which server), the focus starting on « Refuse » (SQ3), its keys. It is « in the
tree, not heard » until someone hears it.

**Its tests:**
- LG1 by behaviour: with the gate refusing everything, a local listener standing in for the server sees no
  connection from a full sync; and a source scan of the mail engine;
- requests without a persona, a purpose or a consent, refused, and nothing on the wire (LG2);
- a sending purpose and a submission port, refused (LG3);
- chains that end in and out of a pinned set, at a local TLS server with test roots; a plain port refused; no
  credential on the wire before both validations; the shipped sets equal to LG4's table, root by root, by
  fingerprint (LG4); a listed provider's name with a final dot, or in capitals, meets the same pinned set (LG4);
- private and loopback addresses, a slow name server, a server that stops answering mid-read (LG5);
- a persona switch, which ends that persona's connections (LG2);
- the consents' store read by another persona: nothing (LG6); two accounts of one persona on one server, one deleted,
  and the other still meets the authority kept (LG6);
- the log's lines, without content or credential (LG7); a request with no persona, and one whose session is closed,
  each written to no log and counted apart (LG7).

## Data flow of a request

**Status:** ✅ Built (code: `crates/sovereign-ai/src/orchestrator.rs`).

1. The user types in the chat (or speaks, where voice is enabled), or submits a query from
   the mobile Search panel.
2. The UI calls the orchestrator — in-process in the shell, through a Tauri command on mobile.
   Chat (`handle_chat`) and a submitted search (`handle_query`) share one path: chat delegates
   to `handle_query`.
   In the native shell only chat goes through the orchestrator; its Search window filters
   document titles locally. On mobile, typing in Search queries the store directly; submitting
   the query sends it to the orchestrator.
3. The intent classifier (router model, heuristic parser first) picks an intent; the action
   gate checks its level; the action is executed or proposed for confirmation.
4. Chat intents run the agent loop: build prompt → generate → parse tool calls → execute →
   feed back, up to five rounds.
5. Results come back as `OrchestratorEvent`s and update the UI.
6. When the user is idle, background consolidation proposes links between documents (ch. 03).
   ◐ Not in the native shell, which does not run consolidation.

Details: ch. 08.

## Sidecars

**Status:** ◐ Partial — both exist and are optional; neither is started by the application,
and no shipped build can reach them.

| Sidecar | Language / stack | Default endpoint | Purpose |
|---|---|---|---|
| `jiminy-bridge` | Python, FastAPI | `127.0.0.1:9100` | Bridge to a Reachy Mini robot (simulated or real): maps orchestrator events to head pose, antennas, emotions and speech; speech-to-text listening and text-to-speech. |
| `jiminy-vision` | Python, own virtual environment (torch, MediaPipe, SmolVLM2) | `127.0.0.1:9101` | Always-on gesture detection and an opt-in, time-windowed scene description fed to the orchestrator as context. |

Both run as separate local processes with their own dependencies, so heavy ML stacks stay out
of the Rust binaries. Requests to them carry a shared bearer token when one is configured, and
the bridge rejects browser-originated requests. They are reached only through the Tauri
host's `jiminy` and `vision` features, which are in no shipped build: the Tauri desktop binary
is frozen, the `mobile` feature set does not include them, and the native shell has no sidecar
client. If a sidecar is unreachable the client logs once and degrades silently to "not
present".

## Build features — what ships

**Status:** ✅ Built (code: `crates/sovereign-app/Cargo.toml`, `crates/sovereign-shell/Cargo.toml`,
`_release_build.bat`).

### Tauri host (`sovereign-app`)

**Status:** ✅ Built (code: `crates/sovereign-app/Cargo.toml`).

| Feature | Default | Effect |
|---|---|---|
| `encryption` | on | Field-level encryption, key store, auth (ch. 07). |
| `encrypted-log` | on | Session log sealed at rest (ch. 08). |
| `rocksdb` | on | Desktop persistent engine. |
| `llama` | on | Local inference through llama.cpp. Left out of `mobile` (K12, ch. 14). |
| `surrealkv` | off | Mobile persistent engine. |
| `cuda` | off | GPU inference through llama.cpp's CUDA backend (turns `llama` on). |
| `p2p` | off | libp2p node: pairing, sync, recovery (ch. 05, ch. 06). |
| `comms` / `comms-email` / `comms-signal` / `comms-whatsapp` | off | Communication channels (ch. 13); `comms` links the crate, and each channel feature turns it on. |
| `web-browse` | off | Web fetch, readability extraction and reliability assessment for the embedded browser (ch. 10). |
| `wasm-plugins` | off | WASM skill sandbox (ch. 11). |
| `voice-stt` / `wake-word` | off | Whisper speech-to-text; Rustpotter wake word (ch. 08). |
| `jiminy` / `vision` | off | Sidecar clients (above). |
| `haptics` | off | Mobile haptics plugin. |
| `mobile` | off | `encrypted-log`, `encryption`, `haptics`, `surrealkv`, `p2p` — the Android feature set. |

`sovereign-ai` defaults to `cuda`, but every workspace member pulls it with
`default-features = false`, so a build is CPU-only unless `cuda` is named.

**Feature set in `_release_build.bat`:** `cuda,p2p,comms-email,web-browse`, plus the
defaults. That script builds the Tauri desktop binary, which is frozen and not shipped; it is
stale as a release recipe. A `cuda` executable needs the three CUDA runtime DLLs
beside it, or on `PATH`; only an NVIDIA driver is required on the user's machine.

### Native shell (`sovereign-shell`)

**Status:** ◐ Partial — CPU-only, email read-only (reading on since v0.0.14, sending compiled off), no
voice/vision/GPU (code:
`crates/sovereign-shell/Cargo.toml`, `src/comms.rs`).

The shell's only feature of its own is `dev-switches` (below), off by default and never in a
shipped build. It always builds with RocksDB, field encryption, the encrypted session log, local
inference (llama.cpp), the p2p node, the 24 core skills, the editor, the `wry` browser and the
email engine compiled in. It is **CPU-only** (no `cuda`), so `sovereign.exe` ships as a single
executable with no CUDA runtime.

- **Email is compiled in but switched off** (since v0.0.9) by a constant in the shell's comms
  module; Settings → Comms reads "not in this release". The Tauri host never constructs an
  email channel, so a Tauri build with `comms-email` keeps email dormant too.
- ◐ Voice, vision, the sidecars, WASM plugins and GPU inference are not available in the
  shell; they are open work (backlog), not exclusions. Until the shell gains a `cuda` build,
  the desktop UI runs both models on the CPU, which is the main gap between what ships and the
  hardware target of ch. 14.

The release assets, as the v0.0.12 release notes list them: `sovereign.exe` (native shell,
Windows, CPU-only), `sovereign-linux-x86_64` (native shell), `sovereign-v0.0.12.apk`
(debug-signed), `SHA256SUMS`. No Tauri desktop build and no CUDA build is shipped.

## Developer and verification hooks

**Status:** ✅ Built — headless render (code: `crates/sovereign-shell/src/main.rs`,
`app.rs`); development switches compiled only into debug builds or with the `dev-switches`
feature.

The shell renders one frame headlessly to a PNG (`SHELL_SHOT`), with switches to open a given
window, wizard step or menu, so every screen can be checked without a desktop session; the
embedded webview is outside that render. The switches exist only in debug builds or with
`--features dev-switches`; a release build ignores them (code: `crates/sovereign-shell/src/dev.rs`).

Requirement: development switches are not available in release builds. ✅ Built (lot 0).
