# Sovereign GE v0.0.15 — send your mail, read it more safely, and use the desktop without a mouse

*Your data, your rules.* You can now send mail from Sovereign on your computer, with a Gmail or a Fastmail account.
« Send » sends your message straight away. Sovereign asks you first in only two cases: when it finds personal data in
the message, or when you write to an address it has never seen in your mail.

Reading mail is better protected against a mail server that misbehaves or tries to do harm.

More of the desktop now works without a mouse, with the keyboard or a screen reader: Settings, Devices, the AI models,
your personal data, the browser and Search. On the phone, the questions asked before a personal-data record is removed
or a recovery is abandoned now open in Sovereign's own windows instead of Android's.

This release also makes Sovereign more secure. We recommend that you update all your devices.
**Sovereign is still an experimental prototype.** Please do not keep in it anything you cannot afford to lose.

## Sending mail, on the desktop

- **You can now send mail from Sovereign**, with a Gmail or a Fastmail account. « Write » in the inbox starts a new
  message, and « Reply » answers the one you have open. You fill in « To », « Cc », a subject and your text. Messages
  are plain text, without attachments, formatting, hidden copies (Bcc) or « reply to all ». Mail is on the desktop
  only: the phone neither reads nor sends it. Sending is switched on in this release.
- **Gmail's or Fastmail's own server sends your message.** Sovereign finds it by itself, so there is no server address
  to type. With any other provider, you can read your mail in Sovereign as before, but you cannot send from it.
- **Sending goes through the same guarded gate as reading.** Sovereign connects only to your provider's sending
  server, and only with your permission. The connection is encrypted from the start, and the server must prove who it
  is with a certificate from an authority Sovereign accepts for that server. Any other way out is refused before a
  connection is made.
- **« Send » is your confirmation.** Sovereign asks you a question first in only two cases: the message contains
  personal data that it knows or recognises, or it goes to an address you have never written to and never received
  mail from in Sovereign. The question shows each item and each address; if both cases apply, there is still only one
  question. « Back to the message » cancels: nothing is sent and nothing is recorded. You can write, send and answer
  the question with the keyboard alone. Windows' screen reader reads this window and its questions aloud (heard by the
  project owner, 2026-12-28), except for what « Known limitations » says.
- **Sovereign controls what travels with your message.** Its hidden technical lines are Sovereign's own, and none of
  them names your device. Every address is checked before anything is sent, and only the address is sent, never a name
  written beside it. The subject is always a single line. If you copy a personal-data label from one of your
  documents, the label is sent, never the value it hides.
- **A reply goes to the address you see, and joins its conversation.** A sender cannot redirect your reply to another
  address. « Re: » is added to the subject only once. If you reply to a message you sent yourself, your reply goes to
  the people you had written to, not to you.
- **A message you send appears at once in its conversation**, encrypted on your device. When your provider's own copy
  arrives later, you still see the message once, not twice, and what you added to it stays. If someone else sends you
  a message that carries the same identifier, it is shown separately, and yours stays.
- **Sovereign keeps a record of the personal data you send, and to whom**: the « sharing ledger ». It has one entry
  for each item and each recipient, even when the recipient is not one of your contacts. A send that failed leaves no
  entry; when Sovereign cannot tell whether a message left, the entries say that they are not confirmed. No window
  shows this record yet (see « Known limitations »).
- **If a message cannot be sent, Sovereign tells you why, and you lose nothing.** It tells a refused login from a
  refused recipient, and names the recipient. If one recipient is refused, the message goes to nobody. If the server's
  last answer never comes, Sovereign says that the message may have been sent, and does not file it as sent.
- **The assistant never sends mail.** It has no means to open, fill in or send a message. You can copy its whole reply
  from the Chat, with the mouse, the keyboard or a screen reader. It cannot write a message for you yet (see « Known
  limitations »).
- **Nothing said between Sovereign and the sending server can end up in a log**, your password included. The library
  that sends the mail, `lettre`, is built with only what sending needs and without its logging feature. A check before
  each release makes sure of it.

## Reading mail

- **Message times are now in your local time**, wherever Sovereign shows or writes them: in the inbox, in an open
  message, in a conversation, in the Messages panel, for a message that is too large, and in a document made from a
  message. Until now they were in universal time, without saying so.
- **Sovereign limits what a mail server can send it**: the length of a line, the size of a message and the complexity
  of an answer. These limits are checked before any library reads the data. If one is passed, the fetch stops and is
  reported as failed, and the mail you already have stays.
- **A large mailbox arrives in several steps.** Each fetch brings at most 1,000 new messages per folder, kept in
  groups of at most 64 MiB. The next fetch brings the following ones, with none skipped and none twice. Sovereign
  fetches at most 200 folders per account, always including the inbox, and lists at most 100 messages that are too
  large.
- **An interrupted fetch does not make mail disappear.** Sovereign trusts a server's answer only when the server says
  that the command succeeded. If the connection is cut or the server refuses, the fetch is reported as failed: no
  message is skipped, no message or folder is treated as deleted, and the next fetch asks again.
- **Sovereign is stricter about who a message really comes from.** When a message arrives, your provider adds a line
  that says whether the sender could be verified (`Authentication-Results`). Sovereign now reads only the topmost of
  these lines and ignores any other, even one that bears your provider's name. If the line is never properly closed,
  the sender is shown as not verified. For a message without a line from your provider, see « Known limitations ».
- **When this rule changes, the mail you already have is checked again**, without being fetched again. Each message
  moves to where its new result puts it. If Sovereign closes half-way through, it finishes the next time your mail is
  opened, and no message is checked twice.
- **Mail files are saved in the same protected way as Sovereign's other encrypted files.** No mail file is written in
  any other way.
- **A message full of personal data no longer slows Sovereign down out of proportion.** The time needed to open it, or
  to hide those values from the assistant, grows in step with its length. The time needed to fetch it grows in step
  with what it holds.

## Phone numbers as they are written

- **Sovereign now recognises phone numbers the way people write them**: « 079 555 01 23 », « +41 79 555 01 23 »,
  « 0041 79 555 01 23 », with slashes or dots, landlines, and foreign numbers written with « + » and their country's
  code. Before v0.0.15 it recognised only one written form. What it found before, it still finds. IBANs, AVS numbers
  and card numbers are still recognised for what they are, and dates, amounts and order numbers are not mistaken for
  phone numbers.
- **This works everywhere Sovereign looks for personal data**: in your documents, in the mail you receive, in what is
  hidden from the assistant, and when you ask for personal data to be taken out of a text.
- **Only what looks like a number is examined**: the digits and the signs between them, never the letters or the rest
  of the text. No text can stop the app this way, and the tables of each country's numbers are prepared in the
  background, without holding up the window.
- **The time needed to look for phone numbers grows only in proportion to the text's length**, even for a text written
  to slow it down.

## Accessibility on the desktop

*What follows is described to screen readers and, where there is something to press, can be used with the keyboard.
Automated tests check this. The project owner has also listened to part of this release with Windows' screen reader:
the window where you write mail, its questions, and the Chat. The other points below have not been listened to yet.*

- **Pressing a button from a screen reader now does what a click does** in the trash's questions, in the window that
  asks where to restore a deleted thread's documents, and on the « Rename » buttons of the Devices window.
- **« Empty the trash? » can be answered from the keyboard**, starting on « Cancel ».
- **The notice in the status line opens what it is about**: the Alerts window for an alert, or the personal-data
  window when there is personal data to review.
- **Settings can be used without a mouse.** Left and Right, or Ctrl+Tab, change tabs, and so does a screen reader. Up
  and Down move between the rows that do something (« Theme », « Bubble style », the trash), and Enter presses them.
  Space also works for « Theme ».
- **The personal-data window and the models window can be used without a mouse.** Up and Down choose a row, and a line
  in the window lists the key for each action. A press from a screen reader acts on the row it is on.
- **The buttons of the browser and of the Devices window can be reached with Tab**, and pressed with Enter, Space or a
  screen reader. The Devices window lists your paired devices by name. For the browser's « Back », « Forward » and
  « Reload », no automated test checks yet what the press does to the page.
- **Search results can be opened from the keyboard**: Down goes from the search field to the first result, and Enter
  opens it. Enter in the search field still asks the assistant to search.
- **« History » and « Previous values » now work with a screen reader**, as the Alerts window does. Each version or
  value is an item in a list, with its own buttons, and a press acts on that item.
- **When something fails, a plain sentence says so**, instead of the technical error.
- **A screen reader's highlight follows the text of an open document.** A screen reader can also scroll to what it
  reads in every window that scrolls: documents, Settings, personal data, the models, Devices, Search's results,
  Alerts, History, Previous values and the Chat.
- **The scrollbar and the ring around the assistant's bubble are easier to see.** They now reach a contrast of 3:1
  with what is under them, in both themes.
- **Hidden characters in a title received from another device are shown as marks** in the Alerts window, and long
  titles are cut at 80 characters. When several deleted threads are listed, each button names its thread, so that they
  can be told apart by ear. « Trash all » trashes what its group showed.
- **Sovereign prepares its description for screen readers only while one is running**, so it costs nothing the rest of
  the time. A screen reader that starts receives all of it.
- **A long document reaches a screen reader in pieces.** Beyond 1,200,000 characters, the screen reader receives the
  part around what you see, and this part follows you as you move or scroll.
- **Not reachable yet on the desktop:** the canvas itself, with its cards, its lanes and their names.

## On the phone

- **Questions that you answer with yes or no now open in Sovereign's own windows**, no longer in Android's: the one
  asked before a personal-data record is removed, and the one asked before a recovery is abandoned. « Cancel » is
  selected first. « Cancel » and the phone's Back button change nothing, and take you back to the button you had
  pressed.
- **When something fails, the phone says so in a plain sentence**, instead of the technical error.
- **The question asked before abandoning a recovery now opens in front of the recovery window**, where you can see it
  and answer it.

## Dependencies

- **`serde_json` is updated to 1.0.157**, because of three published security advisories.
- **`zbus` is updated to 5.19.1 in the Linux app**, because of a published security advisory.
- **Eleven security advisories about `wasmtime` are accepted for this release**. This library is in our list of
  dependencies, but no build of Sovereign contains it, as we checked on the Linux and the Windows builds.
- **`lettre` is added**, to send mail. **`phonenumber`**, which was already present through another library, is now
  used directly to recognise phone numbers, in version 0.3.10 or later.

## Known issues

- **On Windows, opening a new account for the first time can fail, in rare cases**, with « … could not be opened:
  Access is denied ». Trying again works.

## Known limitations

Most limitations listed in the [notes of v0.0.14](https://github.com/clenoble/sovereign/releases/tag/v0.0.14) still
apply. This release lifts or reduces those about sending mail, very long messages, what a mail server can send, mail
files that cannot be opened, accessibility and contrast. What follows is new, or worth knowing because it can make you
lose work or access.

- **Wait until a message is sent before you close its window.** The result is shown only there: if you close the
  window during the send, nothing tells you whether the message left.
- **You cannot correct a word in the middle of a message you are writing.** In that window, text is added and erased
  at the end only. If a message needs rereading, you can write it in a document, then paste it with Ctrl+V.
- **You cannot see the sharing ledger yet.** Sovereign writes in it which personal data you send and to whom, as the
  question before a send says, but no window shows it.
- **The assistant cannot write a message for you yet**, and it cannot write one in a document either: a document it
  creates is empty. If you ask it for a message, it may offer to create a document, or answer with something it made
  up. Write the message yourself, in the message window or in a document of your own.
- **A screen reader does not say that a message was sent.** The sentence is on the screen, but the screen reader reads
  the « Write » button instead. The same goes for the sentence that says a draft was saved, or that the sharing ledger
  could not be written. When a message is refused, the screen reader does say so, with the reason, and the window
  stays open: it closes by itself only once the message has left.
- **Nothing tells you that a Chat reply was copied.** « Copy this reply » copies all of it, but neither the screen nor
  a screen reader confirms it.
- **On the phone, once a personal-data record is removed, the screen reader goes back to the top of the page** instead
  of staying in the list. The record is gone, but you have to find your place again.
- **Your provider's copy of a sent message replaces the one Sovereign kept.** Sovereign matches them by the message's
  identifier and does not compare their contents.
- **« Verified » is not an absolute guarantee.** It relies on a line your provider adds when a message arrives. That
  line can be missing, for example on a message that was imported or put in a folder by another program.
- **The Windows app opens no console window.** To read its log, redirect its output to a file. If the app cannot
  start, it says nothing unless you do this.
- **A fetch or a send has no overall time limit.** A server that answers very slowly keeps it waiting, and delays the
  fetch of your other account.
- **Mailing lists and personal data, when you send:** a reply goes to the address the message is shown from, even when
  a mailing list asks for replies elsewhere. If your message contains a value Sovereign knows, but written in another
  way (other separators, another spelling), Sovereign does not ask before sending.
- **Write foreign phone numbers with their country's code**, « +33 » or « 0033 » for example. Without it, Sovereign
  may not recognise them. When you write two numbers one after the other, put a comma between them: with only a space,
  Sovereign reads them as one number and may miss both.
- **Enrol each guardian only once.** If an enrolment ends with a time-out, your guardian may already have received
  their part of the key. Enrolling the same person again can erase it, while Sovereign still counts it as ready.
- **If one guardian's part of the key is wrong, the recovery fails**, even when the other guardians' parts are right.
  Your account is left unchanged.
- **Update every device.** Devices on different versions do not agree on everything. On a v0.0.13 device, a document
  made from a mail on a v0.0.14 device keeps its level of trust, but seems to come from the device that sent it. A
  device still on v0.0.12 does not sync documents with newer ones, may announce conflicts that did not happen, and
  still deletes the original thread when you merge two threads on it.
- **Accessibility:** a screen reader cannot act in the desktop's document editor. On the phone, the canvas's cards
  show where a document comes from by colour only.
- **If you edit the same document on two computers at the same time**, the last save wins, and the other text is kept
  in the document's History. Sovereign does not merge the two.
- **If a computer's clock is wrong, its trash can be emptied too early**: the 30 days are counted on that clock.

## Downloads

| File | What it is |
|---|---|
| `sovereign.exe` | Desktop app for Windows (native shell, CPU-only) |
| `sovereign-linux-x86_64` | Desktop app for Linux (native shell) |
| `sovereign-v0.0.15.apk` | Android app (debug-signed) |
| `SHA256SUMS` | Checksums for the files above |

**Linux under X11 needs `libxkbcommon-x11`** (`libxkbcommon-x11-0` on Debian and Ubuntu); without
it the desktop app says so and stops. Under Wayland it is not needed.

How each file is built, and the checks run before publishing: `doc/RELEASE.md`. The guardian app and the bulk import
are not among these files; they are built from source, as the same document says.

---

*Sovereign GE is developed by Céline Lenoble with Claude (Anthropic).*
