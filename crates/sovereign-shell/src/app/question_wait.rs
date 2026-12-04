//! The assistant's questions wait for the person (spec ch. 08, C-WAIT), the
//! desktop shell's side. Decided by the project owner (2026-11-25): the action
//! confirmation and the injection prompt wait with no time limit while their
//! session is open; nothing here closes them or counts down.
//!
//! **QW4, on the person's return the question is given again before an answer
//! counts.** While a question is shown, an absence is: Sovereign's window loses
//! the focus, or is hidden, or no input of any kind reaches it for
//! [`ABSENCE`], counted in real time with the device's sleep included. The
//! first input after an absence answers nothing: the question is given again
//! ([`App::give_question_again`]) as a new dialog, with
//! [`ASKED_AGAIN_LINE`](crate::approval::ASKED_AGAIN_LINE) before its
//! description, its focus where SQ3 puts it, and SQ5's minimum time started
//! again. The five minutes and the sleep counted: decision made by Claude
//! Fable 5.2 (2026-11-26), based on principles set by the project owner
//! (2026-11-14).
//!
//! **The clocks.** The app reads two: a monotonic one, for SQ5's minimum
//! time, and the wall clock, which keeps running while the device sleeps. Both
//! are the system's, moved further by [`App::pass_time`] in tests. An absence
//! counts the longer of the two, so a sleep is counted and a wall clock set
//! back does not hide the time that passed.

use std::time::{Duration, Instant, SystemTime};

use super::{shell_a11y, App, CONFIRMATION_BUTTONS};

/// QW4: this long without any input, while a question is shown, is an absence.
pub(crate) const ABSENCE: Duration = Duration::from_secs(5 * 60);

/// The app's two clocks, and what QW4 tracks of the person's presence.
#[derive(Debug)]
pub(crate) struct QuestionWait {
    /// Time added to both clocks (tests: the device awake).
    awake: Duration,
    /// Time added to the wall clock alone (tests: the device asleep).
    asleep: Duration,
    /// Sovereign's window has the focus.
    focused: bool,
    /// Sovereign's window is hidden (occluded or minimised).
    hidden: bool,
    /// The window lost the focus or was hidden while a question was shown,
    /// and no input has come since.
    away: bool,
    /// The last input, or the moment the question was shown if later: on both
    /// clocks.
    present_at: Option<(Instant, SystemTime)>,
}

impl Default for QuestionWait {
    fn default() -> Self {
        QuestionWait { awake: Duration::ZERO, asleep: Duration::ZERO, focused: true, hidden: false, away: false, present_at: None }
    }
}

impl App {
    /// The monotonic clock the prompts count on (SQ5's minimum time).
    pub(crate) fn question_now(&self) -> Instant {
        Instant::now() + self.question_wait.awake
    }

    /// The wall clock, which counts the device's sleep (QW4).
    fn question_wall_now(&self) -> SystemTime {
        SystemTime::now() + self.question_wait.awake + self.question_wait.asleep
    }

    /// Time passes for the app: `awake` with the device awake (both clocks
    /// move), then `asleep` in the device's sleep (only the wall clock moves).
    /// Real time moves them as well; this adds to it.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn pass_time(&mut self, awake: Duration, asleep: Duration) {
        self.question_wait.awake += awake;
        self.question_wait.asleep += asleep;
    }

    /// Sovereign's window gained or lost the focus (`WindowEvent::Focused`).
    pub(crate) fn window_focused(&mut self, focused: bool) {
        self.question_wait.focused = focused;
        if !focused && self.question_shown() {
            self.question_wait.away = true;
        }
    }

    /// Sovereign's window was hidden or shown again (`WindowEvent::Occluded`).
    pub(crate) fn window_hidden(&mut self, hidden: bool) {
        self.question_wait.hidden = hidden;
        if hidden && self.question_shown() {
            self.question_wait.away = true;
        }
    }

    /// Whether Sovereign's window has the focus and is shown: where an input
    /// is the person's, at the window.
    pub(crate) fn window_attended(&self) -> bool {
        self.question_wait.focused && !self.question_wait.hidden
    }

    /// One of the assistant's questions is shown.
    fn question_shown(&self) -> bool {
        !self.locked && (self.pending_action.is_some() || self.injection_prompt.is_some())
    }

    /// A question was just shown: she is present from now, unless the window
    /// is already away from her, in which case she has not seen it.
    pub(crate) fn question_opened(&mut self) {
        self.question_wait.present_at = Some((self.question_now(), self.question_wall_now()));
        self.question_wait.away = !self.window_attended();
    }

    /// An input of any kind reached the app (a key, a click, the wheel, the
    /// pointer, a screen reader's action). Whether it is taken here: the first
    /// input after an absence, while a question is shown, gives the question
    /// again and answers nothing (QW4). Any input counts as her presence.
    pub(crate) fn question_input(&mut self) -> bool {
        let now = (self.question_now(), self.question_wall_now());
        let absent = self.question_wait.away
            || self.question_wait.present_at.is_some_and(|(mono, wall)| {
                let awake = now.0.saturating_duration_since(mono);
                let real = now.1.duration_since(wall).unwrap_or(Duration::ZERO);
                awake.max(real) >= ABSENCE
            });
        self.question_wait.present_at = Some(now);
        self.question_wait.away = false;
        if absent && self.question_shown() {
            self.give_question_again();
            return true;
        }
        false
    }

    /// QW4: the question shown is given again, as it was first given: a new
    /// dialog (new nodes, so a screen reader announces it whole), saying why
    /// before its description, its focus where SQ3 puts it, and counting as
    /// not yet seen, so SQ5's minimum time starts again.
    pub(crate) fn give_question_again(&mut self) {
        if self.injection_prompt.is_some() {
            let focus = shell_a11y::DialogFocus::new(self.next_dialog_seq(), 0, crate::panels::INJECTION_BUTTONS.len());
            if let Some(p) = self.injection_prompt.as_mut() {
                p.focus = focus;
                p.asked_again = true;
            }
            self.injection_slot.given_again();
        }
        if self.pending_action.is_some() {
            let focus = shell_a11y::DialogFocus::new(
                self.next_dialog_seq(),
                shell_a11y::CONFIRMATION_REJECT,
                CONFIRMATION_BUTTONS.len(),
            );
            if let Some(p) = self.pending_action.as_mut() {
                p.focus = focus;
                p.asked_again = true;
            }
            self.action_slot.given_again();
        }
    }
}
