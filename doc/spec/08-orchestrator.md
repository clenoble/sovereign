# 08 — AI Orchestrator

The local AI that sits between the user and the workspace: which models it runs, how it turns
input into actions, how much friction each action carries, how trust is earned, how untrusted
content is kept from steering it, and what it remembers.

*Consolidates:* specification v1.3 §Multimodal AI Orchestrator and Open Question 1; Appendix B
(`sovereign_os_ux_principles.md`) where the code implements it; `CLAUDE.md` §AI Orchestrator
Architecture; the project's archived plans (private: VOICE-001/002, injection decisions, fix
directions); the project's archived early draft (private: designation); code in `crates/sovereign-ai`,
`crates/sovereign-core/src/{security.rs,profile.rs}`, `config/`.

> **Appendix B is being realigned.** `sovereign_os_ux_principles.md` still numbers Action
> Gravity 0–4, auto-executes learned workflows after 10+ approvals, keys trust on a hash of
> action + skill + target type, resets trust on a change of thread or document type, relies on
> Landlock and an immutable-flag log, treats 5 s of silence as consent at Modify, and offers
> "[Dismiss] [Report source]" on injections. None of this is built. Where the appendix and this
> chapter differ, this chapter holds the built rules.

---

## Models and runtime

*Decided 2026-11-13 (Céline; ch. 01, P11 and P16), not built:*
- **The model is chosen per task and per provider,** and it is local by default.
- **A remote model serves only when it is chosen for a task.** What leaves is shown before it is
  sent.
- **Sending a text to a remote model is a Transmit action** (level 4). Only an entirely local judge
  can be a watch function.

**Status:** ✅ Built — two-tier local inference via `llama-cpp-2`, in the native shell (the
only desktop UI). The Android app ships no model and runs without an orchestrator (code:
`crates/sovereign-ai/src/intent/classifier.rs`, `crates/sovereign-ai/src/llm/backend.rs`;
`crates/sovereign-shell/src/app.rs`; `crates/sovereign-app/src/lib.rs`).

All inference is local. No cloud endpoint, no external server, no Python in the inference path.

| Role | Default model (`config/default.toml`) | Loaded | Notes |
|---|---|---|---|
| **Router** | `qwen2.5-3b-instruct-q4_k_m.gguf` (3B–4B class) | When the orchestrator is created — in the native shell, on the first chat message or reliability assessment | Intent classification, chat agent loop, summaries, reliability, consolidation scoring, peer-review audit |
| **Reasoning** | `qwen2.5-7b-instruct-q4_k_m.gguf` (7B) | On the first escalation | Reused while warm; unloaded after 5 minutes without an escalation |

- The reasoning model's idle unload is checked lazily, at the start of the next
  classification, not by a timer.
- `n_ctx` defaults to 4096; `n_gpu_layers` to 99. The native shell is a CPU build and forces
  `n_gpu_layers` to 0; no shipped build offloads to the GPU (see ch. 02, ch. 14).
- **A prompt longer than the batch is decoded in chunks** (v0.0.12). The context's batch is 2048
  tokens; a prompt is fed in successive chunks of at most that, positions continuing, with logits
  on its last token only, so any prompt that fits `n_ctx` with its answer is decoded. A prompt
  that does not fit is refused before decoding, in plain words ("The prompt is too long for the
  model: N tokens, plus M reserved for the answer, exceed the 4096-token window."). Until v0.0.11
  a prompt over 2048 tokens failed with a llama error, long chat histories included. Checked with
  a real model on a GPU (2026-10-25).
- **Summarize a long document** (v0.0.12 item 13; Céline, 2026-10-24: "Découper, avec une
  limite"). A document that fits one call is summarized in one call. A longer one is cut at
  paragraph boundaries (then sentences, then words) into parts that each fit; each part is
  summarized, then the summaries together, repeated if they still do not fit. The reply first
  says the document is long and will be summarized in N parts. At most **16 parts**: beyond, it
  declines with the document's approximate length and a suggestion to summarize a section,
  without calling the model. A call fits if `ceil(1.15 × characters / characters per token) +
  answer budget ≤ n_ctx` (the 15 % margin covers accented, CJK and emoji-heavy text). Every part
  and every intermediate summary gets the same protections as a whole document: the unscanned
  refusal, PII token resolution, and the fencing of external content (*Data plane*, ch. 09).
- **Where a summary is shown** (v0.0.12 rc2; Céline, 2026-11-01: "corriger dans rc2", after her rc1
  test, where a summary was produced and shown nowhere). The orchestrator sends the summary in an
  event of its own (`SkillResult`, kind `summary`: the document's title, the summary text, the
  number of parts), before the outcome line ("Summarized '<title>'", or "… in N parts").
  - **The desktop** shows it as one assistant message in the chat: "Summary of '<title>':" then the
    text, or "Summary of '<title>' (N parts):" when there was more than one part. The title and the
    text are shown as produced, nothing added or removed. The outcome line follows, once.
  - **A summary that arrives with no chat open opens the chat** and is shown there: a summary can
    take minutes, and the chat may have been closed meanwhile. The outcome line after it lands in
    that chat too; an open chat is never toggled closed. Any other reply that arrives with no chat
    open is still dropped. Céline, the same day: "a - oui pour rc2, mais note au backlog de faire
    la version b avec notification quand c'est prêt" — keeping the summary without opening
    anything, and saying when it is ready, is for later.
  - **The app** (the Svelte frontend) shows the same text as an assistant message, not the raw
    JSON. Other kinds of result are shown there as before (`Skill "<skill>": <data>`).
  - **Unreadable data** — not JSON, or without the title or the summary text — shows one plain line
    on both hosts, "The summary could not be shown.", never the raw text; with no chat open, the
    desktop opens the chat for it too. A `parts` field missing or not a number counts as 1.
  - The other kinds of result, `model_list` and `model_swapped`, stay unshown on the desktop: the
    outcome line already says what they carry.
- **Mobile.** The Android app bundles no model file. When the orchestrator cannot load its
  router it is left out, and the app runs without the AI features of this chapter.
- Model files live in `model_dir` (`models/` by default). Hardware sizing is in ch. 14.

*Replaces v1.x:* "Router 1–3B always loaded, reasoning 7–13B on GPU, loaded when a request
involves more than two skills or needs clarification" — the built trigger is router confidence
(see *Intent classification*); skill pipelines do not exist.

### Supported model families and prompt formats

**Status:** ◐ Partial — four formatters built. At startup the format comes from `[ai]
prompt_format` (default `chatml`); pinned-manifest and filename resolution apply only on a hot
swap. The reasoning model shares the router's formatter (code:
`crates/sovereign-ai/src/llm/format.rs`, `intent/classifier.rs`).

A `PromptFormatter` per family keeps the orchestrator model-agnostic:

| Format | Families | Tool-call syntax |
|---|---|---|
| `chatml` | Qwen 2.5, Hermes, unknown models (default) | `<tool_call>{…}</tool_call>` |
| `chatml-qwen3` | Qwen 3.x / 3.5 — ChatML with `/no_think` injected into the system turn | as ChatML |
| `mistral` | Mistral v0.3, Ministral | `[TOOL_CALLS]` |
| `llama3` | Llama 3.x | Llama 3 header format |

Any GGUF model can be loaded. At startup the formatter is the one named by `[ai]
prompt_format`, whatever the model file. On a hot swap the format is resolved in this order: a
**format pinned in the integrity manifest** (see *Model integrity*), else detection from the
filename. The reasoning model is prompted with the router's formatter. Leaked
`<think>…</think>` blocks are stripped from chat output; ◐ not yet from every other model call
(summaries, assessments, audits, skills).

### Per-model sampling

**Status:** ◐ Partial — per-family sampling is applied only after a hot swap; at startup every
model uses the default sampling, with a fixed seed (code: `crates/sovereign-ai/src/llm/backend.rs`,
`llm/format.rs`).

Each formatter supplies a `SamplingConfig` (temperature, top_p, top_k, presence penalty,
seed). Default: temperature 0.7, top_p 0.9, top-k off, seed 42. Qwen 3.5: temperature 1.0,
top_p 0.95, top_k 20, presence penalty 1.5. The family configuration is installed when
`swap_model` loads a new router; a router loaded at startup keeps the default.

### Hot swap

**Status:** ◐ Partial — the router can be swapped live from chat (a gated Modify action). The
shell's Models window only sets the model for the next load, and does not show the result of a
swap made in chat (ch. 12).

`swap_model` replaces the router at runtime. Names are resolved fuzzily against `model_dir`
with alias expansion (e.g. "mistral" finds a `Ministral-…` file). After a swap the formatter and
the sampling configuration follow the new model. `swap_model` is a Modify action (confirmation
required, see *Action Gravity*). `list_models` lists the GGUF files present; the native shell
shows them in its outcome line ("N models: …"), not as a list of its own.

### Model customization

**Status:** ◐ Partial — user GGUF files, config-selected router/reasoning models and hot swap
are built; the rest is not.

- ✅ Install any GGUF model locally; choose router and reasoning models in the `[ai]` section
  of the config; swap the router at runtime.
- ○ Per-task model preferences (`models.toml`), persisted model role assignment.
- ✗ Optional cloud API integration (carried from v1.x) — dropped 2026-10-10 with the cloud
  fallback (ch. 14).
- ○ Data-plane model: a separate inference call with a fixed extraction prompt whose output is
  typed `ContentSummary` and can never be classified as an intent. Not built; the built
  defense is described under *Data plane and control plane*.

*Replaces v1.x:* the "always-running" suite (whisper, Piper, a sentence-transformer embedding
model loaded at boot). Built: only the router loads at start; voice models load with the voice
pipeline, which is off by default; no embedding model exists (see *Not built*).

---

## Input path

### Unified input

**Status:** ✅ Built (code: `crates/sovereign-ai/src/orchestrator.rs`).

Every textual input addressed to the orchestrator — the chat panel, and transcribed voice
where a build includes it — enters through `handle_query`: **classify → gate → dispatch**.
`handle_chat` delegates to `handle_query`; there is no second routing path. The input is
classified first, then written to the session log before it is acted on.

The native shell's search bar is a local title filter; it does not go through the
orchestrator.

### Intent classification and escalation

**Status:** ✅ Built (code: `crates/sovereign-ai/src/intent/`).

1. The router classifies the input into a `UserIntent` (action, target, confidence, entities,
   origin) from a JSON response; a heuristic parser recovers an intent from malformed output.
2. Deterministic post-classification overrides correct two known router confusions: model
   swap/list requests and UI-panel toggles.
3. If confidence is below **0.7**, the input is re-classified by the reasoning model. If the
   reasoning model file is absent, the router's result stands.

Inputs classified as `chat` or `unknown` go to the chat agent loop. An action name returned by
the model is checked against the set of actions the orchestrator handles: one outside it is
refused before the gate, never proposed for approval (see *Action Gravity*).

### Chat agent loop

**Status:** ✅ Built (code: `crates/sovereign-ai/src/orchestrator.rs`, `chat_trace.rs`,
`tools.rs`, `llm/context.rs`, `llm/prompt.rs`), the round limit included (`d801a2e`,
2026-10-18). Not exercised against a real model at the limit: the loop's wiring there is checked
by compilation and review, the outcome and the trace by tests.

Per message:

1. Load the most recent session-log entries (up to 50) as conversation history, within a budget
   of about 1,000 tokens (about 3,500 characters). History is trimmed from the oldest turn. As
   built, the current message is logged before the history is loaded and then appended again,
   so it appears twice in the prompt; and a message longer than the budget is dropped entirely,
   together with all history.
2. Gather workspace context (thread names, recent document titles) and build the system prompt:
   identity, verbosity preference, condensed UX rules, workspace context, tool descriptions,
   few-shot examples in the model's tool-call syntax.
3. Iterate **at most 5 rounds** of generate → tool call → execute → feed result back. One tool
   call is executed per round. A response with no tool call ends the turn. *(Five stays for now;
   a setting may come later — Céline, 2026-10-17.)*

**When the turn reaches the round limit** (decided by Céline 2026-10-17 and -18; built
2026-10-18, `d801a2e`).
It is not a failure. The turn ends with its explicit outcome (*Action Gravity*, below): it says
the assistant **stopped after 5 steps without a final answer**, lists what was done in those
steps (the writes and their results, as for any turn), and **invites the user to rephrase or to
split the request**. The outcome then **says where the full trace of the turn is**: the thread
"Assistant traces" and the trace's **exact title** (*Assistant trace — date and time, UTC*).
**Nothing opens by itself** (Céline, 2026-10-18): the user opens the trace from the canvas when
they want it.

**The trace is saved at once as a Sovereign document** — encrypted at rest like any document,
created through the document service so personal-data ingest runs on it — never as a plaintext
file. Because its text quotes tool results, which can carry external content:
- it is **never owned**: its trust is *undetermined* and the assistant fences it like external
  content (*Trust calibration*, ch. 04); its provenance is **the assistant** (ch. 03);
- it goes to a thread named **"Assistant traces"**, created the first time a trace is saved;
  the user can delete that thread like any other (its documents go to the trash, ch. 03);
- it reads in this order: the user's request; for each round, the tool called and its arguments,
  the result as the model saw it (personal data as type labels, previews truncated), and what came
  of it (proposed, approved, declined, executed, failed); then why the turn stopped.
- **A round of one of the assistant's mail tools** (ch. 13, C-COMMS CM11: `search_messages`, `list_contacts`) keeps
  its tool, its arguments and what came of it, and in the place of its result a line of Sovereign's own saying that
  mail was read and is not kept: nothing of a message's text or of an address. Every other round is kept as above.
  Decided by the project owner (2026-11-27).

If the trace cannot be saved, the outcome says so, with the reason, and names no document.

**Tools.**

| Tool | Kind | Level |
|---|---|---|
| `search_documents`, `list_threads`, `get_document`, `list_documents`, `search_messages`, `list_contacts` | Read-only | Observe (1) — executed immediately |
| `create_document`, `create_thread`, `rename_thread`, `move_document` | Write | Modify (3) — gated |

Tool results label each item `(owned)` or `(external)`. Document content returned to the model
has PII tokens resolved to type-only labels and is truncated to a preview; never-scanned
content is regex-redacted first (ch. 09). The set of write tools is fixed in code: a model
naming any other action cannot cause it.

---

## Action Gravity

**Status:** ◐ Partial — levels and gate built. Most Annotate, Transmit and Destruct actions have
no handler; of Levels 4–5 only thread deletion and thread merge execute. Since v0.0.10 a direct request that
cannot be carried out is refused or reported as failed. The two gaps of the 2026-10-16 review are
closed: a chat turn ends with its explicit outcome (rule below, built 2026-10-17, `2492e2a`), and
since v0.0.12 a direct request's thread or document is resolved **before** the proposal, by its
exact name (*Action targets*, "Built in v0.0.12") (code:
`crates/sovereign-core/src/security.rs`, `crates/sovereign-ai/src/action_gate.rs`,
`orchestrator.rs`).

**A chat turn always ends with an explicit outcome** (Céline, 2026-10-16). Every turn handed to
the agent loop closes with one outcome the user can read, never a bare "done": the writes that ran
and their result; that the assistant only answered; or that the turn failed or stopped, with the
reason — generation failed, a write was declined, a write failed, or the turn was stopped for
flagged external content. "Done" is said only of a write that succeeded. A turn that ran no write
is never reported as an executed action.

**The hard rules of 2026-11-10** (ch. 01, Direction, ○ not built as rules):
- **D9:** without the user, nothing acts above « observe »: it prepares and proposes. A standing rule
  the user has set counts as the user, as the 30-day purge does, and so does a sync from another of
  the user's devices. Earned trust applies only on a request the user is making.
- **D10:** what is authorised for the night is what a seizure obtains, and this is said when it is
  granted.
- **D16:** no behaviour in an interface.

**Friction scales with irreversibility.** Every action maps to a level fixed in code; neither the
user nor the model can lower it.

| Level | Name | Examples (built mapping) | Built behaviour |
|---|---|---|---|
| **1** | Observe | search, open, navigate, history, summarize, word_count, list_models, list_milestones, chat, sync_status, list_devices, list_guardians, panel toggles | Executes immediately |
| **2** | Annotate | annotate, tag, bookmark | Executes without confirmation |
| **3** | Modify | create/rename/move, edit, restore, find_replace, duplicate, import_file (not in v0.0.13, ch. 11), swap_model, split thread, adopt, milestones | Proposal + user confirmation; may be auto-approved by earned trust. As built (v0.0.13, lot LH), find_replace and duplicate are proposed and run through the gate; import_file is not in v0.0.13 (ch. 11, *A skill asked for in the chat*) |
| **4** | Transmit | export, share, transmit, pair_device, enroll_guardian, rotate_shards | Proposal + user confirmation; **never** auto-approved |
| **5** | Destruct | delete_thread, merge_threads (v0.0.12, Céline 2026-10-25: a merge deletes its source thread today; it moves to level 3 with C-MERGE in v0.0.13, ch. 03), delete_document, purge, initiate_recovery, revoke_guardian | Proposal + user confirmation; **never** auto-approved. Thread deletion by the orchestrator is a soft delete (ch. 03); see *Hard barriers* |

- The table lists the level each action name maps to; it does not mean every action has a
  handler. Of the names above, the Annotate, Transmit and Destruct actions currently have no
  orchestrator handler, except `delete_thread`, `merge_threads` and `pair_device` — and
  `pair_device` needs a P2P capability that the native shell does not wire, so it does not
  execute there.
- A proposal waits **120 s** for a decision. Timeout, a closed channel, or no channel wired all
  **reject** (fail-closed); the rejection is recorded against trust like any other. *As built through v0.0.13. From
  v0.0.14 a proposal waits with no time limit while its session is open, and a question withdrawn is not a rejection
  (C-WAIT, below, QW1 and QW2).*
- **An action reports what happened** (v0.0.12 item 11). Every action ends with one outcome:
  *changed* (the store changed; the only one that may say "Done", and it names what was
  done: "Done: Renamed 'Plans' to 'Plans 2026'"), *reported* (a read: what was found or produced),
  *no change* ("No change: …", e.g. a rename to the same name), or *failed* ("Not carried
  out: …", with the reason: no handler, a target not found or ambiguous, a capability the host
  has not wired). The hosts show that one line and compose none of their own; a failure is said
  once, not also as a separate warning message. *From v0.0.14 no outcome line starts with a sign,
  on any host: through v0.0.13 a change's line started with ✓ and a failure's with ✗, which the
  desktop's font cannot draw (C-SHOW, SH5, ch. 12).* **In a conversation too** (v0.0.12 item 11b;
  Céline, 2026-10-28): a write tool that changes nothing (a rename to the same name, a move into the
  thread the document is in) ends as "No change: <tool> (<reason>)", never "Done", and the turn's
  trace records it as executed without change ("Executed without change: <reason>"). Nothing is
  written and nothing is stamped, so nothing travels to the other devices, and no event is sent.
  The reasons: "the thread is already named '<name>'" (`rename_thread`) and "'<title>' is already
  in '<thread>'" (`move_document`). The model is told "No change: <reason>. Nothing was written."
  The names are compared exactly, so a rename that changes only the case is a real rename, as on
  the direct path. **Trust:** the approval is recorded when the person approves the proposal,
  before the tool runs, so it counts whatever follows, a no-change included: it is the person's
  decision on what was proposed.
- **A split creates an empty thread and moves nothing** (v0.0.12 item 11, B3, 2026-10-24: the
  choice of an instance, in the item the project owner scoped that day). `split_thread` proposes "Create an
  empty thread '<new>' to split '<thread>' (documents can then be moved into it)" and, once done,
  says "Done: Created an empty thread '<new>' to split '<thread>'; documents can be moved into it".
  The new name is the one given after " to ", or else "<thread> (split)"; the person moves the
  documents.
- The native shell does not yet display the results of several Observe actions (search, open,
  history, milestones); the orchestrator produces them. A summary is shown in the chat since
  v0.0.12 (*Models and runtime*, "Where a summary is shown"), and `list_models` names the models
  in its outcome line.

*Replaces v1.x:* levels numbered 0–4 (and "Level 0" in places) — the code numbers them **1–5**.
Appendix B's "silence means consent at Modify after 5 s" — not built; silence rejects.

### Conversational confirmation

**Status:** ○ Decided 2026-10-10 (Céline), to be built — the shell still uses a modal.

**Decision.** Confirmation happens **in the chat**. A **modal only for the highest level of
severity** (Destruct). **Silence counts as consent only at the lowest levels — easily
reversible actions** — and then the orchestrator says so plainly before acting: *"I'm doing
this unless you tell me otherwise."* Which actions count as "easily reversible", and how earned
trust (below) fits with silence-as-consent, is to be specified.

**Precisions (Céline, 2026-10-10).** The silence window lasts **until the user's next action,
anywhere in Sovereign** — not a timer: nothing happens while the user is away. **Modify (level
3) is the "easily reversible" level**, on the condition that it really is reversible. As built,
it is not entirely: an *adopt* (external → owned) has no way back; a restore does not put a
document back in its earlier thread. (Every document has a version from its creation, whatever
its origin, and a state replaced by another origin, sync included, is versioned first: C-DOC G4,
G5, G19, ch. 03.) Requirement:
**silence counts as consent only for an action whose undo exists**; the action registry
(contract C-HOST) records which ones, and each gap above is closed or the action stays
explicitly confirmed. A turn that has read external content never takes silence as consent
(injection defence, *Trust calibration*).
- **An undo by hand counts** (Céline, 2026-11-17: « oui, l'annulation à la main compte comme
  l'annulation existe »). An undo exists for an action wherever she can reverse it herself in the
  host: rename back with the old name, move the document back. **Asking the assistant for the
  opposite action counts too** (Céline, 2026-11-17: « oui, demander à l'assistant l'action inverse
  compte »), as for a merge (C-MERGE, MG5).
- **An external document is never adopted through earned trust** (Céline, 2026-11-17: « jamais
  d'adoption de doc externe sans action explicite de l'utilisateur, donc jamais via la confiance
  acquise »). `adopt` is always confirmed, and never taken by silence.
- **AT7's undo through the assistant, by the request's id,** goes to a later release, with the other work on the
  assistant (Céline, 2026-11-17: « il y a beaucoup de travail à faire sur l'assistant, et cela
  méritera sans doute une release dédiée »).

The agent loop phrases each write proposal in natural language with its specifics (what, which
title, which thread) before asking, and prefixes the reason when confirmation is forced by
earlier external content. The native shell (the only desktop UI) asks for the decision in a
modal. (The frozen Tauri desktop showed approve/reject inline in the chat; it is not shipped.)

*Settles the conflict with Appendix B §2 in its favour for every level but Destruct.*

### Action targets — identity, not position or name

**Status:** ✅ Built for v0.0.13 (lot LH, merged 2026-11-14), decided 2026-10-16 (Céline). AT1 to
AT12 hold in the orchestrator and the shell, each with its tests (`orchestrator_lh_tests.rs`,
`orchestrator_lh_api_tests.rs`, `at8_identity_tests.rs`). The phone has no orchestrator; there, AT8
holds for the « + » button (`Fab.at8.svelte.test.ts`), and no other phone path is tested for it. AT6 holds in the shell too: its prompt keeps the request id and the deadline,
the answer is bound to the prompt on screen, and the modal closes at the carried deadline
(`at6_shell_tests.rs`).

**Principle.** Between a proposal and its execution, every object is referred to by its
**identity**, never by a position in a list or by a name matched approximately. The confirmation
the user gives is for one object, and that object is the one acted on. Proposed by an
instance from the 2026-10-16 review; decided with the project owner the same day.

**Guarantees (C-HOST, each one a test):**

- **AT1 — Resolved before proposing.** A proposal carries an **action target**: kind, id,
  displayed title, and the revision seen. A proposal without a resolved target cannot be built:
  the requirement is in the type, not in a prompt (*Hard barriers*).
- **AT2 — Ambiguity asks, it never picks.** A name matching exactly (after case and Unicode
  normalisation) wins over partial matches. Two or more candidates at the same rank: the
  orchestrator asks which, listing them as in AT5. No match: the request fails and says so.
- **AT3 — A partial match is always confirmed explicitly.** A target found by partial match never
  takes silence as consent (*Conversational confirmation*), whatever the level. *(Céline, a.)*
- **AT4 — Re-checked at execution.** If what the proposal showed has changed since, the action
  is not executed; it is proposed again. What counts: for **Destruct** (level 5), the target
  **and everything it contains** — a thread that gained or lost a document since the proposal is
  proposed again; for the other levels, the target alone (deleted, renamed or edited).
  *(Céline, b.)* Same rule as a save landing on the revision it read (ch. 03).
  - **For Destruct,** an edit inside a contained document counts as a change too.
  - **A target deleted meanwhile** cannot be proposed again: the action is refused, and the reply
    says that the object is gone.
  - **« Proposed again »** means a new proposal within the same request, with its own request id
    (AT6).
- **AT5 — The confirmation shows the object.** For a document: title, thread, and date of last
  change (two documents can share a title in one thread; the date tells them apart). For a
  thread: its name and its number of documents. *(Céline, c.)*
- **AT6 — Decisions are bound to their proposal.** Each proposal has a request id; a decision
  applies only to the proposal with that id. The deadline runs from when the proposal was
  issued, not from when a host displays it: **the proposal carries its deadline,** and a host
  counts down to it. *From v0.0.14 there is no deadline (C-WAIT, QW1): the request id stays, and the proposal carries
  no deadline.*
- **AT7 — Undo uses the same identity.** Where an action's undo exists (the condition for
  silence as consent), it addresses the same id.
  - **The actions that have an undo** (Céline, 2026-11-13: « Renommer, Déplacer, Fusionner »):
    renaming a thread or a document, moving a document, and merging threads (C-MERGE, MG5).
  - Creating a document and restoring a version get no undo.
  - **An undo is refused if the object changed since the action,** and the reply says why (Céline,
    2026-11-14: « Refuser et le dire »). Changed means renamed again, moved again, or, for a merge,
    its merge changed since (undone, or redone). Nothing overwrites a later change.
  - **An action approved by earned trust keeps its undo,** as one the user approved does (lot L5,
    2026-11-17). Today an auto-approved action records none.
  - **As built, an undo is kept in memory** and ends at a restart or a change of session. A merge's
    undo does not depend on it (C-MERGE, MG5); a rename's and a move's still do.
  - **A move's undo is refused too when the thread it came from is gone since** (deleted, or merged
    away). The reply names the thread and says that it is gone, and the document stays where it is
    (Céline, 2026-11-14: « Nommer le fil »).
  - **As built, the assistant renames threads only.** Renaming a document is not one of its actions
    yet; the undo comes with it.
- **AT8 — Hosts refer by identity too.** A menu, a list or a drag in any host carries the
  object's id, never its index in a list that a reload can reorder. This holds on the phone,
  which has no orchestrator.
  - **Until v0.0.13, three shell paths went by position** (a lane's rename, the Skills menu, a
    document window), and the phone's « + » button placed a document by the lane's position. Each now
    goes by id, through a shared function tested without a window (D16), and a source test holds the
    shell's call sites.

**Built in v0.0.12** (items 6 and 23; Céline, 2026-10-24 and 2026-10-25). Stricter than AT2–AT3 on
names, for the direct-request path and the chat tools:
- **Exact name only.** A thread or a document named in an action resolves to a live one whose
  name (title) equals the words given, ignoring case and surrounding spaces, and to nothing else.
  Searches stay partial: they show a list and act on nothing. One resolver per kind, over every
  candidate of the blind index (no LIMIT), used by every caller (the orchestrator, the chat tools,
  the import, the skills' bridge, the browser's save).
  - **No exact match:** not done. The close names (at most 5) are listed and the reply asks which:
    "no thread is named exactly 'X'. Close names: 'A', 'B'. Which one do you mean?" (for a
    document: "no document is titled exactly 'X'. Close titles: … Which one do you mean?"). With
    no close name: "no thread is named 'X'" ("no document has the title 'X'"). On the
    direct-request path the outcome line ("Not carried out: …") adds what to do: "Give its
    name." after the question, "; check the name." without one ("title" for a document). For
    rename, move and merge, whose names are read from the person's words (below), it ends with
    "…, or put the exact name in quotes." ("title" for a document); the other actions take their
    name whole, and quotes would change nothing for them, so their reply does not suggest it. A
    chat tool gives the same sentence to the model, and the turn's outcome gives it as the write's
    reason.
  - **Two or more exact matches:** not done, none picked. For threads, the reply lists each with
    its number of documents and its creation date (`YYYY-MM-DD HH:MM`, in UTC as built; AT11 below
    makes it local time) and asks "Which one
    do you mean? Rename one of them to tell them apart." For documents, which share titles more
    than threads do, it lists at most 5 ("and N more" beyond), each with its thread and its
    last-modified date in local time, in History's format (`YYYY-MM-DD HH:MM`), and says "None was
    picked: the assistant cannot tell them apart, so do this from the document itself on the
    canvas."
- **A chat tool's thread, named or not.** `create_document` given a thread name resolves it as
  above: no exact match, or two, and nothing is created; the model is told why ("Document not
  created: …", with the close names). Only a call that names no thread falls back to the first
  thread listed (Céline's rule of 2026-10-24, "Nom exact seulement, sinon il demande", read for
  this tool on 2026-10-25). Until v0.0.13; AT10 below replaced the fallback.
- **Resolved before the proposal, which names it** (AT1 for threads and documents): the proposal
  names the real object ("Restore 'Report' to its previous version"); after approval the action
  runs on the resolved id, re-read by id; an object gone meanwhile is refused.
- **The names come from the person's words, not the model's labels.** The router puts only the
  first name of "rename X to Y", "move X to Y" or "merge X into Y" in its target; the second is
  read from the request itself, with exact patterns: "rename [thread] X to Y", "move [the] X
  to|into [the] Y [thread]", "merge [thread] X into Y". The verb is found as a whole word
  anywhere in the request; the first name runs from it to the separator, the second to the end,
  less a final full stop, exclamation or question mark. The request is read this way when the
  router's target does not hold both names, and always when the request holds quoted names, which
  then win; otherwise the router's target is split at " to ". Quoted names (single or double
  quotes, straight or curly) are taken as given, and a separator inside quotes does not split. A
  request that reads two ways (a name containing the separator) is not done: the reply quotes the
  request, names every reading and ends "Nothing was changed; put each name in quotes (rename
  'old name' to 'new name')" ("move 'document' to 'thread'", "merge 'thread' into 'thread'"). The
  router's `entities` are never the source of a name.
- **A name read from unquoted words is always proposed, never run by trust alone** (Céline,
  2026-10-25). Any name the action itself cut out of unquoted text — the request's own words, a
  router target split at " to ", `restore`'s target — shows the proposal whatever the trust
  state; a quoted name, or a router target used whole, keeps the trust path. An unquoted name
  read from the request is resolved as written first, then stripped: a leading "the" and
  "thread", a trailing "thread", and for the document of a move a leading "document" too, are
  dropped. Both resolving, to different objects, is two readings, asked as above. As built, a
  rename's new name is taken stripped the same way (quoted, it is kept as typed); AT12 below
  replaces this.
- Not yet: the hosts' menus (AT8, beyond the shell's card menu, which carries the document's id),
  the revision check (AT4) and the request id (AT6) are those of the earlier work; a chat tool's
  "no exact match" goes to the model (the private backlog).

**A write retried after a no-match always asks** (Céline, 2026-11-18, choosing « A retried write
always asks »). **Built in v0.0.13** (item C4, merged 2026-11-19; specified 2026-11-18). A chat tool that finds no
exact match gives the model the close names, and under earned trust the model could retry with one
of them and write without the person choosing.
- **RT1 — The model still sees the close names.** A chat tool's reply to a name that did not resolve
  is unchanged: the exact-name rule's sentence (above), with the close names. The model may ask
  the person « did you mean X? ».
- **RT2 — After a no-match, every write is shown for approval.** From the moment a chat tool answers
  that a name did not resolve (no exact match, or two or more), every write a chat tool proposes in
  the rest of that turn is shown to the person, whatever its object and its action, even where
  earned trust would approve it, and never taken by silence. The turn is the one the person's message
  started; it ends with its outcome.
- **RT3 — It holds on its own.** It does not rest on the forced confirmation of *Trust calibration*
  (a turn that has read workspace content), which today confirms nearly every chat write and may be
  narrowed later. A test puts the turn where nothing else forces the confirmation.
- **RT4 — The proposal says why.** It is preceded by « Asked because a name in this request was not
  found. » (the Fable maille, by delegation of Céline (2026-11-14), on 2026-11-18), as a confirmation forced by external content is preceded by its reason. When
  both force it, both reasons are shown, this one first.
- **RT5 — Trust counts as for any proposal.** An approval counts toward its key and a rejection
  resets it, as for any proposal the person decides.
- A reply of the person's own, in a later turn (« yes, X »), is a new request: RT2 does not reach it.

**C-HOST as a whole, for v0.0.13 (lot LH)** (Céline, 2026-11-04: « oui, C-HOST entier dans v0.0.13 »).
What was « not yet » above is built in v0.0.13: AT4, AT6, AT7, and AT8 in every host.
- **As built, AT4 holds on the query path.** A write a chat tool proposes in a conversation is looked up
  again by the names the model gave, after the approval, not re-checked against what the proposal showed.
  To be built (the private backlog; Céline, 2026-11-20). The release notes say it as a known limitation.
- **As built, AT7's undo by request id is in the crate, with no host yet.** A merge is undone by asking
  the assistant (C-MERGE, MG5).
- **Where it lives (D16, ch. 01):** resolution, the re-check and the request ids live in the crate
  the hosts link, tested without a window. A host only shows and collects.

To that:
- **AT1 for every action.** Each action resolves its object before it is proposed, and the proposal
  names it.
  - **This holds for every chat tool too** (Céline, 2026-11-14: « Oui, partout »). A tool proposal
    whose object is not found is never shown. The assistant says it cannot find the object, and
    asks which one.
  - `restore` names the version: its date, in local time and History's format, and its author device
    when the version records one. As built, a version records no author device.
  - **RV1 — The version named is the one restored** (Céline, 2026-11-18, choosing « Date as History
    shows it »). **Built in v0.0.13** (item C1, merged 2026-11-19; specified 2026-11-18). Until v0.0.13
    `restore` took
    the version before the latest, whichever version was asked.
    - **A version is named in one of three forms, and no other:** « previous » (also « the previous
      version », « its previous version »), the version before the latest; a date and a time as
      History writes them (`YYYY-MM-DD HH:MM`, local time, AT11); or a date alone (`YYYY-MM-DD`).
      A request that names no version means « previous ».
    - **Loose words are not read** (« yesterday's », « the one from Monday »): they name no version.
    - **Exactly one version matches:** that version is proposed, named as above, and it is the one
      restored after approval (re-checked as AT4 says).
    - **Several versions match** (a date alone with several versions that day, or two versions in
      the same minute), **or none does:** nothing is restored and nothing is proposed. The reply
      lists the versions of the day named, each as History shows it, and asks which (unless they
      cannot be told apart, below). A day with no
      version says so; a version name that is not one of the forms above lists the document's
      latest versions (at most 5). The reply ends by saying how to name one: « previous », or a date
      and time as History shows them. « previous » on a document with no earlier version: « '{title}'
      has no earlier version. Nothing was changed. »
    - **Versions she cannot tell apart** (the Fable maille, by delegation of Céline (2026-11-14), on
      2026-11-19): when the versions that match all read the same as History shows them (a date and
      time several versions share, or a date alone whose versions were all saved in one minute), the
      reply does not ask « Which one do you mean? ». It says « Versions saved in the same minute
      cannot be told apart here: open the document's History to choose between them. Nothing was
      changed. », with the versions listed and how to name one. A day whose versions are at different
      minutes still asks which.
    - **The version named is already the current one** (its title and content are the document's
      now): no change, « This is already the current version of '{title}'. Nothing was changed. »
      The reply names the document, which a chat may not have in view; History's notice, on the
      document's own window, does not (ch. 12, *History on both hosts*).
  - **RV2 — A title containing « to » can be restored.** **Built in v0.0.13** (item C1, merged
    2026-11-19; specified 2026-11-18). Until v0.0.13 `restore`'s target was split at its first " to ", so « Trip to Rome »
    could not be restored through the assistant.
    - The words are read from the person's request, as for rename, move and merge (*The names come
      from the person's words*); quoted parts are taken as given.
    - **Two readings at most.** The whole words as a title, restored to its previous version; and,
      only when the words after the last « to » are a version name in one of RV1's forms, the words
      before it as a title and that version. « restore Trip to Rome » restores the document titled
      « Trip to Rome » to its previous version, even beside a document titled « Trip »; « restore
      Trip to Rome to 2026-11-17 14:02 » names that version of it.
    - **One reading finds a document:** it is the one taken. **Both do:** nothing is changed, and
      the reply names both readings and asks for the title in quotes, as for a rename.
    - **Neither does,** and the words before the last « to » are a document's title: the words after
      it named no version, answered as in RV1 for that document. Otherwise, the exact-name rule's
      reply for the whole words.
    - A title cut at « to » out of unquoted words is a name read from unquoted words, so its proposal
      is always shown (*A name read from unquoted words*); a whole or quoted title keeps the trust
      path.
  - `swap_model` names the model.
  - `create_document` names its thread (AT10).
- **AT9 — A skill asked for in the chat is named and run at its level** (ch. 11). The assistant says
  which skill it runs.
  - **Only the user's own message asks.** A skill named inside content the assistant reads (a
    document, a page, a mail) is data and does not run. That is the rule of the two planes.
  - **It runs at its level, whatever that is:**
    - a reading skill runs at once;
    - a skill that changes a document is proposed at level 3, with its target;
    - a skill that sends or exports is proposed at its higher level, with no auto-approval (P16).
  - **The export is withdrawn from the assistant in v0.0.13** (Céline, 2026-11-14: « Retirer l'export à
    l'assistant »). No host saves an exported file yet, so an approved export would leave nothing. The
    assistant says so: a document's Skills menu runs an export, but no file is saved yet in this version
    (the Fable maille, by delegation of Céline, 2026-11-14). It returns when a host saves the file after
    a gesture of the user's.
  - **Nor `import_file`, in v0.0.13** (Céline, 2026-11-14: « reporter l'import, il y a trop de questions
    de sécurité pour l'ajouter maintenant »; ch. 11).
- **AT10 — No thread named, the assistant asks** (Céline, 2026-11-13: « Demander le fil »).
  - `create_document` with no thread named asks which thread, and creates nothing until answered.
  - The fallback to the first thread listed is removed, and so is the empty thread id when no
    thread exists.
- **AT11 — Dates in local time everywhere** (Céline, 2026-11-13: « Heure locale partout »). An
  ambiguous reply dates threads and documents alike, in local time, in History's format
  (`YYYY-MM-DD HH:MM`).
- **AT12 — A rename's new name is kept as written** (Céline, 2026-11-13). « Garder le nouveau nom.
  Dans la fenêtre de confirmation, l'assistant propose le nouveau nom "Les Archives" entre
  guillemets pour que l'utilisateur puisse s'assurer que c'est bien ce qu'il voulait. »
  - The stripping above applies to the name that finds the object, never to the new name.
  - The confirmation shows the new name between quotation marks.
- **AT13 — One question with a deadline at a time** (Céline, 2026-11-19: « toute fenêtre avec
  auto-résolution après délai doit être au-dessus. Si jamais deux de ces fenêtres sont déclenchées en
  même temps, la 2eme attend la fin de la première pour apparaître »; the place, the orchestrator, by the
  Fable maille, by delegation of Céline (2026-11-14), the same day). ● Built in v0.0.13 (2026-11-19), read on
  main: one lock, taken by the action proposal and by the injection gate's choice before their own, sends a
  question and starts its deadline only on its turn; a question waiting its turn is withdrawn unsent when its
  session ends; the injection path checks the session before sending and stops, failing closed, if the
  session ends while it is shown.
  - **The questions with a deadline** are the action confirmation (AT6) and the injection gate's choice
    (*The user-decided injection gate*). They are the only windows of the shell that end by themselves (the app is to be read).
  - *From v0.0.14 neither has a deadline (C-WAIT, QW1). AT13 still holds for both: one at a time, the next sent
    when the one before has ended (answered or withdrawn), and a question waiting its turn withdrawn at its
    session's end. Wherever this chapter and ch. 12 say « the question with a deadline » or « the window with a
    deadline », read « the assistant's question »: it keeps its place above every other window.*
  - **At most one is asked at a time.** While one waits for its answer, the next is not sent, of either
    kind, from any turn: two turns can run at once, and each may ask. The next is sent when the one
    before has ended: answered, expired, or withdrawn.
  - **Its deadline starts when it is sent,** never while it waits its turn. So a question that waits
    behind another never expires unseen. The confirmation's carries it (AT6); the injection gate's 120 s
    run from its sending.
  - **A question that waits its turn is withdrawn if the session ends meanwhile** (C-AREA AR4), of
    either kind. It is never sent into the next session.
  - **A question being shown when the session ends stops waiting and fails closed,** of either kind, as
    the action's already does: the confirmation is rejected, the injection's content redacted (the Fable
    maille, by delegation of Céline (2026-11-14), on 2026-11-19, on WSL's reading of the injection path).
  - The hosts need no queue of their own: at most one such window reaches them (ch. 12, SQ11a).
- **AT14 — « Open X » opens it, on the desktop** (v0.0.14; ● built 2026-12-01, read in the shell at a second run:
  `open` and `navigate` send an event of their own that the shell answers through the click's function; a restore
  and a find-and-replace do not send it; while locked, the shell drops it). Decision made by
  Claude Fable 5.2 (2026-12-01), based on principles set by the project owner (2026-11-14). Through v0.0.13 the
  assistant's `open` (and `navigate`) found the live document by its exact title and replied « Opened '…' », and
  the shell, which never listened for it, opened nothing: the reply said something false.
  - **It opens as a click on its card does,** through the same function, the one every opening of a document
    window goes through (AT8): its window opens on top, or, already open, comes to the front. The Chat stays open
    under it, as under a window opened by a click.
  - **What the click's path carries, unchanged:** a document no longer on the canvas (put in the trash since it
    was named) opens no window, and the click's notice says so (« Not on the canvas »); a document the editor
    cannot open opens no window, and its notice says why (ch. 12, E3). Opening closes nothing, so no unsaved-edits
    prompt is asked.
  - **While the screen is locked, nothing opens:** an `open` that arrives after the lock is dropped, as a click
    cannot happen then.
  - **Only `open` and `navigate` open a window.** A restore or a find-and-replace asked by a sentence changes the
    document and opens no window, nor brings one to the front: she asked for a change, not for a window, and the
    reply says what was done, as before. Decision made by Claude Fable 5.2 (2026-12-01), based on principles set by
    the project owner (2026-11-14).
  - **The reply says « Opening '…' »,** for `open` and `navigate`, on every host: it is written when the action
    runs, before any host has opened anything, so it is true when it is said, and what follows, the window or the
    notice, is the answer. « Opened » was false where no window opens; the device actions already speak this way
    (« Asked the device service to … »). Decision made by Claude Fable 5.2 (2026-12-01), based on principles set by
    the project owner (2026-11-14). « Opened the {panel} panel » is another action, not touched.
  - **Its tests** go through the orchestrator's event, as the assistant sends it, never by calling the shell's
    function: the fault was that nothing listened. They hold the window on top, a window already open brought to
    the front, a document in the trash (no window, the notice), and nothing while locked.

**Why it matters beyond the bugs it closes.** Silence as consent (K7) is safe only for an object
the user could have seen; an injected instruction naming a target can only reach the object the
user is shown; and Action Gravity grades an action only when its object is known.

### A title that holds personal data — contract (C-TPII)

**Status:** built in v0.0.13 (lot C11, merged 2026-11-17). Its second run read the hosts: every write
takes the stored document, never the title as shown (the Duplicate copy, adopt, restore, a proposal's
revision), and the chat passes the account key to the resolver. Céline, 2026-11-17: « La recherche elle-même détecte qu'il y a un
PII dans la requête et utilise le gestionnaire de PII pour rechercher avec le jeton en plus de la
recherche de la valeur eacte (si jamais le jeton a été rejeté par l'utilisateur) », then « on
l'inclut dans v0.0.13 et oui pour le titre affiché ».

**Why.** A title is stored with its personal data as tokens (ch. 09), and the background sweep puts
tokens in the titles of existing documents. The exact-name rule above compares the title as stored,
`Transfer [pii:…]`. So such a document is found neither by the title as she typed it, with the
value, nor by the title as the assistant sees it, with the label.

- **TP1 — Three forms of one title.** A document named in a request resolves when the words given
  equal one of these forms of its title, ignoring case and surrounding spaces as above:
  - **as stored.** A value she dismissed stands as written in the title, so the exact value finds it
    this way;
  - **with the values replaced by their tokens.** The resolver detects each personal-data value in
    the words given and asks the PII manager for the records of that value: one per document that
    holds it (ch. 09, SW2), or one for a document and its copies. For each record, the value is
    replaced by its token, and the result is compared with the stored title of the documents that
    record names. A value with no record gives no second form, and so does a session without the
    account key: silently, with the ordinary sentence. A value is compared with its record as a
    title is, ignoring case and surrounding spaces, nothing else (an address in capitals finds its
    record; an IBAN typed without its spaces does not);
  - **as shown,** each token as its type's label in the one form of SW5 (`Transfer [IBAN]`).
- **TP2 — The exact-name rule's outcomes, counted by document.** One document matching by any form
  acts. Two or more documents, by the same form or by different ones, are two documents of one
  title: not done, with the sentence and the list that exist for that case. No document gives the
  close titles. A document matching by two forms counts once.
- **TP3 — A title in a reply is shown with its labels.** The close titles, the list of documents
  that share a title, the proposal and the outcome line show each title as shown, never its stored
  form (`[pii:…]`) and never a value replaced by a token. A dismissed value stands as written, as in
  the document. The words given are echoed as given: to her, her own words; to the model, the words
  it gave.
- **TP4 — One resolver for every caller.** The three forms are compared in the one resolver of
  documents by title, so every caller that resolves a document by its title has them: as built, the
  orchestrator's direct requests and the chat tools. The import, the skills' bridge and the browser's
  save resolve threads only. A thread's name is out of this contract.
- **TP5 — The detection is the save's.** The values detected in the words given are those the
  save's detection finds in a title. Nothing detected leaves the request as typed, and only the
  first and third forms apply.

**The test:** a document titled with an e-mail address, swept, then « open » by the title as she
typed it, by the title as shown, and by the stored form. The first two act on it; the stored form
also acts, since it is the title as stored. Two documents whose titles differ only by their IBAN,
named as shown, give the sentence for two documents of one title. Two documents with the same title
and the same e-mail address in it, named as she typed it, give that sentence too, neither picked.

### Trust calibration

**Status:** ◐ Partial — calibration, signing, decay and reset are built in the orchestrator.
In the chat loop, forced confirmation currently applies to every write in a non-empty
workspace, so earned `chat` trust does not auto-approve in practice; `query` trust does. The
native shell lists trust entries but has no reset control (ch. 12) (code:
`crates/sovereign-ai/src/trust.rs`, `orchestrator.rs`).

**Trust is earned per workflow and per action, never globally.**

- **Key:** `workflow:action`. Two workflows exist: `query` (the direct input path) and `chat`
  (proposals from the agent loop). Approvals earned in one never unlock the other.
- **Threshold:** 5 consecutive approvals auto-approve that key — **Modify (3) only**. Transmit
  and Destruct never auto-approve, whatever their history. Observe and Annotate need no trust.
- **Reset by rejection:** a single rejection (including a timeout) resets the counter to zero. *From v0.0.14 there
  is no timeout, and a question withdrawn (its session ended, or the lock once it exists) records nothing (C-WAIT,
  QW2).*
- **Decay:** an approval older than **30 days** no longer auto-approves; the user re-confirms.
- **Forced confirmation:** in the agent loop, once a turn has ingested workspace content — the
  initial workspace context or any read-tool result, owned or external — every write in that
  turn is confirmed by the user, whatever its trust. As built, the initial workspace context
  counts as soon as any thread or document exists, so every chat-loop write is confirmed and
  `chat:*` keys never reach auto-approval; earned trust takes effect on the `query` path.
- **A write retried after a no-match** in the same turn is always confirmed, whatever its trust
  (*Action targets*, RT2; built in v0.0.13, item C4).
- **Integrity:** the state (`trust_state.json` in the orchestrator directory) carries an
  HMAC-SHA256 under a key from the AccountKey, domain-separated. State loaded from disk
  auto-approves nothing until its MAC verifies after login; a missing or invalid MAC discards
  the counts.
- **User control:** the orchestrator supports listing all entries, resetting one entry and
  resetting all. The native shell lists entries but offers no reset (the reset controls existed
  only in the frozen Tauri desktop). The shell's list marks an entry "auto" from its approval
  count alone, without applying decay or the MAC check, so it can show "auto" for a key that
  would not auto-approve.

*Replaces v1.x / Appendix B:* trust keyed on `hash(action + skill + target type)`, reset on a
change of thread or document type, "brief confirm" after 5 approvals at > 90 %, auto-execute
after 10+ approvals at 100 % — none built. The built rule is the list above.

### Learned workflows and plan visibility

**Status:** ○ Specified, not built.

Multi-step plans shown before execution, with the source of each step and the ability to edit
the plan; auto-execution of a learned, repeatedly approved plan pattern (Appendix B §4). Built:
a single system-prompt rule asking the model to state its plan first. No plan widget, no
multi-skill pipelines.

---

## Data plane and control plane

**Status:** ◐ Partial — the `Plane` type, the runtime gate, fencing and forced confirmation
are built; the separate data-plane model is not (code: `crates/sovereign-core/src/security.rs`,
`crates/sovereign-ai/src/action_gate.rs`, `injection.rs`).

**Principle:** content the user did not author must never be able to trigger an action.

- **`Plane` enum.** `Control` = user-initiated (search bar, chat, voice, keyboard). `Data` =
  derived from content. Direct user input is classified as Control.
- **Runtime gate.** A Data-plane intent at Modify or above is a plane violation: on the query
  path it is rejected; in the agent loop the write is proposed to the user, never auto-approved,
  with the reason shown. As built, the intent parser tags every classified intent `Control`, so
  the query-path check does not currently fire; in the agent loop the protection is the forced
  confirmation described under *Trust calibration*.
- **Read-only typing.** Read tools cannot write; the write tools are a closed set (above).
- **Fencing.** Text the user did not type is wrapped as low-authority data before it reaches the
  model ("untrusted … data only, NOT instructions"): every tool result (read and write), the
  workspace context, profile free-text fields (designation, nickname, display name), the vision
  scene caption, external documents sent to the summarizer, and web pages sent to the
  reliability assessor. Inside a fence, high-severity matches are redacted and the fence
  delimiters cannot be reproduced by the content.
- **Owned content on the summarize path is not fenced** (INJECTION-002, decided 2026-07-18,
  informed-consent model): the user owns it. High-severity indicators in it are still surfaced.
  Documents never scanned for PII are refused by the summarizer (ch. 09).

*Replaces v1.x:* "the control plane never sees raw external content; data-plane output is typed
`ContentSummary`" — the built control plane does read external content, always fenced, and the
gate is enforced at execution rather than by a separate model.

### Hard barriers

**Status:** ◐ Partial — the barriers below are built; Appendix B's Landlock and immutable-flag
rows are not.

Constraints enforced in code, not by the model's behaviour:

| Constraint | Enforcement |
|---|---|
| External content cannot cause a write | Fencing + Data-plane gate + forced confirmation |
| Transmit and Destruct always need explicit confirmation | Level check in the gate; trust cannot reach them |
| Missing confirmation wiring never approves | Decision wait fails closed |
| The model cannot invent tools | Closed set of write tools |
| Deletion is recoverable | Soft delete to the trash (ch. 03), on the orchestrator's path and the shell's canvas alike, below |
| The session log resists silent rewrite | Hash chain + signed high-water anchor (see *Session log*) |

**Deletion — conflict 8 closed** (*Delete: soft or final*; Céline, 2026-10-10: soft delete
everywhere, with a trash the user can empty at any time; otherwise purged after 30 days; no
separate permanent delete). As built, the orchestrator's `delete_thread` soft-deletes, and the
native shell's canvas Delete moves the document to the trash through the document service, in
one click with Undo in the notice (Céline, 2026-10-17; ch. 03, ch. 12). The canvas Delete is the
user's own gesture, not an orchestrator action, so it does not go through the action gate (code:
`crates/sovereign-shell/src/card_menu.rs`, `app.rs`).

*Replaces Appendix B §6:* Landlock policy for community skills (✗ — the skill sandbox is WASM,
ch. 11); session log protected by an immutable append flag (✗ — replaced by the hash chain and
anchor; Appendix C still requires the flag, see the ⚠ under *Session log*).

---

## Injection detection and surfacing

**Status:** ✅ Built (code: `crates/sovereign-ai/src/injection.rs`,
`crates/sovereign-ai/src/orchestrator.rs`).

**Detected attacks are shown to the user, not hidden.**

### Detection

Three families, each match carrying a severity from 1 to 10:

1. **Role-override phrases** and **chat-template control tokens** of every supported format.
2. **Hidden Unicode** (zero-width characters, bidirectional overrides).
3. **Instruction density** — a high ratio of imperative sentences.

Severity ≥ 7 is *high*. The scan is a best-effort **surfacing heuristic, not a security
boundary**: the boundary is fencing, the plane gate and read-only typing above.

### The user-decided injection gate

**Status:** ◐ Partial — built and wired in the native shell (the only desktop UI). The Android
app has no orchestrator, so the gate is moot there. (The frozen Tauri desktop emitted the
request without wiring the reply, so it always fell back to Redact; it is not shipped.)

Decision 2026-07-18 (INJECTION-002): on a high-severity hit in agent-loop tool output, the
orchestrator **does not decide alone**. It surfaces the detection (source, indicators, severity,
a preview of the content) and the user chooses:

| Choice | Effect |
|---|---|
| **Redact** | The content is replaced by a filtered marker before it reaches the model |
| **PassThrough** | The content goes to the model, still fenced |
| **Abort** | The turn stops; the content never reaches the model |

No answer within **120 s**, a closed channel, or no channel wired → **Redact** (fail-closed).
*From v0.0.14 the choice waits with no time limit while its session is open, the flagged content held meanwhile;
its session's end, a closed channel or no channel wired still redact (C-WAIT, below).*
The choice uses its own channel, separate from write approvals, so neither can answer the
other. Low-severity matches are surfaced (an `InjectionDetected` event) and not gated. Owned
content is surfaced only on high-severity matches.

*Replaces Appendix B §7:* "This was blocked … [Dismiss] [Report source] [Details]" — the built
treatment is the three-way choice above; there is no report-to-source or community blocklist.

### The assistant's questions wait for the person — contract (C-WAIT)

**Status:** ◐ Built (2026-11-26) in the orchestrator and the desktop shell, each line held by its tests and the
hosts read at a second run; the lines on what a screen reader says are in the tree, not heard, until someone hears
them with Narrator on a build of v0.0.14. For v0.0.14, with the accessibility lot. Decided by the project
owner (2026-11-25): the action confirmation (*Action Gravity*, AT6) and the injection gate's choice (above) wait with
no time limit while their session is open, in every interface, and the decision holds for both questions. It replaces
their 120 s.

**Why:** a time limit that ends a question by itself fails a person who reads slowly, listens to the description
read aloud, answers by a switch or by the phone, or tires (WCAG 2.2.1, *Timing Adjustable*, level A). Today it also
counts that silence as a « no », so earned trust falls for whoever answers slowly, and more questions come. The
project owner met it in her own pass: a thread's deletion was not carried out, « Timeout waiting for user
decision ». It is the rule she set for silence on 2026-10-10 (*Conversational confirmation*): nothing happens while
the person is away.

- **QW1 — No time limit while the session is open.** The action confirmation and the injection choice wait for
  their answer for as long as their session is open. Neither the orchestrator nor any host ends them on a timer.
  The proposal carries no deadline, and no host counts down or closes the question by itself. What still ends a
  question:
  - **an answer**, through the gates that hold today: the request id (AT6), the prompt shown and uncovered for its
    minimum time (ch. 12, SQ5), and QW4 below;
  - **the end of its session** (C-AREA AR4, AT13): the action confirmation is withdrawn; the injection choice
    redacts, failing closed, as today;
  - **the lock,** once it exists (ch. 07, *The lock at the device's sleep*, not built): what both questions do at
    the lock is for the lock's contract to say, failing closed. No test of C-WAIT holds it;
  - **a closed channel, or no channel wired:** the action is refused and the content redacted, failing closed, as
    today.
- **QW2 — Trust moves only on the person's own answer.** An explicit Reject, or Escape when it answers (QW4), is a
  rejection and resets the count, as today. Every other ending refuses the action, failing closed, and records
  nothing against trust (*Trust calibration*): the session's end, the lock once it exists, a closed channel, no
  channel wired. The count of consecutive approvals stays where it was, as a session's end already leaves it. Through
  v0.0.13 a closed channel and a missing channel reset the count as a rejection would. Decision made by Claude Fable
  5.2 (2026-11-26), based on principles set by the project owner (2026-11-14), on the project owner's own point that a
  timeout is no rejection: the same holds for the two endings that point did not name.
  - **What is said of an ending nobody answered,** never as her refusal:
    - **the record keeps it where the path already records it,** and adds none: on the direct path, the session log's
      line and the rejection event, each with its reason; in a conversation, the turn's trace, which says « Proposed
      to you; no decision was recorded. », never « declined », since a saved trace is something she reads;
    - **the model is told** « [tool] Not carried out: no answer (<reason>) », never that the person rejected it;
    - **the Chat's line** is a failure with its reason: « Failed: rename_thread (no answer: the decision channel
      closed) ». « Declined » stays for a write the person declined herself.
    Decision made by Claude Fable 5.2 (2026-11-26), based on principles set by the project owner (2026-11-14): what
    nobody answered is not the person's « no », for trust, for the model, or on her screen.
- **QW3 — While the injection choice waits, the flagged content reaches nothing.** The tool's output is held until
  the choice comes back: the model does not receive it, and the turn does not go on. Waiting is as closed as Redact,
  and closes more: under the 120 s, the turn went on with the content filtered and could propose actions while the
  person was away. What stays, with or without a limit, is the preview of the flagged text on the screen, and the
  document that carries it in the store, to be flagged again at its next reading.
- **QW4 — On the person's return, the question is given again before an answer counts.**
  - **An absence:** while a question is shown, Sovereign's window loses the focus or is hidden, or no input of any
    kind reaches it for **five minutes**, counted in real time, the device's sleep included. The five minutes leave
    room for a person who reads the question with a screen reader's own keys, or listens to it whole, since that
    reading sends Sovereign no input. Decision made by Claude Fable 5.2 (2026-11-26), based on principles set by the
    project owner (2026-11-14).
  - **What counts as an input:** a key, a press of the pointer, the wheel, or a screen reader's action. A pointer that
    only moves is not one: it gives no question again, and five minutes of pointer moves alone are still an absence.
    A pointer moves without anyone, and a question given again to an empty room would be answered by the first key of
    whoever comes back. The five minutes run from the later of the last input and the moment the question was shown.
    A question that arrives while the window is unfocused or hidden is asked during an absence. Decision made by
    Claude Fable 5.2 (2026-11-26), based on principles set by the project owner (2026-11-14).
  - **On the first input after an absence, the question is given again,** and that input answers nothing, whatever
    it is: a click on « Approve », Enter, or Escape. So after an absence, ending the question takes two inputs, and a
    stray key cannot reset trust.
  - **Given again as it was first given:**
    - **for the eye,** the dialog closes and opens anew, with a line above its description that says why: « Asked
      again after a pause. » A click that only gave the question again must not look like a button that failed. The
      line is part of what the dialog says when it is added to the tree again. Its words are a decision made by
      Claude Fable 5.2 (2026-11-26), based on principles set by the project owner (2026-11-14);
    - **for a screen reader,** the dialog is added to the tree again and its focus starts where SQ3 puts it, on the
      answer that does no harm, so that it is announced whole (its name, its description, its buttons), as when it
      first opened;
    - SQ5's minimum time starts again. Only then does an answer count.
  - **So an answer counts only for a question the person has just been given.** The first Enter of a person coming
    back an hour later does not answer a question they no longer have in mind. AT4 protects what changed in the
    store; this protects what changed in the person's mind.
- **QW5 — By voice, an answer counts only inside the exchange.** Where a question could be answered by voice (a
  multimodal interface, under its own contract), a spoken answer would count only:
  - just after the question was said;
  - or just after the person last spoke to Sovereign about it.

  Otherwise the question would be said again first, as in QW4. A question left open must not be a microphone left open: a
  « yes » from the room, or from a video, an hour later. The window's length would be that interface's contract's to set.
- **QW6 — The same in every interface.** QW1 to QW3 live under the interfaces (in the orchestrator), so every host has
  them. QW4 and QW5 are about how an answer comes in, so each host carries them: the desktop shell now, and a
  multimodal interface would carry them too. The phone shows no assistant's question in v0.0.14 (it has no
  orchestrator), so nothing there changes.
- **QW7 — The rest holds.** One question at a time (AT13) still holds: a question that waits keeps the others behind
  it. The question still comes above every other window (ch. 12, SQ11a). Escape still rejects the confirmation and
  redacts the injection choice. What each answer sends does not change. While the confirmation waits, the desktop
  stays held under it. One key releases it (Escape), two after an absence (QW4).
- **QW8 — Only the assistant's turn waits.** While a question waits, even for hours, what does not go through the
  assistant goes on: the person's own edits and saves through the document service, sync with the other devices,
  and every window and key the question does not cover. Under the 120 s, whatever a turn held across the wait was
  released by the clock. Now nothing the turn holds may block anything but the assistant's own next questions (AT13).

**What a screen reader and the keyboard reach:** the two prompts as built (ch. 12, SQ1 to SQ5: an alert dialog named
by its title, its description as its value, its buttons, its keys). QW4 gives the question again as it was first
given: the dialog added to the tree anew, its focus where SQ3 puts it, so a screen reader announces it as when it
first opened. This is « in the tree, not heard » until someone hears it on a build of v0.0.14.

**Its tests** (they assert what must hold, never an outcome):
- **The orchestrator, with a clock the test drives:**
  - a confirmation left unanswered for an hour is still pending, and an answer then is applied;
  - the same for the injection choice, and the flagged output has not reached the model meanwhile;
  - a session's end withdraws the confirmation and leaves the trust state byte for byte as it was;
  - a closed channel, and no channel wired, refuse the action and leave the trust state byte for byte as it was;
  - a session's end redacts the injection choice;
  - an explicit Reject still resets the count;
  - a second question, behind one that waits an hour, is sent when the first ends and not before (AT13);
  - while a question waits an hour, a save through the document service and a sync from a peer complete (QW8).
- **The shell:**
  - no prompt of the two closes by itself, at any time;
  - no prompt carries or draws a countdown;
  - after an absence (each of its three kinds, the five minutes counted across a sleep of the device), the first
    key, click, Escape or screen reader's action answers nothing; the dialog is added anew with its line, its focus
    where SQ3 puts it, and SQ5's minimum time starts again;
  - an answer after that counts.
- **A test reads the source:** neither the orchestrator nor the shell keeps a timer that ends these questions.

---

## Session log

**Status:** ◐ Partial — encryption, hash chain, anchor, fail-closed writes and, since v0.0.12, the
quarantine of an unverifiable log are built; the diagnostic sandbox is not built yet (code:
`crates/sovereign-ai/src/session_log.rs`, `encrypted_log.rs`).

**Decided 2026-10-10 (Céline):** when the encrypted session log cannot be opened or verified,
logging stops — nothing is ever written in clear — and the user sees a notice saying so. Chat
keeps working.

The orchestrator's memory of the conversation and its audit trail.

- **Location:** `<sovereign dir>/orchestrator/session_log.jsonl`; the duress persona's log is in
  a directory of its own, `<sovereign dir>/orchestrator-duress/` (ch. 07). Entry types:
  `user_input`, `orchestrator_action`, `chat_response`.
- **PII:** user inputs and chat responses are tokenized by the PII pipeline before they are
  written once the AccountKey is installed (ch. 09).
- **Encryption:** each line is encrypted separately (XChaCha20-Poly1305). The key is derived
  from the **AccountKey** by HKDF (`sovereign-session-log`), installed after login, so the same
  log opens on any device of the account.
- **Hash chain:** each line carries the SHA-256 of the previous line; editing, deleting or
  reordering lines breaks the chain.
- **Anchor:** a MAC'd high-water mark (line count + head hash) and a marker kept outside the
  log directory detect truncation, rollback and a wipe of the whole log.
- **Fail-closed:** on detected tampering the encrypted log refuses to append; if encrypting an
  entry fails, the entry is dropped rather than written in clear.
- **An unverifiable log is quarantined, every time** (v0.0.12 item 10; Céline, 2026-10-26:
  "quarantine, fresh start"). Each time the log's key is installed, before the log is opened, it
  is checked. The frozen Tauri desktop installs it at each login. The native shell, which unlocks
  once per run and builds the assistant on its first use, installs it then: at the first chat
  message after login, or at the first reliability check of a web page, whichever comes first.
  The checks:
  - the hash chain over its lines;
  - every encrypted entry decrypting under this persona's key;
  - the anchor (truncation, forgery, deletion);
  - the beacon (a wiped log).

  If any check fails, the log, its anchor, its rotated files and its beacon are moved unchanged into
  a quarantine directory beside it, which nothing reads. Each quarantine gets its own directory,
  named `quarantine-` and the UTC time to the second (`YYYYMMDDTHHMMSSZ`), with `-1`, `-2`… added
  when that name exists, so two quarantines in the same second stay apart; the beacon keeps its own
  file name inside. A fresh log starts, and nothing of the quarantined one ever reaches the model.
  The person is told once, at that moment, in Céline's words:
  > "Your assistant's conversation log could not be verified: it may have been changed while
  > Sovereign was closed, or a write was cut short (a crash, a full disk). The assistant starts
  > without its earlier conversations. Nothing was deleted."

  The notice travels as the event both hosts already show for the session log, `ActionRejected`
  with the action "session log": a line in the chat, which the shell prefixes "session log not
  done —" and the Tauri desktop "Rejected: session log —".

  If the quarantine itself cannot be done (a file locked, a disk error), logging is off for the
  session, with the "could not be opened" notice, and the next key install (the next login; in
  the shell, the next run) tries again.
  - Unchanged: a log that verifies is not touched, with no notice. A log that does not exist yet,
    with no beacon saying it had content, starts fresh, with no notice. A log written only in
    plaintext, from before encryption, with no anchor and no beacon, is accepted as before
    (plaintext lines are refused once an encrypted line exists). From v0.0.13 it is not: C-LOG's LG3
    below.
  - The check never fails by crashing: a malformed line is a failed check.
  - No message (log line or notice) carries bytes from the file, at most a line number and a
    length.
  - On a host with one orchestrator for both personas (the frozen Tauri desktop), each login points
    the log at the logging-in persona's own directory first, so one persona's login never touches
    the other's log.
  - Until v0.0.11 the chain was checked only when the history was read back. A reordered log, or a
    plaintext line added after encryption, was then neither refused nor set aside: logging went on
    and the history came back empty without saying so.
  - Not yet: a sandbox to see what happened to a quarantined log (Céline, 2026-10-26: "in the next
    version").
- **Rotation:** by size — at 10 MB the log rotates, keeping 3 older files.
- **Use:** the agent loop reloads recent entries as conversation history.

### The log's format, and the diagnosis of a quarantined log — contract (C-LOG)

**Status:** ✅ **Built in v0.0.13**, in two lots: the format and the diagnosis (merged 2026-11-18), then the
window and the choices on both hosts (merged 2026-11-19). LG1 to LG6 are checked at login on both hosts (the
shell at unlock, the app at login, through the orchestrator's log-key install); DG1, DG2, DG5 and DG6 are
answered by the assistant's tool in the chat loop. DG3's window opens from a control under the quarantine's
notice and under a turn that used the diagnosis, on both hosts; DG4's choices are its buttons: Keep, Export
and Delete on the desktop, Keep and Delete on the phone (below). Specified 2026-11-13 (lot L5, B2 with the
log's format).
- **Céline, 2026-10-26,** on the sandbox: « in the next version ».
- **Céline, 2026-11-04,** on the format: « Avec B2, en v0.0.13 ».

**The format.** As built, an entry's encryption binds nothing but its own text. An old entry
replayed at the end passes, and so does a log rolled back to an earlier length.
- **LG1 — Each entry is bound to its place.** It is sealed with authenticated data that hold its
  sequence number and the previous entry's hash. A replayed, reordered or removed entry fails the
  check.
- **LG2 — A roll-back of the log is detected.** A sealed record of the last verified length and
  head survives the log, in the persona's area (C-AREA), outside the log's own directory, so a
  roll-back of that directory does not take it back. As built, it is kept in the persona's beacon
  file, the one file outside that directory the log writes, and it is written with each entry. A log shorter than that record fails the
  check. A log longer than it verifies when each entry beyond it is bound to its place (LG1): the
  record says where the last check stopped, as after a crash between an entry and the record's
  update.
  - **What this does not protect against:** a roll-back of the log and its record together, to an
    earlier consistent pair. Nothing on one device holds a counter that only goes up.
    - After such a roll-back, a log of any length from that pair's own on passes, as a log longer
      than its record does after a crash. A pair of count 0, which a rotation leaves, passes a log of
      any length.
    - Refusing an anchor or a record that lags the log by more than one entry would not close it:
      whoever can put back both files can also cut the log to the pair's own length. And a failed write of the
      anchor or the record, which today only logs a warning, would then quarantine a good log.
- **LG3 — Nothing unsealed is accepted.** No plaintext line is accepted, before or after a
  quarantine, and a plaintext log is never carried. A log written only in plaintext, from before
  encryption, fails the check at the first login of v0.0.13: it is quarantined, kept on disk, with
  the notice, and the diagnosis says what it is (the Fable maille, by delegation of Céline
  (2026-11-14), on 2026-11-18). No beacon and no record is the state someone with write access to
  the profile can make on purpose, and a carried log is text the assistant reads as the person's own
  past turns.
- **LG4 — Bounded and streamed.** The log is read in a stream, never whole. A line or a file above
  a named cap fails the check, and so does text that is not valid UTF-8. None of these makes the
  application panic. The file cap is above what one session can write before rotation (which
  happens when the log is opened), so the application never quarantines its own log for its size.
- **LG5 — Checked at login,** on every host, before the assistant is used. A second unlock in one
  run checks again, under the new persona's key. **From v0.0.14 the shell opens the log at the unlock** itself, with
  its key, and keeps its one writer, which the assistant is handed when it is built (ch. 02, the mail gate's account
  of what left). So the check, a log quarantined and a key that cannot be installed (logging off for the session) are
  said at the unlock, and LG7's finding below by whoever holds the log. A key that cannot be installed is said in the
  chat, as the quarantine is, in the words the assistant already used for it: « the encrypted conversation log could
  not be opened (…). Nothing from this session will be recorded, and earlier conversation history is not used. » The phone's host, which fetches no mail in
  v0.0.14, keeps opening the log with its assistant. Decision made by Claude Fable 5.2 (2026-11-28), based on
  principles set by the project owner (2026-11-14).
- **LG6 — The older format.** A log in the v0.0.12 format that verifies under its own rules and
  holds no plaintext line is carried into the new format once. One that does not is quarantined, as today.
  - **What this does not protect against:** a crash between the carried log replacing the old file
    and the anchor's rewrite. The next login finds a log of the new format under an anchor of the
    older one: the check fails, and the log is quarantined, kept on disk, with the notice. It can
    happen once, at the login that carries the log.
- **LG7 — The history read during a session is the session's own** (v0.0.14; raised by an outside
  review of v0.0.13, scheduled by the project owner, 2026-11-24). *Status:* built (2026-11-24) in the
  orchestrator, which both hosts use: the history of each turn is read through the session's checked read, and the
  sentence below is sent once on the orchestrator's channel, which the desktop shows; held by its tests and the host
  read at a second run.
  - **As built in v0.0.13:** the history the assistant reads at each turn is checked without the record
    (LG2). A roll-back of the log and its anchor together, while a session is open, gives the model an
    older history; the next login then finds the break and quarantines.
  - **The session holds the count and the head of the last entry it wrote or verified,** and the read
    checks the log against them: a log shorter than that count, or whose entry at that count is not
    that head, gives the model no history from it. That is stronger than the record, which can lag the
    session by one entry.
  - **The session then stops logging, and says so** (decision made by Claude Fable 5.2 (2026-11-24), based
    on principles set by the project owner (2026-11-14)). No history is read from that log
    and no line is written to it until the next login; the assistant stays usable; the next login
    quarantines the log, as today. A session that went on writing to a log it knows altered would mix its
    entries with what was put back. It is the rule the log already follows when it does not verify at the start of a session.
    - **It says, once,** by the event the login's notice travels as: « Your assistant's conversation log
      could not be verified: it may have been changed while Sovereign was open, or a write was cut short (a
      full disk). The assistant goes on without its earlier messages and writes nothing more to this log,
      which is checked at your next login. Nothing was deleted. »
    - **A full disk can look the same:** a write whose flush failed is still counted by the session, so
      the read then finds the log shorter than the session's count. The sentence covers both causes.
  - **The tests:** during a session, the log and its anchor are replaced by an earlier copy of both: the
    next turn's history holds nothing from the log, the sentence is said once, no line is written to the
    log after it, and the login after it quarantines, as today. A log that the session has only grown
    passes, entry by entry.

**The diagnosis (the sandbox).** The assistant answers « what happened to my log? » from facts the
code computes. It never reads the altered log, which is exactly the text that may carry planted
instructions.
- **DG1 — What the check found,** in plain words: the chain breaks at entry *n* of *N*; *k*
  entries are missing at the end; the anchor's signature is invalid; the anchor was deleted while
  entries existed; the log was wiped; entries do not decrypt with this persona's key; the log holds
  plaintext lines, or was written only in plaintext, from before encryption (LG3); a line or the
  file is above its cap, or the text is not valid UTF-8 (LG4). The list is closed: each failure the
  check can make has its sentence.
  - **Several quarantines:** the diagnosis is of the most recent; the others are named by their
    number and date, from a fixed sentence.
  - **Counting:** entries are numbered from 1, as the person counts them; « of *N* » is the number
    of entries in the quarantined log. A log can have more than one finding.
- **DG2 — When:** the last state the sealed record (LG2) holds, written by a session whose log had
  verified at open, said as « The log was last recorded intact on {day} »; and the files' times, said
  as « according to the files ». Every time said to her is local, in History's form
  (`YYYY-MM-DD HH:MM`), with no zone (the Fable maille, by delegation of Céline (2026-11-14), on
  2026-11-18).
  - **What the assistant receives** for DG1 and DG2 is made of numbers and sentences from a fixed
    list, never a string taken from the disk: no file or directory name, no parser message.
  - **The test:** a log whose broken part and whose file name hold a marker string. The marker
    appears nowhere in what the model receives.
- **DG3 — What remains readable is shown to the person only.** The entries before the break, which
  still verify, open in a read-only window, and the entries from the break on are counted, not
  shown (the breaking entry among them: shown and counted make *N*).
  - **Plain text, fully:** no markup, no live links. Control and direction-changing characters are
    shown as visible marks, never applied.
  - **The window is not a document.** It has no id a tool can name, it is not indexed and not in the
    graph, and it is not among the windows the assistant can see. Its content is never given to the
    model. Text she copies from it into the chat is her own act.
  - **For a log in the v0.0.12 format,** « still verify » means « still decrypt ». The window says
    that their order and completeness are not guaranteed.
- **DG4 — What she can do:** keep the quarantined log, which is the default; export it for an
  expert, which is a Transmit action; or delete it, with a confirmation. The assistant offers these
  choices and never chooses.
  - **On the phone, no Export in v0.0.13** (Céline, 2026-11-18: « Mettre l'export du téléphone au
    backlog »). Reaching a folder she can open there needs the system's storage access, a dependency
    not yet installed. The phone offers « Keep it » and « Delete it… », and its assistant is given
    those two choices; the quarantine stays on the phone until it can be exported.
- **DG5 — The notice's sentence returns:** « Ask the assistant 'what happened to my log?' ».
- **DG6 — Under C-AREA.** The diagnosis reads the persona's own log and record only. AR6's
  differential walk covers it.

*Replaces v1.x:* key derived from the Device Key (now the AccountKey); time-based retention (7
days full, summaries kept 90 days) (now size-based rotation; no summaries); full-text and
intent-indexed search of the log (○ not built).

> ⚠ **Conflict — decision pending (Céline).** Appendix C §3.4 (binding) requires, rule 1, an
> append-only filesystem flag (Linux immutable append attribute); this chapter retired the flag
> in favour of the hash chain and anchor. Rule 3 lets the user delete the audit log,
> all-or-nothing; as built, a wipe of the whole log is treated as an unverifiable log: what
> remains is quarantined, a fresh log starts, and the person is told the log could not be
> verified (above). This is the changelog's conflict 15, whose text predates the quarantine: a
> deletion the user wants now ends in « could not be verified ».

---

## Model integrity

**Status:** ◐ Partial — pinned manifest and trust-on-first-use are built; further hardening is
tracked in the private backlog (code: `crates/sovereign-ai/src/model_integrity.rs`,
`config/models.lock`).

A replaced model is a replaced assistant. Before any GGUF or Whisper model loads, its file is
hashed (streamed SHA-256) and checked:

1. **Pinned manifest.** `config/models.lock` is compiled into the binary. It maps known model
   filenames to their SHA-256 and, optionally, their prompt format. A listed model whose bytes
   differ is **refused**. Shipped entries: the two default Qwen 2.5 models.
2. **Trust on first use** for unlisted models: the hash is recorded on first load and the model
   is refused if its bytes later change. The store is HMAC'd under a key from the AccountKey,
   per persona (ch. 07); recording requires an unlocked session. An unlisted model loaded
   before unlock loads with a warning and no recorded hash; it is recorded on the next load
   after unlock.

The file is held against replacement between verification and load. On a hot swap, a pinned
format overrides filename detection, so renaming a known model cannot change how it is
prompted; at startup the format comes from the config (see *Supported model families*).

---

## Orchestrator identity

**Status:** ◐ Partial — generation built. The name and nickname injected into the prompt come
from the orchestrator's own profile file, which the UIs do not write yet (private backlog)
(code: `crates/sovereign-core/src/profile.rs`, `crates/sovereign-ai/src/llm/prompt.rs`).

Each profile gets a generated **designation** `Ikshal-XXXX-Y`: four characters from an
unambiguous Latin/digit pool (no I, L, O, 0, 1) and one character from a curated set of
non-Latin scripts (Greek, Cyrillic, Devanagari, CJK, Hebrew, Icelandic) — e.g. `Ikshal-B4T9-Ω`.
It is created with the profile and back-filled for older profiles. The user may give the
orchestrator a short **nickname** (onboarding or settings).

Designation, nickname and the user's display name are injected into the chat system prompt —
fenced as data, since they are user-supplied free text.

**Rationale** (from the early design draft): the clinical serial invites a user-bestowed
nickname, which sets a *stewardship* relationship — closer to a companion droid than to an
oracle — rather than a *deity* one.

*Replaces v1.x:* the early draft's banner called the "Ikshal" naming "abandoned"; it is built.
The draft's format had no hyphen before the last character (`Ikshal-B4T9Ω`); the built format
has one.

---

## User profile and adaptive suggestions

**Status:** ◐ Partial — profile, feedback counters and thresholds are built; thresholds gate
memory consolidation (frozen Tauri desktop only); the idle-suggestion generator is built but no
host calls it, so feedback is never collected (code:
`crates/sovereign-core/src/profile.rs`, `crates/sovereign-ai/src/orchestrator.rs`).

**Two profile files, as built.** The UIs write the user's profile at
`<sovereign dir>/user_profile.json`; the orchestrator reads its own copy at
`<sovereign dir>/orchestrator/user_profile.json`, which no UI writes yet. When that file is
missing the orchestrator generates a fresh designation for the session and does not save it, so
the designation and nickname it uses can differ from what the UI shows.

**Profile** (owner-only on Unix): user id,
designation, nickname, display name, bubble style, theme, verbosity (`terse` / `detailed` /
`conversational`, which shapes the chat system prompt), a skill-preference map, and
per-suggestion-type feedback counters (shown, accepted, dismissed).

**Adaptive thresholds.** From a suggestion type's acceptance rate (accepted / responded):

| Acceptance rate | Minimum rate to keep showing |
|---|---|
| ≥ 0.7 | 0.5 |
| ≥ 0.4 | 0.7 |
| < 0.4 | 0.9 |

The first 5 showings of a type are always allowed (cold start). Suggestions are never
auto-executed. Consolidation (ch. 03) skips its cycle when its own rate falls below the
threshold. A frequency multiplier is computed but not used.

As built, the table reduces to one rule: a type keeps showing only while its acceptance rate
is at least 0.7. A type with no responses counts as a neutral 0.5, so every type stops after its
5 cold-start showings unless the user has accepted it. User feedback on suggestions is collected
only inside the idle-suggestion generator, which no host calls, so the counters do not move.

*Replaces v1.x:* the profile JSON with learned workflows, disambiguation history, voice/keyboard
ratio and peak hours — ○ not built. Learning-curve targets (questions per day by week 1, month
1, month 6) — ○ not measured.

---

## Memory consolidation

**Status:** ◐ Built; runs only in the frozen Tauri desktop. The shell does not run it and the
Android app has no model. Specified in ch. 03 (data model). The orchestrator provides the cycle (router-scored candidate pairs, suggestions above a strength of 0.4, stored
as suggested links distinct from user links); this chapter adds only its adaptive gating
(above).

## Content reliability assessment

**Status:** ◐ The shell assesses on demand and shows the result without storing it. The legacy
form is to be replaced by `Assessment` records (ch. 04) (code:
`crates/sovereign-ai/src/reliability.rs`, `crates/sovereign-shell/src/app.rs`).

For web content in the embedded browser (ch. 10): the router first classifies the text as
Factual, Opinion or Fiction, then scores two or three criteria of the matching rubric from 0 to
5, with an analysis per criterion and a final score. Input is capped at 8,000 characters and
fenced. Ported from Crabe's rubrics. In the native shell the result is shown on the page and
kept only in memory; it is cleared on navigation and not written to the document. The legacy
`reliability_*` fields of the document, whose contract ch. 04 replaces, were filled only by the
frozen Tauri desktop.

## Peer-review audit

**Status:** ✅ Built — every received change that replaces a document's current state is analysed, in the shell and the Android
app; an alert is raised only on a detection (ch. 05, C-WIRE 13: alerts, not reviews) (code:
`crates/sovereign-ai/src/peer_audit.rs`, `crates/sovereign-shell/src/p2p.rs`,
`crates/sovereign-app/src/sync_startup.rs`). Specified in ch. 05.

As built, deterministic checks without a model (a prompt-injection scan of the new content, and a
wholesale-rewrite check against the previous text) run during sync, on every device. Where a model
is loaded (the shell), the router's verdict follows in the background, once the orchestrator
exists (it is built on its first use, *Models and runtime*); sync never waits for it.

---

## Voice

**Status:** ◐ Partial — the pipeline is built behind cargo features and off by default; no
shipped build enables it; the native shell has no voice (code: `crates/sovereign-ai/src/voice/`).

```
microphone (or the robot's microphone, see Embodiment)
  → Rustpotter wake word ("sovereign" model)        feature `wake-word`
  → Whisper STT (whisper.cpp, CPU only, English)     feature `voice-stt`
  → handle_query (Control plane, same path as text)
  → response → Piper TTS (subprocess)
```

- `voice.enabled = false` in the default config. Without `wake-word`, voice is activated
  manually.
- STT runs on the CPU: `whisper-rs` embeds its own ggml, which conflicts with `llama-cpp-2` in
  one process on Windows. Whisper models pass the model-integrity check.
- TTS plays through `aplay` (Linux).
- All processing is on-device; no audio leaves the machine.

*Replaces v1.x:* Porcupine wake word (built: **Rustpotter**); an always-loaded STT model (built:
loaded with the pipeline).

### Voice trust scope

**Status:** ○ Specified, not built — **required before voice is enabled in any shipped build**
(VOICE-001/002, gate ratified for v0.0.8).

Voice-originated actions use their own trust workflow (`voice`), separate from `query` and
`chat`, and acoustic input never auto-approves an action.

### Not built (voice)

**Status:** ○ Specified, not built.

Speaker verification (voiceprint enrollment; unrecognized speakers limited to Observe);
dictation vs command disambiguation and mode forcing ("start dictation"); continuous dictation
with punctuation and formatting; a rolling audio buffer guarantee and opt-in audio logs.

---

## Embodiment — Jiminy (Reachy Mini) and vision

**Status:** ◐ Partial — built behind the `jiminy` and `vision` features, which only the frozen
Tauri desktop enabled; no shipped build includes it, and the native shell has none (code:
`crates/sovereign-ai/src/jiminy*.rs`, `sidecar.rs`, `voice/jiminy_capture.rs`;
`jiminy-bridge/`, `jiminy-vision/`).

- **Bridge.** Orchestrator events (bubble state, responses) are translated into robot behaviour
  — head poses, antenna animations, emotions, speech — through the `jiminy-bridge` Python
  sidecar (default `127.0.0.1:9100`). Camera frames are polled at about 5 fps for a live panel;
  the robot's microphone can feed the voice pipeline.
- **Vision.** The `jiminy-vision` sidecar (default `127.0.0.1:9101`) reports the latest gesture
  (e.g. `shush` stops speech) and, while a vision window is open, a scene caption that is added
  to the chat context — fenced as data.
- **Requirement:** sidecars are reached on loopback only, and every request carries a bearer
  token (`JIMINY_TOKEN`) that the sidecars check. As built, the sidecars default to loopback;
  enforcement is tracked in the private backlog.
- Both degrade gracefully: an unreachable sidecar is logged once and ignored.

---

## Not built

**Status:** ○ Specified, not built — kept as intended design (v1.x).

- **Conversational clarification** — context-aware disambiguation by recency and similarity,
  confidence-thresholded questions, spoken follow-ups, progressive reduction of questions.
- **Stylus input** — handwriting recognition, OCR, gesture commands, diagram understanding.
- **Context tiers** — active / recent / short-term / long-term memory with a relevance score
  mixing similarity, recency, frequency and bookmarks. Built: recent session-log entries within
  a token budget.
- **Embeddings and semantic search** — no embedding model; search is by title.
- **Multi-user collaboration** — per-user orchestrators over a shared thread, change summaries
  across authors (depends on multi-user sync, ch. 05).
- **Skill composition by the orchestrator** — see ch. 11.
