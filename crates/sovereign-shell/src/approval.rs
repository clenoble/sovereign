//! Lot 0.7 (shell side) — approval hygiene for the action-confirmation and
//! injection-decision modals (review `05-orchestrator.md` item 2).
//!
//! An action decision is bound to its proposal (C-HOST AT6): the prompt keeps
//! the proposal's request id ([`DecisionSlot::open_bound`]), the answer carries
//! it ([`DecisionSlot::open_request`]), and the orchestrator applies a decision
//! only to the proposal with that id. The injection decision is not bound yet.
//! On top of that, the shell only ever sends an answer for the prompt the user
//! actually saw:
//!
//! - **No time limit.** Since v0.0.14 (spec ch. 08, C-WAIT; decided by the
//!   project owner, 2026-11-25) neither prompt closes by itself and nothing
//!   counts down: the orchestrator waits for the answer as long as the
//!   question's session is open.
//! - **Shown, and seen.** A click (or Esc) counts only for the prompt drawn on
//!   screen, and only once it has been on screen long enough to be read — a
//!   prompt that replaced another under the cursor cannot inherit the click
//!   aimed at its predecessor. A prompt given again after the person's absence
//!   (C-WAIT, QW4; [`DecisionSlot::given_again`]) counts that time again.
//!
//! Track A drains stale decisions on the orchestrator side; the two halves are
//! independent and each holds on its own.

use std::time::{Duration, Instant};

/// A prompt must have been on screen this long before an answer counts.
pub(crate) const MIN_VISIBLE: Duration = Duration::from_millis(400);

/// The line drawn above a prompt's description, and said before it, when the
/// prompt is given again after the person's absence (spec ch. 08, C-WAIT,
/// QW4). Its words: decision made by Claude Fable 5.2 (2026-11-26), based on
/// principles set by the project owner (2026-11-14).
pub(crate) const ASKED_AGAIN_LINE: &str = "Asked again after a pause.";

/// What to do with a user's answer to the open prompt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AnswerGate {
    /// Send it: it answers the prompt on screen, seen. The slot is closed.
    Send,
    /// No prompt is open.
    NoneOpen,
    /// The open prompt has not been drawn yet (it replaced the one the user was
    /// looking at, or was given again). Nothing is sent; the prompt stays open.
    NotShown,
    /// The prompt appeared too recently to have been read. Nothing is sent;
    /// the prompt stays open.
    TooSoon,
}

#[derive(Debug)]
struct OpenPrompt {
    #[cfg_attr(not(test), allow(dead_code))]
    id: u64,
    shown_at: Option<Instant>,
    /// The proposal's request id (AT6); `None` for a prompt opened by
    /// [`DecisionSlot::open`] (the injection modal).
    request: Option<sovereign_core::security::RequestId>,
}

/// One modal's lifecycle: at most one open prompt, which a newer one replaces.
#[derive(Debug, Default)]
pub(crate) struct DecisionSlot {
    next_id: u64,
    open: Option<OpenPrompt>,
}

impl DecisionSlot {
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// A prompt arrived at `now`. It replaces any unanswered one. Returns its id.
    pub(crate) fn open(&mut self, now: Instant) -> u64 {
        let _ = now;
        self.next_id += 1;
        self.open = Some(OpenPrompt { id: self.next_id, shown_at: None, request: None });
        self.next_id
    }

    /// C-HOST AT6: a prompt for the proposal `request_id`, arrived at `now`,
    /// with no deadline (C-WAIT, QW1). It replaces any unanswered prompt, as
    /// [`Self::open`] does. Returns its id.
    pub(crate) fn open_bound(&mut self, now: Instant, request_id: sovereign_core::security::RequestId) -> u64 {
        let id = self.open(now);
        if let Some(p) = &mut self.open {
            p.request = Some(request_id);
        }
        id
    }

    /// The frame drew the open prompt at `now` (first draw counts).
    pub(crate) fn mark_shown(&mut self, now: Instant) {
        if let Some(p) = &mut self.open {
            p.shown_at.get_or_insert(now);
        }
    }

    /// C-WAIT, QW4: the open prompt is given again, after the person's absence.
    /// It keeps its request; it counts as not shown until the next frame draws
    /// it, so SQ5's minimum time starts again.
    pub(crate) fn given_again(&mut self) {
        if let Some(p) = &mut self.open {
            p.shown_at = None;
        }
    }

    /// The user answered what is on screen, at `now`. See [`AnswerGate`].
    pub(crate) fn answer(&mut self, now: Instant) -> AnswerGate {
        let Some(p) = &self.open else { return AnswerGate::NoneOpen };
        let Some(shown_at) = p.shown_at else { return AnswerGate::NotShown };
        if now.saturating_duration_since(shown_at) < MIN_VISIBLE {
            return AnswerGate::TooSoon;
        }
        self.open = None;
        AnswerGate::Send
    }

    /// C-HOST AT6: the request id of the open prompt, the one an answer is
    /// bound to; `None` when no prompt is open, or when the open prompt is not
    /// bound to a proposal.
    pub(crate) fn open_request(&self) -> Option<sovereign_core::security::RequestId> {
        self.open.as_ref().and_then(|p| p.request)
    }

    /// The id of the open prompt, if any.
    #[cfg(test)]
    pub(crate) fn open_id(&self) -> Option<u64> {
        self.open.as_ref().map(|p| p.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // C-WAIT (spec ch. 08, v0.0.14; decided by the project owner, 2026-11-25): no prompt closes
    // by itself. Retired by its test author, 2026-11-26: `the_modal_closes_before_the_orchestrator_stops_waiting`,
    // `an_answer_after_the_deadline_is_never_sent` and `a_new_prompt_gets_a_fresh_deadline`, which held a
    // close at the deadline; their replacement is `app::c_wait_tests::no_prompt_closes_by_itself_at_any_time`.
    // What the last also held, a newer prompt replacing the older and answered once seen, stays held by
    // `an_answer_is_never_delivered_to_a_proposal_other_than_the_one_shown`.

    const SEEN: Duration = Duration::from_millis(600);

    #[test]
    fn an_answer_is_sent_once_for_the_prompt_on_screen() {
        let t0 = Instant::now();
        let mut s = DecisionSlot::new();
        s.open(t0);
        s.mark_shown(t0);
        assert_eq!(s.answer(t0 + SEEN), AnswerGate::Send);
        assert_eq!(s.answer(t0 + SEEN), AnswerGate::NoneOpen, "a double click sends nothing more");
    }

    #[test]
    fn an_answer_is_never_delivered_to_a_proposal_other_than_the_one_shown() {
        let t0 = Instant::now();
        let mut s = DecisionSlot::new();
        let a = s.open(t0);
        s.mark_shown(t0);
        // B replaces A before the next frame draws it.
        let b = s.open(t0 + SEEN);
        assert_ne!(a, b);
        assert_eq!(s.answer(t0 + SEEN), AnswerGate::NotShown, "the click aimed at A must not answer B");
        assert_eq!(s.open_id(), Some(b), "B stays open");
        // B is drawn; a click right away is still too soon to be B's.
        let tb = t0 + SEEN + Duration::from_millis(16);
        s.mark_shown(tb);
        assert_eq!(s.answer(tb + Duration::from_millis(50)), AnswerGate::TooSoon);
        assert_eq!(s.answer(tb + SEEN), AnswerGate::Send);
    }
}
