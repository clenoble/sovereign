//! P2P multi-device sync for the native shell — Batch 6c.
//!
//! A focused port of `sovereign-app`'s `sync_startup.rs`. The shell runs the
//! identical `sovereign-p2p` stack the Tauri app + the mobile app use, so the
//! pairing protocol, the per-pair sealing keys, and the on-wire envelope format
//! are byte-compatible across all three UIs. The only difference is how the
//! pairing OFFER is transferred (Phase 2): the shell can render the same QR the
//! mobile app scans, and accepts a pasted offer code + PIN.
//!
//! What this module does on login (when P2P is enabled):
//! 1. Derive the libp2p keypair from the per-device identity key (the DeviceKey)
//!    — the same keypair that signs every outgoing row envelope (P1.3), so a
//!    receiver can verify authorship against our PeerId (P2P-001).
//! 2. Load (or create) the encrypted `PairingManager`
//!    (`crypto/paired_devices.json`), populate any missing per-pair sealing keys
//!    (P1.4, deterministic from the shared AccountKey), and persist.
//! 3. Build a [`SyncService`] over the live DB, sealed under the AccountKey's
//!    transport key (P2P-002).
//! 4. Spawn the [`SovereignNode`] swarm (mDNS + QUIC) + an event translator that
//!    auto-triggers sync on discovery, collects listen addresses, persists
//!    pairing completions, and forwards every `P2pEvent` to the orchestrator
//!    event channel the shell already drains.
//!
//! Backup hosting (Phase 3) is not wired here yet — the node is started with
//! `backup_host: None`.

use std::sync::Arc;

use sovereign_core::interfaces::OrchestratorEvent;
use sovereign_crypto::account_key::AccountKey;
use sovereign_crypto::device_key::DeviceKey;
use sovereign_db::traits::GraphDB;
use sovereign_p2p::pairing::{PairedDevice, PairingManager};
use sovereign_p2p::pairing_offer::derive_handshake_key;
use sovereign_p2p::supervision::{NodeEnd, NodeSupervisor};
use sovereign_p2p::{
    ActiveGuardianOffer, ActivePairingOffer, P2pCommand, P2pConfig, P2pEvent, PairKeyMap,
    PairingOffer, SovereignNode, SyncService,
};
use tokio::sync::mpsc;

/// Pairing-offer validity window. Deliberately longer than the app's 120 s
/// default: the real flow (scan a QR or Copy code → switch device/window →
/// paste → type the code → set a password) easily runs past 2 minutes,
/// especially over RDP. Safe to extend — the offer carries no secret (the PIN
/// is proven online and attempt-capped), so the window only bounds the
/// handshake's availability, not the secret's exposure.
const OFFER_TTL_SECS: i64 = 600;

/// A freshly-armed pairing offer to show on the existing device: the encoded
/// offer payload (rendered as a QR) + the out-of-band PIN. The offer expires
/// after OFFER_TTL_SECONDS (surfaced as a static note in the modal).
pub(crate) struct PairingOfferOut {
    /// base64url `PairingOffer` — identical to the app's `qr_payload_b64`, so a
    /// mobile device scanning the QR (or a peer decoding the code) interops.
    pub(crate) code: String,
    /// Single-use pairing code (10-char, grouped XXXXX-XXXXX), proven online
    /// during the handshake (CRYPTO-003 pt2).
    pub(crate) pin: String,
}

/// C-SUP SU5: how long an asked end waits for the node to end on Shutdown
/// before it aborts it. The node handles Shutdown between two handlers, and a
/// handler is short (milliseconds; a sync round's apply of one state), so ten
/// seconds is far beyond a node that works, and an abort only meets a node
/// that is stuck.
const NODE_STOP_GRACE: std::time::Duration = std::time::Duration::from_secs(10);

/// Channel buffer for P2P commands (mDNS bursts queue many StartSync requests).
const COMMAND_BUFFER: usize = 64;
/// Channel buffer for P2P events flowing into the translator.
const EVENT_BUFFER: usize = 256;

/// Live handle to the running P2P node, held by the App. Dropping it does NOT
/// stop the node (the swarm + translator are tasks on the runtime; the node's
/// is supervised, C-SUP, and `stop_node` ends it);
/// it's the App's control surface for the Devices & Sync window.
pub(crate) struct P2pHandle {
    pub(crate) command_tx: mpsc::Sender<P2pCommand>,
    /// Our verifiable libp2p PeerId (sync authorship identity, P2P-001).
    pub(crate) local_peer_id: String,
    /// Concrete swarm listen addresses (dial hints for a pairing offer),
    /// seeded with the first `listen()` addr and grown by the translator.
    pub(crate) listen_addrs: Arc<std::sync::RwLock<Vec<String>>>,
    /// The encrypted paired-device store, shared with the translator so a
    /// pairing completion persists without a restart.
    pub(crate) pairing_manager: Arc<tokio::sync::RwLock<PairingManager>>,
    /// AccountKey — sealed into the armed offer (`arm_pairing_offer`) so the new
    /// device receives it over the live handshake (the AccountKey never travels
    /// in the QR, CRYPTO-003 pt2).
    pub(crate) account_key: Arc<AccountKey>,
    /// DeviceKey-derived key that encrypts the paired-device store at rest.
    pub(crate) store_key: [u8; 32],
    /// This device's human-readable name (shown to peers, and in the offer).
    pub(crate) device_name: String,
    /// C-SUP: the node's supervisor (SU1), and where it reports an end the
    /// session did not ask for. `None` for a handle with no node behind it.
    supervision: Option<(NodeSupervisor, std::sync::mpsc::Receiver<NodeEnd>)>,
    /// Ch. 05: the devices whose change the row sync refused for its counter, for the App to say.
    pub(crate) refused: Arc<std::sync::Mutex<Vec<String>>>,
}

/// Ch. 05 (v2.0.218): the row sync's refusal, handed to the App (it is said once per device).
struct RefusedToApp(Arc<std::sync::Mutex<Vec<String>>>);

impl sovereign_p2p::RowsRefused for RefusedToApp {
    fn rows_refused(&self, device: &str) {
        self.0.lock().unwrap_or_else(|e| e.into_inner()).push(device.to_string());
    }
}

impl P2pHandle {
    /// C-SUP SU1: how the node ended, once, if it ended without the session
    /// asking for it (reported by its supervisor).
    pub(crate) fn node_end(&self) -> Option<NodeEnd> {
        self.supervision.as_ref().and_then(|(_, rx)| rx.try_recv().ok())
    }

    /// C-SUP SU5: an end the session asked for (the application's exit): the
    /// node ends, and nothing is said. The end is recorded first, then the
    /// node is sent Shutdown, which it handles between two handlers; it is
    /// aborted only if it has not ended within [`NODE_STOP_GRACE`].
    pub(crate) fn stop_node(self, rt: &tokio::runtime::Runtime) {
        let Some((supervisor, _)) = self.supervision else { return };
        let stopping = supervisor.stop();
        let command_tx = self.command_tx;
        rt.block_on(async move {
            let _ = command_tx.send(P2pCommand::Shutdown).await;
            drop(command_tx);
            stopping.await;
        });
    }

    /// Snapshot of paired devices for the Devices window: (peer_id, name).
    pub(crate) fn paired_devices(&self, rt: &tokio::runtime::Runtime) -> Vec<(String, String)> {
        rt.block_on(async {
            self.pairing_manager
                .read()
                .await
                .list_devices()
                .iter()
                .map(|d| (d.peer_id.clone(), d.device_name.clone()))
                .collect()
        })
    }

    /// v0.0.12 item 19, N5: renames paired device `peer_id` **on this device
    /// only** — its stored name in this device's paired list becomes `name`,
    /// and the list is saved. Nothing is sent: the name travels only at
    /// pairing (N4). Whether the device was in the list.
    pub(crate) fn rename_paired(&self, rt: &tokio::runtime::Runtime, peer_id: &str, name: &str) -> Result<bool, String> {
        rt.block_on(async {
            let mut guard = self.pairing_manager.write().await;
            let Some(mut device) = guard.get_device(peer_id).cloned() else { return Ok(false) };
            device.device_name = name.to_string();
            guard.add_device(device);
            guard.save(&self.store_key).map_err(|e| format!("save the paired devices: {e}"))?;
            Ok(true)
        })
    }

    /// A handle with no node behind it, for tests: this node's peer id
    /// `local_peer_id`, the name it was started with `device_name`, no
    /// listen address, a generated account key, the paired-device store
    /// `paired` (saved under `store_key` when it changes); every command it
    /// sends goes to the returned receiver (capacity [`COMMAND_BUFFER`]).
    #[cfg(test)]
    pub(crate) fn fake(
        local_peer_id: &str,
        device_name: &str,
        paired: PairingManager,
        store_key: [u8; 32],
    ) -> (P2pHandle, mpsc::Receiver<P2pCommand>) {
        let (command_tx, command_rx) = mpsc::channel(COMMAND_BUFFER);
        let mk = sovereign_crypto::master_key::MasterKey::generate();
        let account_key = AccountKey::derive(&mk).expect("an account key from a generated master key");
        (
            P2pHandle {
                command_tx,
                local_peer_id: local_peer_id.to_string(),
                listen_addrs: Arc::new(std::sync::RwLock::new(Vec::new())),
                pairing_manager: Arc::new(tokio::sync::RwLock::new(paired)),
                account_key: Arc::new(account_key),
                store_key,
                device_name: device_name.to_string(),
                supervision: None,
                refused: Arc::new(std::sync::Mutex::new(Vec::new())),
            },
            command_rx,
        )
    }

    /// For tests: runs this handle's event translator on `rt`, as a started
    /// node's events are translated (persisting a pairing, then telling the app),
    /// over this handle's paired-device store, account key and command channel,
    /// and sending what it makes to `orch_tx`. Returns the sender a test feeds
    /// the node's events into. For the C3 tests, by their author.
    #[cfg(test)]
    pub(crate) fn translate_events_for_test(
        &self,
        rt: &tokio::runtime::Runtime,
        orch_tx: std::sync::mpsc::Sender<OrchestratorEvent>,
    ) -> mpsc::Sender<P2pEvent> {
        let (event_tx, event_rx) = mpsc::channel::<P2pEvent>(EVENT_BUFFER);
        // The context `start_p2p_node` builds, over this handle's own parts.
        // No persona (no guardian queue) and no document service (no sweep).
        let ctx = TranslatorCtx {
            command_tx: self.command_tx.clone(),
            orch_tx,
            pairing_manager: self.pairing_manager.clone(),
            listen_addrs: self.listen_addrs.clone(),
            account_key: self.account_key.clone(),
            store_key: self.store_key,
            local_peer_id: self.local_peer_id.clone(),
            persona: None,
            sweep_docs: None,
        };
        rt.spawn(async move {
            spawn_event_translator(event_rx, ctx).await;
        });
        event_tx
    }

    /// A handle whose node is a test's own future, supervised as a real node
    /// is (C-SUP, with the same stop grace): `node` receives the commands the
    /// handle sends, so `stop_node` sends it Shutdown and waits for it to end,
    /// as it waits for a real node. Otherwise as [`P2pHandle::fake`], with an
    /// empty paired list that is never saved. For the C6 tests, by their
    /// author; the implementer does not edit it.
    #[cfg(test)]
    pub(crate) fn fake_supervised<F, Fut>(rt: &tokio::runtime::Runtime, node: F) -> P2pHandle
    where
        F: FnOnce(mpsc::Receiver<P2pCommand>) -> Fut,
        Fut: std::future::Future<Output = Result<(), String>> + Send + 'static,
    {
        let dir = std::env::temp_dir().join("sov-c6-unused-paired-store");
        let (mut handle, command_rx) =
            P2pHandle::fake("12D3KooWC6TestNode", "C6 test node", PairingManager::new(dir.join("paired.json")), [6u8; 32]);
        let (stop_tx, stop_rx) = std::sync::mpsc::channel::<NodeEnd>();
        let supervisor = NodeSupervisor::spawn(rt.handle(), node(command_rx), move |end| {
            let _ = stop_tx.send(end);
        })
        .with_stop_grace(NODE_STOP_GRACE);
        handle.supervision = Some((supervisor, stop_rx));
        handle
    }

    /// Why the paired list could not be read, when it could not (C-AREA AR3):
    /// it is kept as it is, nothing is saved over it, and no pairing is armed.
    pub(crate) fn paired_unreadable(&self, rt: &tokio::runtime::Runtime) -> Option<String> {
        rt.block_on(async { self.pairing_manager.read().await.unreadable().map(str::to_string) })
    }

    /// Current listen addresses (for display / pairing-offer dial hints).
    pub(crate) fn listen_addrs(&self) -> Vec<String> {
        self.listen_addrs.read().map(|a| a.clone()).unwrap_or_default()
    }

    /// Right after pairing, direct-dial the just-paired peer at the offer's
    /// address hints and kick the first sync — independent of mDNS discovery
    /// (the initial sync previously waited for an mDNS `PeerDiscovered`, which
    /// never fires when mDNS is unavailable / on the wrong interface). The
    /// `StartSync` is delayed + retried so the QUIC/Noise connection is up
    /// before the manifest request goes out; a too-early try just fails and the
    /// node removes its session (see `decrement_pending`), so the retry isn't
    /// deduped away.
    pub(crate) fn pair_sync(&self, rt: &tokio::runtime::Runtime, peer_id: String, addrs: Vec<String>) {
        let command_tx = self.command_tx.clone();
        rt.spawn(async move {
            // Dial each hint, appending /p2p/<peer> so the Noise handshake
            // authenticates the responder against the paired identity.
            for a in &addrs {
                let full = if a.contains("/p2p/") { a.clone() } else { format!("{a}/p2p/{peer_id}") };
                let _ = command_tx.send(P2pCommand::Dial { address: full }).await;
            }
            // Two attempts (≈3s, ≈10s) to cover a slow handshake. The node
            // dedupes an in-flight session, so a redundant second trigger is a
            // no-op once the first is running.
            for gap in [3u64, 7] {
                tokio::time::sleep(std::time::Duration::from_secs(gap)).await;
                if command_tx.send(P2pCommand::StartSync { peer_id: peer_id.clone() }).await.is_err() {
                    break; // node shut down
                }
            }
        });
    }

    /// Fire `StartSync` for every paired peer. Returns how many were queued.
    pub(crate) fn sync_now(&self, rt: &tokio::runtime::Runtime) -> u32 {
        rt.block_on(async {
            let guard = self.pairing_manager.read().await;
            let mut fired = 0u32;
            for device in guard.list_devices() {
                if self
                    .command_tx
                    .try_send(P2pCommand::StartSync {
                        peer_id: device.peer_id.clone(),
                    })
                    .is_ok()
                {
                    fired += 1;
                }
            }
            fired
        })
    }

    /// Forget a paired device: drop it from the store (losing its sealing key
    /// together with its allow-list entry), persist, and re-push the trimmed
    /// allow-list + key map to the node so it fails closed for that peer
    /// without a restart.
    pub(crate) fn forget(&self, rt: &tokio::runtime::Runtime, peer_id: &str) {
        rt.block_on(async {
            let (peer_ids, keys) = {
                let mut guard = self.pairing_manager.write().await;
                guard.remove_device(peer_id);
                if let Err(e) = guard.save(&self.store_key) {
                    eprintln!("failed to persist paired_devices.json after forget: {e}");
                }
                (
                    guard
                        .list_devices()
                        .iter()
                        .map(|d| d.peer_id.clone())
                        .collect::<Vec<String>>(),
                    guard.pair_key_map(),
                )
            };
            let _ = self
                .command_tx
                .send(P2pCommand::UpdatePairedPeers { peer_ids })
                .await;
            let _ = self
                .command_tx
                .send(P2pCommand::UpdatePairKeys {
                    keys: PairKeyMap(keys),
                })
                .await;
        });
    }

    /// Arm a fresh pairing offer (existing-device side). Builds a plaintext
    /// `PairingOffer` (this device's PeerId + name + listen addrs), generates a
    /// single-use code, derives the Argon2id handshake key, and arms the node via
    /// `SetPairingOffer` so it completes the handshake when a new device proves
    /// the PIN online — at which point the node hands over the salt + AccountKey
    /// (sealed under the handshake key, never in the QR) and emits
    /// `PairingCompleted` (persisted by the event translator). Returns the
    /// encoded offer + PIN to display.
    pub(crate) fn arm_pairing_offer(
        &self,
        rt: &tokio::runtime::Runtime,
    ) -> Result<PairingOfferOut, String> {
        rt.block_on(async {
            // C-AREA AR3: over a list that could not be read, a pairing would
            // have to replace it; it is kept as it is.
            if let Some(why) = self.pairing_manager.read().await.unreadable() {
                return Err(format!(
                    "your paired devices could not be read ({why}); the list is kept as it is, and a new pairing would replace it"
                ));
            }
            // The MasterKey salt is released to the new device over the
            // handshake (it used to travel in the QR).
            let salt = std::fs::read(crate::crypto::crypto_dir().join("salt"))
                .map_err(|e| format!("read salt: {e}"))?;
            // Filter loopback/unspecified dial hints — a remote joiner can't
            // reach them and a 127.0.0.1 hint makes it dial itself. Same one
            // predicate the app offer paths use (sovereign_p2p).
            let addrs = self
                .listen_addrs()
                .into_iter()
                .filter(|a| sovereign_p2p::is_routable_listen_addr(a))
                .collect::<Vec<_>>();
            let offer = PairingOffer::new(
                self.local_peer_id.clone(),
                self.device_name.clone(),
                addrs,
                OFFER_TTL_SECS,
            );
            // High-entropy single-use code (50 bits, grouped XXXXX-XXXXX). Both
            // ends derive the handshake key from it; it's proven over the live
            // connection and never travels in the QR (CRYPTO-003 pt2). Mobile must
            // be on this same protocol to interop.
            let pin = sovereign_crypto::pair_payload::generate_pairing_code();

            // Argon2id stretch (~0.5 s) — off the async worker.
            let offer_for_kdf = offer.clone();
            let pin_for_kdf = pin.clone();
            let handshake_key =
                tokio::task::spawn_blocking(move || stretch_pairing_key(&pin_for_kdf, &offer_for_kdf))
                    .await
                    .map_err(|e| format!("kdf task: {e}"))??;

            self.command_tx
                .send(P2pCommand::SetPairingOffer {
                    offer: Box::new(ActivePairingOffer::new(
                        offer.offer_id.clone(),
                        handshake_key,
                        offer.expires_at,
                        salt,
                        *self.account_key.as_bytes(),
                        self.device_name.clone(),
                    )),
                })
                .await
                .map_err(|e| format!("arm pairing offer: {e}"))?;

            Ok(PairingOfferOut {
                code: offer.encode().map_err(|e| format!("encode offer: {e}"))?,
                pin,
            })
        })
    }
}

/// The pairing handshake key of `offer` under `code`: the Argon2id stretch
/// (~0.5 s), as `derive_handshake_key` computes it. **The real offer
/// ([`P2pHandle::arm_pairing_offer`]) and the duress session's decoy
/// ([`decoy_pairing_offer`]) both go through this one function,** so the two
/// screens take as long by construction, not by a measured delay (C-AREA AR4,
/// « the same decoy »; SIDECHANNEL-001's rule; from-fable-2nde-position/0037
/// §2). Each call counts in `pairing_key_stretches` (tests).
///
/// Signature by the C-AREA test author (`l1c-tests-v7`); its body is the
/// implementer's.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn stretch_pairing_key(code: &str, offer: &PairingOffer) -> Result<[u8; 32], String> {
    #[cfg(test)]
    PAIRING_KEY_STRETCHES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    derive_handshake_key(code, offer).map_err(|e| format!("derive_handshake_key: {e}"))
}

/// The runs of [`stretch_pairing_key`] in this process (tests only).
#[cfg(test)]
static PAIRING_KEY_STRETCHES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// How many times this process has run [`stretch_pairing_key`] (tests only):
/// the C-AREA walk reads it around the real offer and around the decoy.
///
/// Signature by the C-AREA test author (`l1c-tests-v7`); its body is the
/// implementer's.
#[cfg(test)]
pub(crate) fn pairing_key_stretches() -> usize {
    PAIRING_KEY_STRETCHES.load(std::sync::atomic::Ordering::SeqCst)
}

/// The pairing screen of a duress session (C-AREA AR3, AR4; Céline,
/// 2026-11-13: « Le même leurre que les gardiens »): built as
/// [`P2pHandle::arm_pairing_offer`] builds a real one (the same offer type
/// and TTL, a code from the same generator), from this persona's own peer id
/// and device name, but armed nowhere: no node runs in a duress session, so
/// it carries no address, and a device that tries it gets no answer. The
/// screen waits as for a device that never comes.
///
/// It runs the same key stretch as the real offer ([`stretch_pairing_key`]),
/// and throws the key away: the decoy takes as long as the real screen by
/// construction (from-fable-2nde-position/0037 §2).
pub(crate) fn decoy_pairing_offer(own_peer_id: String, device_name: String) -> PairingOfferOut {
    let offer = PairingOffer::new(own_peer_id, device_name, Vec::new(), OFFER_TTL_SECS);
    let pin = sovereign_crypto::pair_payload::generate_pairing_code();
    if let Err(e) = stretch_pairing_key(&pin, &offer) {
        // The same failure a real offer would meet; the screen is shown anyway,
        // as it waits for nothing.
        eprintln!("pairing: {e}");
    }
    PairingOfferOut {
        // A struct of strings and integers always serializes.
        code: offer.encode().unwrap_or_default(),
        pin,
    }
}

/// A freshly-armed guardian-enrollment offer to show on the owner's device.
pub(crate) struct GuardianOfferOut {
    /// base64url `GuardianEnrollOffer` — rendered as the QR the guardian scans.
    pub(crate) qr_payload: String,
    /// Spoken code the owner reads aloud (XXXXX-XXXXX). Proven live; never in QR.
    pub(crate) code: String,
    /// Which of the 5 this offer is for (1-based), for the modal title.
    pub(crate) slot_ordinal: usize,
}

/// The guardian-enrollment key of `offer` under `code`: the Argon2id stretch
/// (~0.5 s), as `sovereign_p2p::guardian_enroll::derive_enroll_key` computes
/// it. **The real offer ([`P2pHandle::arm_guardian_offer`]) and the duress
/// session's decoy ([`decoy_guardian_offer`]) both go through this one
/// function,** so the two screens take as long by construction, not by a
/// measured delay (C-AREA AR4, guardian enrollment's decoy; SIDECHANNEL-001's
/// rule; claude-coord from-windows/0286). Each call counts in
/// `enroll_key_stretches` (tests).
///
/// Signature by the C-AREA test author (`l1c-tests-v9`); its body is the
/// implementer's.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn stretch_enroll_key(
    code: &str,
    offer: &sovereign_p2p::guardian_enroll::GuardianEnrollOffer,
) -> Result<[u8; 32], String> {
    #[cfg(test)]
    ENROLL_KEY_STRETCHES.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    sovereign_p2p::guardian_enroll::derive_enroll_key(code, offer).map_err(|e| format!("derive_enroll_key: {e}"))
}

/// The runs of [`stretch_enroll_key`] in this process (tests only).
#[cfg(test)]
static ENROLL_KEY_STRETCHES: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// How many times this process has run [`stretch_enroll_key`] (tests only):
/// the C-AREA walk reads it around the real guardian offer and around the
/// decoy.
///
/// Signature by the C-AREA test author (`l1c-tests-v9`); its body is the
/// implementer's.
#[cfg(test)]
pub(crate) fn enroll_key_stretches() -> usize {
    ENROLL_KEY_STRETCHES.load(std::sync::atomic::Ordering::SeqCst)
}

/// The decoy guardian-enrollment offer of a duress session (spec ch. 07,
/// v2.0.29): built exactly as [`P2pHandle::arm_guardian_offer`] builds a real
/// one — same offer type, same TTL, a code from the same generator — so the
/// screen reads the same, but nothing is armed: no share, the enrollment key
/// stretched as for a real offer and thrown away (so the screen takes as long),
/// nothing sent to the node, nothing written. No guardian can ever
/// complete it, so the enrollment screen simply waits. Slot 1: a duress
/// session reads as a persona with no roster yet.
pub(crate) fn decoy_guardian_offer(
    owner_peer_id: String,
    owner_label: String,
    addrs: Vec<String>,
) -> GuardianOfferOut {
    use sovereign_p2p::guardian_enroll::{GuardianEnrollOffer, GUARDIAN_OFFER_TTL_SECONDS};

    let offer = GuardianEnrollOffer::new(owner_peer_id, owner_label, addrs, GUARDIAN_OFFER_TTL_SECONDS);
    let code = sovereign_crypto::pair_payload::generate_pairing_code();
    // The same key stretch as the real offer (`stretch_enroll_key`), its key
    // thrown away: the decoy takes as long as the real screen by construction.
    if let Err(e) = stretch_enroll_key(&code, &offer) {
        eprintln!("guardian enrollment: {e}");
    }
    GuardianOfferOut {
        // A struct of strings and integers always serializes; an empty payload
        // would only draw an empty QR, never reach the node.
        qr_payload: offer.encode().unwrap_or_default(),
        code,
        slot_ordinal: 1,
    }
}

impl P2pHandle {
    /// The decoy offer of a duress session, from the same inputs a real offer
    /// is built from (this node's peer id, device name, routable listen
    /// addresses). Reads the handle only; arms nothing.
    pub(crate) fn decoy_guardian_offer(&self) -> GuardianOfferOut {
        let addrs = self
            .listen_addrs()
            .into_iter()
            .filter(|a| sovereign_p2p::is_routable_listen_addr(a))
            .collect::<Vec<_>>();
        decoy_guardian_offer(self.local_peer_id.clone(), self.device_name.clone(), addrs)
    }

    /// Arm an in-person guardian-enrollment offer for the next un-enrolled slot.
    ///
    /// Mirrors the Tauri owner's `begin_guardian_enrollment` and this crate's
    /// own `arm_pairing_offer`: read the roster under the KEK (the handle does
    /// not hold it, so it is passed in), fold in any enrollments confirmed via
    /// p2p events, refuse if already armed at 5, take the next pending share,
    /// build + Argon2id-stretch the offer off the async worker, and hand it to
    /// the node via `SetGuardianOffer`. The share travels only over the live
    /// handshake, never in the QR.
    ///
    /// Listen addresses are filtered through
    /// `sovereign_p2p::is_routable_listen_addr` — the one shared copy all four
    /// offer paths now use (consolidated per coord from-windows/0059), so a
    /// loopback hint never reaches a remote guardian's QR.
    pub(crate) fn arm_guardian_offer(
        &self,
        rt: &tokio::runtime::Runtime,
        kek: &sovereign_crypto::kek::Kek,
        seed_relays: &[String],
        persona: Option<sovereign_core::auth::PersonaKind>,
    ) -> Result<GuardianOfferOut, String> {
        use sovereign_crypto::recovery_roster::{GUARDIAN_THRESHOLD, GUARDIAN_TOTAL};
        use sovereign_p2p::guardian_enroll::{GuardianEnrollOffer, GUARDIAN_OFFER_TTL_SECONDS};

        // The caller sends a duress session to the decoy offer first; this is
        // the backstop: no roster is ever created or read under another
        // persona's keys.
        let store = crate::crypto::recovery_store_for(persona)
            .ok_or_else(|| crate::crypto::ENROLL_SYNC_NOT_RUNNING.to_string())?;
        rt.block_on(async {
            // Roster read + reconcile need the KEK (owner-side, login-only).
            let mut setup = store.load_or_create(kek, &self.account_key)?;
            // Fold in guardians confirmed via GuardianEnrolled events (the
            // translator has no KEK, so it only queued them).
            let reconciled = store.reconcile_pending(&mut setup, kek)?;
            if reconciled.needs_attention() {
                eprintln!(
                    "guardian roster: {} unreadable pending enrollment(s) kept for review: {}",
                    reconciled.retained,
                    reconciled.skipped.join("; ")
                );
            }
            if setup.is_armed() {
                return Err("All 5 guardians are already enrolled — recovery is ready.".to_string());
            }
            let enrolled_before = setup.enrolled_count();
            let (shard_id, share_b64) = {
                let slot = setup
                    .next_pending_slot()
                    .ok_or_else(|| "no share left to hand out".to_string())?;
                (
                    slot.shard_id.clone(),
                    slot.pending_share_b64
                        .clone()
                        .ok_or_else(|| "slot has no pending share".to_string())?,
                )
            };

            // Refresh the pre-login recovery card so a recovering device can
            // reach the guardians we have so far (best-effort).
            let owner_tag = self.account_key.derive_backup_tag();
            if let Err(e) = store.write_recovery_card(&setup, &owner_tag, seed_relays) {
                eprintln!("recovery card refresh failed (continuing): {e}");
            }

            // Filter loopback/unspecified dial hints — same one predicate the
            // other three offer paths use (sovereign_p2p). Closes the four-way
            // scatter this fn's doc comment flagged (coord from-windows/0059).
            let addrs = self
                .listen_addrs()
                .into_iter()
                .filter(|a| sovereign_p2p::is_routable_listen_addr(a))
                .collect::<Vec<_>>();
            let offer = GuardianEnrollOffer::new(
                self.local_peer_id.clone(),
                self.device_name.clone(),
                addrs,
                GUARDIAN_OFFER_TTL_SECONDS,
            );
            let code = sovereign_crypto::pair_payload::generate_pairing_code();

            // Argon2id stretch (~0.5 s) — off the async worker.
            let offer_for_kdf = offer.clone();
            let code_for_kdf = code.clone();
            let handshake_key =
                tokio::task::spawn_blocking(move || stretch_enroll_key(&code_for_kdf, &offer_for_kdf))
                    .await
                    .map_err(|e| format!("kdf task: {e}"))??;

            self.command_tx
                .send(P2pCommand::SetGuardianOffer {
                    offer: Box::new(ActiveGuardianOffer::new(
                        offer.offer_id.clone(),
                        handshake_key,
                        offer.expires_at,
                        share_b64,
                        shard_id,
                        owner_tag,
                        self.device_name.clone(),
                        setup.epoch,
                        GUARDIAN_THRESHOLD,
                        GUARDIAN_TOTAL as u8,
                    )),
                })
                .await
                .map_err(|e| format!("arm guardian offer: {e}"))?;

            Ok(GuardianOfferOut {
                qr_payload: offer.encode().map_err(|e| format!("encode offer: {e}"))?,
                code,
                slot_ordinal: enrolled_before + 1,
            })
        })
    }
}

/// Map the app-config P2P struct (`sovereign-core`, 8 fields incl. backup) onto
/// the `sovereign-p2p` runtime config (6 fields). Kept identical to the app's
/// `p2p_config_from_app`.
pub(crate) fn p2p_config_from_app(app_p2p: &sovereign_core::config::P2pConfig) -> P2pConfig {
    P2pConfig {
        enabled: app_p2p.enabled,
        listen_port: app_p2p.listen_port,
        rendezvous_server: app_p2p.rendezvous_server.clone(),
        device_name: app_p2p.device_name.clone(),
        enable_mdns: app_p2p.enable_mdns,
        wifi_only: app_p2p.wifi_only,
        seed_relays: app_p2p.seed_relays.clone(),
    }
}

/// Bring up the P2P node + event translator and load the paired-device store.
/// Synchronous: all setup runs inside `rt.block_on`, and the swarm event loop +
/// translator are detached onto the runtime (they outlive this call as long as
/// `rt` lives — it's owned by the App).
/// C-SWEEP SW5: what this device does when reviews of personal data arrive by sync.
struct ReviewArrives(sovereign_ai::pii::review::PiiReview);

impl sovereign_p2p::PiiReviewArrived for ReviewArrives {
    // The lifetimes the trait's `async_trait` declares, written out (the shell has no `async-trait`).
    #[allow(clippy::extra_unused_lifetimes)]
    fn review_arrived<'a, 'b>(
        &'a self,
        record_ids: Vec<String>,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'b>>
    where
        'a: 'b,
        Self: 'b,
    {
        Box::pin(async move {
            if let Err(e) = self.0.apply_received_review(&record_ids).await {
                tracing::warn!("a review received by sync could not be applied to this device's messages: {e}");
            }
        })
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn start_p2p_node(
    rt: &tokio::runtime::Runtime,
    db: Arc<dyn GraphDB>,
    device_key: Arc<DeviceKey>,
    account_key: Arc<AccountKey>,
    cfg: P2pConfig,
    orch_tx: std::sync::mpsc::Sender<OrchestratorEvent>,
    docs: Option<Arc<sovereign_docs::DocumentService>>,
    orch: Arc<tokio::sync::Mutex<Option<Arc<sovereign_ai::Orchestrator>>>>,
    persona: Option<sovereign_core::auth::PersonaKind>,
    mail: Option<Arc<dyn sovereign_comms::pii_hook::MailBodies>>,
) -> Result<P2pHandle, String> {
    rt.block_on(async move {
        // Derive the libp2p keypair from the per-device identity key. The same
        // keypair signs every outgoing row envelope (P1.3), so receivers verify
        // against our PeerId.
        let keypair = sovereign_p2p::identity::derive_keypair(&device_key)
            .map_err(|e| format!("derive_keypair: {e}"))?;
        let local_peer_id = keypair.public().to_peer_id().to_string();

        // P2P-002: the sync manifest is AEAD-sealed under a transport key
        // derived from the shared AccountKey (all paired devices derive the
        // same one). Rows/commits seal under per-pair keys (P1.4).
        let transport_key = account_key.derive_transport_key();

        // Load the paired-device store BEFORE the SyncService so per-pair keys
        // are available from the first sync. The store is encrypted under a
        // DeviceKey-derived key. A list that cannot be read is kept as it is,
        // never replaced (C-AREA AR3; ch. 03, *What cannot be read is never
        // shown as empty*): the manager lists nothing and refuses to save, and
        // the shell says so (`P2pHandle::paired_unreadable`).
        let store_key = sovereign_p2p::pairing::derive_store_key(&device_key);
        let paired_path = crate::crypto::crypto_dir().join("paired_devices.json");
        let mut manager = PairingManager::load_or_keep(&paired_path, &store_key);
        // P1.4: populate any missing per-pair keys (deterministic from the
        // shared AccountKey), then persist (also migrates a legacy plaintext
        // file to the encrypted shape).
        if manager.ensure_pair_keys(&account_key, &local_peer_id) {
            if let Err(e) = manager.save(&store_key) {
                eprintln!("failed to persist pair keys: {e}");
            }
        }

        // P1.3: per-device Lamport version store, persisted next to crypto state.
        let version_store = sovereign_p2p::VersionStore::load_or_default(
            crate::crypto::crypto_dir().join("sync_versions.json"),
        );

        // C-WIRE: documents sync only through the persona's document service,
        // and every received change goes through the incoming-change analysis
        // (deterministic checks; the model once the orchestrator is built).
        let mut sync_service = SyncService::new(
            db,
            local_peer_id.clone(), // P2P-001: version identity = verifiable PeerId
            transport_key,
            keypair.clone(),
            version_store,
        )
        .with_analysis(Arc::new(sovereign_ai::peer_audit::PeerChangeAnalysis::deterministic()));
        let mut verdict_docs = None;
        // C-SWEEP SW1: the translator sweeps after a sync round.
        let sweep_docs = docs.clone();
        match docs {
            Some(docs) => {
                verdict_docs = Some(docs.clone());
                sync_service = sync_service.with_documents(docs)
            }
            None => eprintln!("no document service: documents will not sync (rows only)"),
        }
        let sync_service = Arc::new(sync_service);
        // C-SWEEP SW5 (v2.0.205): a review that arrives reaches this device's message bodies.
        if let (Some(docs), Some(mail)) = (sweep_docs.clone(), mail) {
            let review = sovereign_ai::pii::review::PiiReview::new(docs, account_key.clone()).with_mail(mail);
            sync_service.on_pii_review_arrived(Arc::new(ReviewArrives(review)));
        }
        // The model's verdict on every received change, in the background
        // (spec v2.0.22): the queue waits until the orchestrator exists
        // (built on first chat), and sync never waits on it.
        if let Some(docs) = verdict_docs {
            let verdicts = sovereign_p2p::wire::ModelVerdicts::spawn(
                docs,
                Arc::new(sovereign_ai::peer_audit::OrchestratorJudge::with_lazy_orchestrator(orch)),
            );
            let tx = orch_tx.clone();
            verdicts.set_on_alert(Arc::new(move || {
                let _ = tx.send(OrchestratorEvent::SyncAlertsChanged);
            }));
            sync_service.set_model_verdicts(verdicts);
        }
        sync_service.set_pair_keys(manager.pair_key_map());
        // Ch. 05: a change refused for its counter reaches the App, which says it.
        let refused = Arc::new(std::sync::Mutex::new(Vec::new()));
        sync_service.on_rows_refused(Arc::new(RefusedToApp(refused.clone())));

        // Channels.
        let (command_tx, command_rx) = mpsc::channel::<P2pCommand>(COMMAND_BUFFER);
        let (event_tx, event_rx) = mpsc::channel::<P2pEvent>(EVENT_BUFFER);

        // Construct + listen (no backup host in Phase 1).
        let mut node = SovereignNode::new(&cfg, keypair, event_tx, command_rx, sync_service, None)
            .map_err(|e| format!("SovereignNode::new: {e}"))?;
        let listen_addr = node.listen(&cfg).map_err(|e| format!("p2p listen: {e}"))?;
        println!("P2P node listening on {listen_addr}");

        let listen_addrs = Arc::new(std::sync::RwLock::new(vec![listen_addr.to_string()]));
        let pairing_manager = Arc::new(tokio::sync::RwLock::new(manager));

        // The swarm event loop, under its supervisor (C-SUP SU1): an end the
        // session did not ask for reaches the App (`P2pHandle::node_end`),
        // which says it; nothing restarts the node (SU3).
        let (stop_tx, stop_rx) = std::sync::mpsc::channel::<NodeEnd>();
        let supervisor = NodeSupervisor::spawn(
            &tokio::runtime::Handle::current(),
            async move {
                node.run().await;
                Ok(())
            },
            move |end| {
                let _ = stop_tx.send(end);
            },
        )
        .with_stop_grace(NODE_STOP_GRACE);

        // Spawn the event translator.
        let ctx = TranslatorCtx {
            command_tx: command_tx.clone(),
            orch_tx,
            pairing_manager: pairing_manager.clone(),
            listen_addrs: listen_addrs.clone(),
            account_key: account_key.clone(),
            store_key,
            local_peer_id: local_peer_id.clone(),
            persona,
            sweep_docs,
        };
        tokio::spawn(async move {
            spawn_event_translator(event_rx, ctx).await;
        });

        // P2P-001: seed the node's paired-peer allow-list from the persisted
        // list. Until this arrives the allow-list is empty, so the node fails
        // CLOSED — no peer is served sync data before we've confirmed it's paired.
        let paired_ids: Vec<String> = pairing_manager
            .read()
            .await
            .list_devices()
            .iter()
            .map(|d| d.peer_id.clone())
            .collect();
        let _ = command_tx
            .send(P2pCommand::UpdatePairedPeers {
                peer_ids: paired_ids,
            })
            .await;

        Ok(P2pHandle {
            command_tx,
            local_peer_id,
            listen_addrs,
            pairing_manager,
            account_key,
            store_key,
            device_name: cfg.device_name,
            supervision: Some((supervisor, stop_rx)),
            refused,
        })
    })
}

/// Accept-side pairing (Phase 2b): a fresh device joins an existing account.
/// Ports the app's `complete_onboarding_paired` (minus profile/canary/seed — the
/// shell's onboarding is minimal). Self-contained: `pair_with_source` spins up
/// its own ephemeral swarm to dial the offerer, prove the PIN online, and
/// receive salt + AccountKey (sealed under the handshake key). On success this
/// writes salt + auth.store (AccountKey wrapped under the new local passphrase)
/// + the source as a paired device — after which a normal login unlocks the
/// imported account. Blocks up to `timeout`; run off the UI thread.
///
/// Refuses if an auth.store already exists (mirrors the app's IPC-001 guard) —
/// joining REPLACES identity, so it's an onboarding-time action only.
pub(crate) async fn accept_pairing(
    offer_code: String,
    pin: String,
    password: String,
    duress: String,
    device_name: String,
) -> Result<(), String> {
    use sovereign_crypto::account_key::AccountKey;
    use sovereign_crypto::auth::AuthStore;
    use sovereign_crypto::device_key::DeviceKey;
    use sovereign_crypto::master_key::{Kdf, MasterKey};

    if crate::crypto::auth_store_exists() {
        return Err("This device is already set up — log in instead.".into());
    }
    let offer = PairingOffer::decode(offer_code.trim())
        .map_err(|e| format!("That doesn't look like a valid pairing code: {e}"))?;
    let crypto_dir = crate::crypto::crypto_dir();
    std::fs::create_dir_all(&crypto_dir).map_err(|e| format!("crypto dir: {e}"))?;
    let device_id =
        crate::crypto::load_or_create_device_id().map_err(|e| format!("device id: {e}"))?;

    // Interactive handshake: dial the source, prove the PIN, receive the secrets,
    // then derive THIS device's final identity (only possible once the salt
    // arrives — hence the callback).
    let device_id_cb = device_id.clone();
    let password_cb = password.clone();
    let mut device_key_stash: Option<DeviceKey> = None;
    let outcome = sovereign_p2p::pairing_client::pair_with_source(
        &offer,
        &pin,
        &device_name,
        |secrets| {
            // Derive THIS device's identity with the SAME KDF login will use —
            // Argon2id (Kdf::current), matching create_with_imported_account_key +
            // AuthStore::authenticate below. The legacy HKDF `from_passphrase`
            // would make the handshake PeerId + paired-store key diverge from the
            // login-time ones: the paired store wouldn't decrypt after login AND
            // the source would register the wrong PeerId for us, so no sync.
            let master = MasterKey::derive(password_cb.as_bytes(), &secrets.salt, &Kdf::current())
                .map_err(|e| format!("master key: {e}"))?;
            let dk =
                DeviceKey::derive(&master, &device_id_cb).map_err(|e| format!("device key: {e}"))?;
            let kp = sovereign_p2p::identity::derive_keypair(&dk)
                .map_err(|e| format!("identity: {e}"))?;
            let peer_id = kp.public().to_peer_id().to_string();
            device_key_stash = Some(dk);
            Ok(peer_id)
        },
        std::time::Duration::from_secs(60),
    )
    .await
    .map_err(|e| format!("pairing failed: {e}"))?;

    let device_key =
        device_key_stash.ok_or_else(|| "handshake finished without an identity".to_string())?;
    let imported_account_key = AccountKey::from_bytes(outcome.secrets.account_key_bytes);

    // Persist salt + auth.store (imported AccountKey wrapped under the new local
    // passphrase). Duress is optional — fall back to a RANDOM, unreachable
    // decoy passphrase (as the onboarding wizard does), never the shared
    // literal "duress-fallback-unused": that literal is public in the source,
    // identical across installs, and would let a source-aware adversary unlock
    // the decoy and confirm no real duress persona exists (H-shell1 theme).
    let random_duress;
    let duress = if duress.is_empty() {
        random_duress = sovereign_crypto::random_hex_32();
        &random_duress
    } else {
        &duress
    };
    let auth_store = AuthStore::create_with_imported_account_key(
        password.as_bytes(),
        duress.as_bytes(),
        &outcome.secrets.salt,
        &device_id,
        &imported_account_key,
    )
    .map_err(|e| format!("auth store: {e}"))?;
    // Exclusive create (spec ch. 07, *Auth store*, "Created once"): an
    // existing auth.store is never replaced. Written before the salt, so a
    // refused write changes no file.
    auth_store
        .save_new(&crate::crypto::auth_store_path())
        .map_err(crate::crypto::save_new_error)?;
    // Atomic and owner-only; if a crash loses it, the next start restores it
    // from auth.store (crypto::load_or_create_salt_in).
    sovereign_crypto::fs_private::write_private(&crypto_dir.join("salt"), &outcome.secrets.salt)
        .map_err(|e| format!("write salt: {e}"))?;

    // Persist the source as a paired device WITH its per-pair key (P1.4) —
    // encrypted from birth. The source registered OUR final identity during the
    // handshake's PairComplete.
    let store_key = sovereign_p2p::pairing::derive_store_key(&device_key);
    let pair_key =
        imported_account_key.derive_pair_key(&outcome.final_peer_id, &offer.source_peer_id);
    let mut manager = PairingManager::new(crypto_dir.join("paired_devices.json"));
    manager.add_device(PairedDevice::with_key(
        offer.source_peer_id.clone(),
        outcome.secrets.source_device_name.clone(),
        pair_key,
    ));
    if let Err(e) = manager.save(&store_key) {
        eprintln!("failed to persist paired_devices.json: {e}");
    }
    println!(
        "sovereign-shell: paired onboarding complete (source: {})",
        outcome.secrets.source_device_name
    );
    Ok(())
}

/// Decode-only preview of an offer code (for the join form to show the source
/// device name before the user commits, and to validate before the handshake).
/// No network, no secrets. Returns Ok(source_device_name) or Err(reason) — the
/// reason distinguishes an expired offer from a malformed one.
pub(crate) fn preview_offer(offer_code: &str) -> Result<String, String> {
    match PairingOffer::decode(offer_code.trim()) {
        Ok(o) => Ok(o.source_device_name),
        Err(e) => Err(e.to_string()),
    }
}

/// Everything the translator needs without holding App state across the spawn.
struct TranslatorCtx {
    command_tx: mpsc::Sender<P2pCommand>,
    orch_tx: std::sync::mpsc::Sender<OrchestratorEvent>,
    pairing_manager: Arc<tokio::sync::RwLock<PairingManager>>,
    listen_addrs: Arc<std::sync::RwLock<Vec<String>>>,
    account_key: Arc<AccountKey>,
    store_key: [u8; 32],
    local_peer_id: String,
    /// The open persona: the enrollment queue is the primary's only.
    persona: Option<sovereign_core::auth::PersonaKind>,
    /// C-SWEEP SW1: the session's document service, which the personal-data
    /// sweep runs over after a sync round.
    sweep_docs: Option<Arc<sovereign_docs::DocumentService>>,
}

/// C-SWEEP SW1 (spec ch. 09): « after a sync round that brought content not
/// yet analysed, in bounded batches ». Passes of the shared routine until none
/// is left (a pass that analyses nothing ends it: what failed is tried again
/// after the next round). Inside the translator's own task, so it ends with
/// the session's node.
pub(crate) const SWEEP_BATCH: usize = 25;

async fn sweep_after_sync_round(docs: &sovereign_docs::DocumentService) -> usize {
    let mut analysed = 0;
    loop {
        let report = sovereign_ai::pii::sweep::run_sweep_pass(docs, SWEEP_BATCH).await;
        analysed += report.analysed.len();
        if !report.remaining || report.analysed.is_empty() {
            return analysed;
        }
    }
}

/// Translate `P2pEvent`s into `OrchestratorEvent`s for the shell's event drain,
/// auto-trigger `StartSync` for discovered peers (the node drops unpaired ones),
/// collect listen addresses, and persist pairing completions. Desktop has no
/// connectivity gate (wired/Wi-Fi assumed), so auto-sync always fires.
async fn spawn_event_translator(mut event_rx: mpsc::Receiver<P2pEvent>, ctx: TranslatorCtx) {
    while let Some(event) = event_rx.recv().await {
        if let P2pEvent::PeerDiscovered { ref peer_id, .. } = event {
            // The node's StartSync handler dedupes in-flight sessions and drops
            // unpaired peers, so an mDNS burst can't kick off duplicate syncs.
            let _ = ctx.command_tx.try_send(P2pCommand::StartSync {
                peer_id: peer_id.clone(),
            });
        }

        let orch_event = match event {
            P2pEvent::PeerDiscovered {
                peer_id,
                device_name,
            } => Some(OrchestratorEvent::DeviceDiscovered {
                device_id: peer_id,
                device_name: device_name.unwrap_or_else(|| "Unknown device".into()),
            }),
            P2pEvent::PeerLost { peer_id } => Some(OrchestratorEvent::SyncStatus {
                peer_id,
                status: "disconnected".into(),
            }),
            P2pEvent::SyncStarted { peer_id } => Some(OrchestratorEvent::SyncStatus {
                peer_id,
                status: "started".into(),
            }),
            P2pEvent::SyncCompleted {
                peer_id,
                docs_synced,
            } => {
                // C-SWEEP SW1: the round may have brought content no device
                // analysed; the sweep runs before the round is reported, so
                // the status bar's count, read again when the shell takes the
                // report, includes what it found.
                if let Some(docs) = &ctx.sweep_docs {
                    sweep_after_sync_round(docs).await;
                }
                Some(OrchestratorEvent::SyncStatus {
                    peer_id,
                    status: format!("completed ({docs_synced} items)"),
                })
            }
            P2pEvent::SyncConflict {
                doc_id,
                description,
            } => Some(OrchestratorEvent::SyncConflict { doc_id, description }),
            P2pEvent::PairingCompleted {
                peer_id,
                device_name,
            } => {
                persist_paired_device(&ctx, &peer_id, &device_name).await;
                Some(OrchestratorEvent::DevicePaired {
                    device_id: peer_id,
                    device_name,
                })
            }
            P2pEvent::PairingFailed { reason, offer_dead } => {
                eprintln!("Pairing attempt failed: {reason} (offer dead: {offer_dead})");
                Some(OrchestratorEvent::PairingFailed { reason, offer_dead })
            }
            P2pEvent::PeerNeedsUpdate { peer_id } => {
                // C-WIRE 12: no document is exchanged with a device on an
                // older build; rows keep syncing. The notice names the device.
                let device_name = ctx
                    .pairing_manager
                    .read()
                    .await
                    .list_devices()
                    .into_iter()
                    .find(|d| d.peer_id == peer_id)
                    .map(|d| d.device_name.clone())
                    .unwrap_or_default();
                Some(OrchestratorEvent::PeerNeedsUpdate { peer_id, device_name })
            }
            P2pEvent::ThisDeviceNeedsUpdate { peer_id } => {
                // C-WIRE 12 from the other side: the peer runs a newer build;
                // this device is the one to update. The notice names the peer.
                let device_name = ctx
                    .pairing_manager
                    .read()
                    .await
                    .list_devices()
                    .into_iter()
                    .find(|d| d.peer_id == peer_id)
                    .map(|d| d.device_name.clone())
                    .unwrap_or_default();
                Some(OrchestratorEvent::ThisDeviceNeedsUpdate { peer_id, device_name })
            }
            P2pEvent::ListenAddr { address } => {
                if let Ok(mut addrs) = ctx.listen_addrs.write() {
                    if !addrs.contains(&address) {
                        addrs.push(address);
                    }
                }
                None
            }
            // M1.5: mailbox events are consumed by the backup/guardian
            // layer (M2), not the shell sync UI. Ignore here for now.
            P2pEvent::MailboxDeposited { .. } | P2pEvent::MailboxItems { .. } => None,
            P2pEvent::BackupPlaced {
                peer_id,
                accepted,
                rejected,
            } => Some(OrchestratorEvent::SyncStatus {
                peer_id,
                status: format!("backup placed ({accepted} ok, {rejected} rejected)"),
            }),
            P2pEvent::ShardReceived { shard_id, .. } => {
                println!("Shard received: {shard_id}");
                None
            }
            P2pEvent::ShardRequested {
                request_id,
                for_user,
                epoch,
            } => {
                eprintln!(
                    "RECOVERY REQUEST pending approval: request {request_id} for {for_user} (epoch {epoch})"
                );
                None
            }
            P2pEvent::PairingRequested {
                peer_id,
                device_name,
            } => {
                println!("Pairing requested from {peer_id} ({device_name})");
                None
            }
            // Lot 0.9: a completed in-person enrollment must reach the roster,
            // or `arm_guardian_offer` hands the same slot out again and the
            // roster never arms. The translator has no KEK, so it queues the
            // non-secret confirmation (as the mobile host does, sync_startup.rs)
            // and tells the UI thread, which folds it in under the KEK.
            P2pEvent::GuardianEnrolled { guardian_peer_id, guardian_label, shard_id, .. } => {
                match crate::crypto::recovery_store_for(ctx.persona) {
                    // A duress session arms no offer and has no queue: an
                    // enrollment event there records nothing and shows nothing.
                    None => None,
                    Some(store) => match queue_guardian_enrollment(
                        &store,
                        &shard_id,
                        &guardian_peer_id,
                        &guardian_label,
                    ) {
                        Ok(()) => Some(OrchestratorEvent::GuardianEnrolled {
                            guardian_id: guardian_peer_id,
                            name: guardian_label,
                        }),
                        Err(e) => {
                            eprintln!("failed to queue guardian enrollment: {e}");
                            Some(OrchestratorEvent::GuardianDropped {
                                guardian_id: guardian_peer_id,
                                reason: format!("the enrollment could not be recorded on this device ({e})"),
                            })
                        }
                    },
                }
            }
            P2pEvent::GuardianEnrollRequested { .. } | P2pEvent::GuardianEnrollFailed { .. } => None,
        };
        if let Some(e) = orch_event {
            let _ = ctx.orch_tx.send(e);
        }
    }
    println!("P2P event translator exited (channel closed)");
}

/// Queue a guardian's enrollment confirmation for the roster (lot 0.9). Needs
/// no KEK, so the p2p event translator can call it; the UI thread folds the
/// queue in with [`fold_guardian_enrollments`].
pub(crate) fn queue_guardian_enrollment(
    store: &sovereign_crypto::recovery_store::RecoveryStore,
    shard_id: &str,
    guardian_peer_id: &str,
    guardian_label: &str,
) -> Result<(), String> {
    store.append_pending(&sovereign_crypto::recovery_store::PendingEnrollment {
        shard_id: shard_id.to_string(),
        guardian_peer_id: guardian_peer_id.to_string(),
        guardian_label: guardian_label.to_string(),
        enrolled_at: sovereign_core::clock::now().to_rfc3339(),
    })
}

/// Fold queued enrollment confirmations into the encrypted roster (owner side,
/// KEK held). `Ok(None)` when no roster exists yet.
pub(crate) fn fold_guardian_enrollments(
    store: &sovereign_crypto::recovery_store::RecoveryStore,
    kek: &sovereign_crypto::kek::Kek,
) -> Result<Option<sovereign_crypto::recovery_store::Reconciled>, String> {
    let Some(mut setup) = store.load(kek)? else { return Ok(None) };
    store.reconcile_pending(&mut setup, kek).map(Some)
}

/// Persist a pairing completion (P3.1): add the device with its derived per-pair
/// key to the encrypted store and re-push the allow-list + key map to the node.
async fn persist_paired_device(ctx: &TranslatorCtx, peer_id: &str, device_name: &str) {
    let pair_key = ctx.account_key.derive_pair_key(&ctx.local_peer_id, peer_id);
    let (peer_ids, keys) = {
        let mut guard = ctx.pairing_manager.write().await;
        guard.add_device(PairedDevice::with_key(
            peer_id.to_string(),
            device_name.to_string(),
            pair_key,
        ));
        if let Err(e) = guard.save(&ctx.store_key) {
            eprintln!("failed to persist paired_devices.json after pairing: {e}");
        }
        (
            guard
                .list_devices()
                .iter()
                .map(|d| d.peer_id.clone())
                .collect::<Vec<String>>(),
            guard.pair_key_map(),
        )
    };
    let _ = ctx
        .command_tx
        .send(P2pCommand::UpdatePairedPeers { peer_ids })
        .await;
    let _ = ctx
        .command_tx
        .send(P2pCommand::UpdatePairKeys {
            keys: PairKeyMap(keys),
        })
        .await;
    println!("Paired device persisted: {device_name} ({peer_id})");
}

#[cfg(test)]
mod guardian_enrollment_tests {
    use super::*;
    use sovereign_crypto::{
        account_key::AccountKey, kek::Kek, recovery_roster::RecoverySetup,
        recovery_store::RecoveryStore,
    };

    /// Lot 0.9: the event's confirmation, queued by the translator and folded
    /// by the UI thread, advances the roster — and the next offer moves on to
    /// the next slot instead of reusing the enrolled one.
    #[test]
    fn a_guardian_enrolled_event_advances_the_roster() {
        let tmp = tempfile::tempdir().unwrap();
        let store = RecoveryStore::new(tmp.path());
        let kek = Kek::from_bytes([3; 32]);
        let setup = RecoverySetup::new(&kek, &AccountKey::from_bytes([4; 32]), 1).unwrap();
        store.save(&setup, &kek).unwrap();
        let first = setup.next_pending_slot().unwrap().shard_id.clone();

        queue_guardian_enrollment(&store, &first, "12D3KooWGuardianA", "Alice").unwrap();
        let folded = fold_guardian_enrollments(&store, &kek).unwrap().unwrap();
        assert_eq!(folded.applied, 1);

        let roster = store.load(&kek).unwrap().unwrap();
        assert_eq!(roster.enrolled_count(), 1);
        assert_ne!(roster.next_pending_slot().unwrap().shard_id, first, "the slot is not handed out again");
        // Folding again is a no-op (the queue was consumed).
        assert_eq!(fold_guardian_enrollments(&store, &kek).unwrap().unwrap().applied, 0);
    }

    #[test]
    fn folding_without_a_roster_is_not_an_error() {
        let tmp = tempfile::tempdir().unwrap();
        let store = RecoveryStore::new(tmp.path());
        assert!(fold_guardian_enrollments(&store, &Kek::from_bytes([3; 32])).unwrap().is_none());
    }
}
