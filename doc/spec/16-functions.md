# 16 — Functions, and where each is reached

One row per function: one thing a person can have Sovereign do, whatever the interface. For each, where it lives
beneath the interfaces, and how each interface reaches it today.

**Status:** ◐ Partial — a reference, every cell read in the code on 2026-12-01 (v0.0.14 in development). It says what
the code does, also where that is « fails » or « by the pointer only »; a cell is never rounded up to what was meant.
What is planned is in the other chapters; when a cell and a chapter disagree, the chapter says what is intended and
the cell says what is built.

**Why it exists.** The project owner (2026-11-25): what matters is that every function is covered the same way by
every interface, and this table is to become the reference for where each function is available, on the desktop, on
the phone, and in any interface that may come, a multimodal one included. And, the same day, on the canvas: that the primary visual interface cannot
be navigated by keyboard or screen reader is expected; the point is not to force secondary modalities onto an
interface designed first for sight and the mouse.

**What it is not:** a list of gestures (panning and zooming belong to one interface), nor a contract. The contracts are
in the chapters each row names.

---

## How to read it

- **Where it lives:** the library that holds the function, so that a test can call it with no interface. Most rows
  name the **document service** (ch. 03), the **store** (ch. 03), the **assistant** (the orchestrator, ch. 08), the
  sync layer (ch. 05) or the key layer (ch. 07). **« In each app »** in bold means the behaviour lives in an
  interface today, written once for the desktop and once for the phone: a design rule says it should not (ch. 01,
  D16), and the row says where it does. 25 of the 66 rows have behaviour in an interface, wholly or in part.
- **Desktop:** the native desktop app (ch. 02, ch. 12). The hands: the **pointer** (a mouse or trackpad), the
  **keys**, and a **screen reader** (its actions on the accessibility tree). « Pointer only » is said where a
  function cannot be reached otherwise.
- **Phone:** the Android app (ch. 12, *Mobile UI*), by touch. « — » where the phone has no way to it.
- **By a sentence:** what the assistant does when a person asks for it in words, in the desktop's Chat. The assistant
  does not run on the phone for now (ch. 14, *Mobile*), so this column is the desktop's.

The desktop app that came before the native one (a web view, frozen since 2026-10-09, ch. 02) is not a column: it is
not what people use, and it is not shipped (ch. 02).

---

## Lanes

*A « lane » on screen is a « thread » in the other chapters.*

| # | Function | Where it lives | Desktop | Phone | By a sentence |
|---|---|---|---|---|---|
| L1 | next lane, previous lane, in creation order | the store's list of threads | screen reader (focusing a lane's label scrolls it into view); the keys pan the view | swipe between lanes; « Switch lane »; the overview strip's lane buttons | — |
| L2 | new lane | document service | pointer (right-click on a lane, or the « + » button, then « New lane »); keys and screen reader (focus a lane's label, the menu key, « New lane »); then the name: Enter creates (keys only: while it is on top, a screen reader's actions are dropped) | « + » › « New lane » | yes; also « split », which only makes an empty lane named « {name} (split) » and moves nothing |
| L3 | rename a lane | document service | pointer (double-click on the lane's label); screen reader (the label's « Rename thread » button); then the field: Enter saves, Escape cancels (keys only: while it is on top, a screen reader's actions are dropped) | — | yes |
| L4 | delete a lane (its documents go to the trash, ch. 03) | document service | — (by a sentence only) | — | yes |
| L5 | merge two lanes | document service | — (by a sentence only) | — | yes |
| L6 | undo a merge | document service | — (by a sentence only) | — | yes |
| L7 | reorder the lanes | not built | — | — | — |
| L8 | mark a milestone on a lane; list a lane's milestones | the store | — (by a sentence only; no milestone is drawn) | — (loaded, not drawn) | yes |

## Documents

| # | Function | Where it lives | Desktop | Phone | By a sentence |
|---|---|---|---|---|---|
| D1 | next document, previous document, in a lane's time | document service | pointer (the cards along the time axis) | scroll within the lane; each card is a button, newest first | — |
| D2 | new document | document service | keys and screen reader (focus a lane's label, the menu key, « New document ») | « + » › « New doc » (asks a title; the lane on screen) | yes (an empty document in a named lane) |
| D3 | open a document | document service | pointer (a click on the card) | tap a card; long press › « Open » | yes, by its exact title: the reply says « Opening », and the window opens as a click opens it (ch. 08, AT14) |
| D4 | edit a document's text | the editor (ch. 12, C-TEXT), then the document service | keys (typing in the editor; its field is in the tree) | the reader › « Edit » | find-and-replace only |
| D5 | save | the editor, then the document service | keys (Ctrl+S; and after a pause) | automatic, 2 s after an edit, and when the reader closes | — |
| D6 | rename a document (its title) | document service | keys (Shift+Tab from the text to the title field; saved with the text); the field is in the tree | the reader's title field, in « Edit » | — |
| D7 | move a document to another lane | document service | pointer only (drag the card onto another lane) | long press › « Move to Thread » | yes |
| D8 | pin a document | **the store, called by the desktop app** (the document service has no pin) | pointer only (right-click on the card › « Pin »; the card's menu opens by the pointer only) | — | — |
| D9 | duplicate a document | document service | **fails**: right-click on the card › « Skills » › « Duplicate » answers « Skill error » (the desktop runs skills without the database this one needs) | — | yes (works) |
| D10 | adopt a document (say it is one's own, ch. 04) | the store, called by the assistant (the document service's adoption is called by no interface) | — (by a sentence only) | — | yes |
| D11 | delete a document (to the trash) | document service | pointer only (right-click on the card › « Delete », with Undo) | long press › « Delete » | — |
| D12 | undo a deletion just made | document service; **how long Undo is offered is in each app** | pointer (the toast's « Undo (Ctrl+Z) »); keys (Ctrl+Z while the toast is shown); screen reader (the toast's button) | the undo toast | — |
| D13 | see the trash; restore from it | document service | pointer only (Settings › « Trash » tab; a row's restore; « Restore all into a thread… »: a tab is chosen by a click, and the tree reads only the tab shown); the thread chooser then takes the arrows, Enter and Escape, not a screen reader | Settings › Trash | — |
| D14 | empty the trash | document service | pointer only (Settings › « Trash » › « Empty trash », then the confirmation, which takes only Escape from the keys and no screen reader's action) | Settings › Trash | — |
| D15 | see a document's history | document service | pointer (the document window's « History »); keys only from an alert (« Open the previous version »); the versions are read in the tree | the reader › « History » | yes |
| D16 | restore a version | document service | pointer (a version, then « Use this version »); keys (in History, Up and Down, Enter); the tree reads the versions, with no action | the reader › « History », a version, « Use this version » | yes |
| D17 | run a skill on a document | the skills (ch. 11); **reading the document and writing the result are composed in each app**; the desktop gives skills no database | pointer only to open (right-click on the card › « Skills »; the open menu then takes the arrows, Enter and a screen reader) | — | summarize, word count, find-and-replace, duplicate |
| D18 | search | **in the desktop app** (a filter of the cards by title); the phone and the assistant ask the store | keys (Ctrl+F; results as she types, their number said); pointer (the taskbar's « Search »); opening a result: pointer only | bottom bar › « Search » | yes: the reply names up to five titles; no results window opens |
| D19 | import a file | the import (ch. 03), from the command line only | — | — | — (asked, it answers that importing is not available in this version) |
| D20 | place the documents of a deleted lane | document service | keys (A opens « Alerts »; M, N or T on a document, then the thread chooser (keys only: while it is on top, a screen reader's actions are dropped)); pointer and screen reader (each document's and each group's buttons, ch. 12, C-ALRT) | the sync notices on the canvas | — |
| D21 | be told which documents cannot be read | document service | the status line (in the tree as an alert); the list in « Alerts »: keys (A), pointer (the status line's notice), read in the tree | the sync notices on the canvas | — |

## Personal data

| # | Function | Where it lives | Desktop | Phone | By a sentence |
|---|---|---|---|---|---|
| P1 | see the personal data found | the review (ch. 09); the vault's entries listed by each app | keys only (P); its lines are read in the tree; the taskbar has no button for it | bottom bar › « PII dashboard » | yes (opens the window) |
| P2 | review a record: confirm, dismiss, take back | the review (ch. 09); « Del »: **the store, called by the desktop app** | pointer only (a row's « Keep », « Dismiss », « Del »; not in the tree); take back: — | the dashboard's review groups | — |
| P3 | review what the background sweep found | the review (ch. 09) | pointer only (the same rows); the status line says how many wait, in the tree | the dashboard's review groups | — |
| P4 | reveal a value | **in the phone's app** | — (no gesture reveals a value) | the dashboard › reveal | — |
| P5 | keep a secret in the vault | **in the phone's app** | — (absent from the desktop by design, ch. 09) | the dashboard › add | — |

## The assistant

| # | Function | Where it lives | Desktop | Phone | By a sentence |
|---|---|---|---|---|---|
| A1 | ask in words | the assistant (ch. 08) | keys (C; Enter sends); pointer (the assistant's bubble, or the taskbar's « Chat »); screen reader (the field is in the tree; the replies are said) | the chat sheet is there; the assistant does not run on the phone today | (it is the way in) |
| A2 | approve or reject what the assistant proposes | the assistant's action gate (ch. 08) | pointer, keys and screen reader (« The assistant asks to do this »: « Reject (Esc) », « Approve »; ch. 12, SQ1) | the chat sheet, with a vibration per level | — |
| A3 | say which of two things of a same name | the assistant, for a name two lanes or documents share (ch. 08, AT2); the store, for the question asked once and remembered (ch. 03, FC1) | the assistant's question: as A1, answered in words; the store's question: never asked on the desktop, which makes no call by a lane's name | — | — |
| A4 | decide on an injection found in content | the assistant (ch. 08) | pointer, keys and screen reader (« Redact & continue », « Pass through », « Abort turn »; ch. 12, SQ1) | a warning line in the chat sheet | — |
| A5 | be told the assistant's log cannot be verified; see what still verifies | the assistant's session log (ch. 08) | the Chat says it; pointer and screen reader (« Show what remains readable »); no key reaches that button; the window it opens takes keys and a screen reader | the chat sheet's window for it | — |
| A6 | accept or dismiss a suggestion | the store's link suggestions; the assistant's own | — | — | — |
| A7 | see and reset what the assistant is trusted to do | the assistant (ch. 08) | see: keys (M, « Models & trust »), pointer (the taskbar's « Models »), read in the tree; reset: — | Settings › Trust | — |
| A8 | open, assign, delete a model | **in each app**; loading one now: the assistant | open: keys (M), pointer (the taskbar); assign and delete: pointer only (a row's buttons, not in the tree) | — (the panel exists; nothing opens it) | list, open, switch the model |

## Devices and sync

| # | Function | Where it lives | Desktop | Phone | By a sentence |
|---|---|---|---|---|---|
| S1 | pair a device | the sync layer (ch. 05); **the offer, its code and the saving of the paired list are composed in each app** | offer: pointer only (D opens « Devices & Sync »; « Pair a device… » takes a click only and is not in the tree), then the offer's dialog takes keys and a screen reader; join: at setup, « Pair with an existing device » | Settings › Devices › pair (a QR code); at setup | — (asked, it answers that device sync is not available in this session) |
| S2 | pair again a device already known | **in each app** | pointer, keys and screen reader (« Replace it » / « Keep both », ch. 05, PR2) | Settings › Devices, the same question | — |
| S3 | name this device | **in the desktop app**; the phone takes its configuration's name | at setup: keys and screen reader; after: pointer only (« Devices & Sync » › « Rename »: in the tree, but a screen reader's Click on it does nothing); then the name's field (keys only: while it is on top, a screen reader's actions are dropped) | — (shown, not editable) | — |
| S4 | rename a paired device, on this device | **in the desktop app** | pointer only (a paired device's « Rename »: in the tree, but a screen reader's Click on it does nothing); then the name's field (keys only: while it is on top, a screen reader's actions are dropped) | — | — |
| S5 | forget a paired device | **in each app** | pointer only (« Forget »; not in the tree) | Settings › Devices › forget | — |
| S6 | sync now | **in each app** | pointer only (« Sync now »; not in the tree) | Settings › Devices › « Sync now » | — (asked, it answers that device sync is not available in this session) |
| S7 | be told that sync stopped; restart it | the sync layer; **the restart is in each app** | the status line and the notice « Sync stopped » with « Restart sync »: pointer, keys, screen reader | the notice, its restart | — |
| S8 | see what changed from another device | document service | keys (A opens « Alerts »); pointer; screen reader (ch. 12, C-ALRT) | the sync notices on the canvas | — |
| S9 | see, restore or forget a previous value | the store and the sync layer; **the list's order and names are in each app** | keys only to open (V); then keys and pointer; the tree reads the rows, with no action | the sync notices on the canvas | — |

## Guardians, recovery, backup

| # | Function | Where it lives | Desktop | Phone | By a sentence |
|---|---|---|---|---|---|
| G1 | enroll a guardian | the sync and key layers (ch. 06); **the offer is armed in each app** | keys only to open (G), then the enrolment's dialog takes keys and a screen reader | Settings › Recovery | — |
| G2 | see one's guardians | the key layer (ch. 06) | pointer only (Settings › « Recovery » tab: a tab is chosen by a click, and the tree reads only the tab shown) | Settings › Recovery | — |
| G3 | recover access with guardians | the sync and key layers (ch. 06) | pointer, keys and screen reader (the login's « Forgot your password? Recover with guardians »), then the recovery wizard | the login screen › the recovery wizard | — |
| G4 | back up; see the backup's state | the sync layer; **composed in the phone's app** | — | — (not reached by the page) | — |

## Account and settings

| # | Function | Where it lives | Desktop | Phone | By a sentence |
|---|---|---|---|---|---|
| U1 | set up an account | the key layer (ch. 07); **the account's files are written by each app** | pointer, keys and screen reader (the setup wizard) | the setup wizard | — |
| U2 | log in | **in each app**: no library opens a persona's store from a password | keys and screen reader (ch. 12) | the login screen | — |
| U3 | quit | **in the desktop app** (unsaved edits are asked first) | pointer and keys (the window's close, Alt+F4) | — | — |
| U4 | choose the theme | the device's preferences, shared by the personas | after setup, pointer only (Settings › Profile › « Theme »); at setup, keys and screen reader | at setup only | — (it opens Settings) |
| U5 | choose the assistant bubble's style | the device's preferences | pointer only to open (Settings › Profile › « Bubble style »); the picker then takes keys and a screen reader | — (no bubble on the phone) | — |

## The web and messages

| # | Function | Where it lives | Desktop | Phone | By a sentence |
|---|---|---|---|---|---|
| W1 | browse a page | **in the desktop app** (ch. 10) | keys only to open (B); then keys and pointer; the tree reads the page's title and address | — (no browser on the phone, ch. 10) | yes (opens the browser) |
| W2 | save a page as an external document | document service; **the lane is chosen in each app** | pointer only (« Save doc »; the page goes into the first lane) | — | — |
| W3 | have a page's reliability assessed | the assistant | pointer only (« Assess »; its result is read in the tree) | — | — |
| W4 | read the inbox | the store, read by each app (ch. 13) | keys (I); pointer (the taskbar's « Inbox », or a contact's avatar); read in the tree; a contact's messages: pointer only | bottom bar › « Inbox » and « People » | yes (opens the inbox; lists contacts and messages) |
| W5 | open a web link found in a document | **in the phone's app**; the question first is the page's (ch. 12, C-PAGE) | — (the desktop draws a document's text itself) | the reader's preview: a web link asks first | — |
| W6 | share something into Sovereign from another app | **in the phone's app** | — | the system's share sheet (not yet confirmed on a device) | — |

---

## What it shows, in numbers

| Column | Reached | « — » |
|---|---|---|
| Desktop | 52, and 1 that fails (D9) | 13 |
| Phone | 44 | 22 |
| By a sentence | 21 | 45 |

- **Behaviour that lives in an interface, wholly or in part:** 25 rows (the cells in bold).
- **Reached by the pointer only on the desktop,** or with a step only the pointer takes: D7, D8, D11, D13, D14, D17
  to open, P2, P3, A8's assign and delete, S1's offer, S3 and S4 after setup, S5, S6, G2, U4 after setup, U5 to open,
  W2, W3, a search result, a contact's messages. All of Settings' tabs are chosen by a click.
- **Reached by the keys only on the desktop,** with no pointer way in: P1, G1, S9, W1.
- **In the tree, and a screen reader's Click does nothing:** the « Rename » buttons of « Devices & Sync » (S3, S4).
- **A screen reader's actions are dropped while the window is on top** (the keys still work): the new-lane prompt
  (L2), a lane's rename field (L3), the thread chooser of the documents whose lane was deleted (D20), a device's
  rename field (S3, S4), the trash's thread chooser (D13) and the confirmation of emptying the trash (D14).
- **Fails:** D9 from the card's menu (it works by a sentence).

## Keeping it true

Tests are to hold it: the functions' test names every row it calls; each interface's test names every row it reaches;
a cell that says « reached » with no test behind it fails. Until they do, the table is kept by reading, and each cell
is read again when its code changes.
