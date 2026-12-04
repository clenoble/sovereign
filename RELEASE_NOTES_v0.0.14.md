# Sovereign GE v0.0.14 — email to read, and a more accessible desktop

*Your data, your rules.* v0.0.14 brings email to the desktop, read-only: each device fetches its own mail,
nothing is written to your mail server, and nothing is sent. The desktop gives a screen reader what appears,
reaches more by the keyboard and takes a new palette; the assistant's questions wait for your answer; and on the
phone, a link asks before it opens.

## Email, read-only, on the desktop

- **Mail can now be read in Sovereign, on the desktop.** Reading is switched on in this release, decided by the
  project owner (2026-12-03). Sending is not part of v0.0.14: composing and sending are left out of the build,
  and no mail is ever sent.
- **Nothing is written to your mail server.** Sovereign reads which messages are read and where each one is,
  and never changes either: reading a message here does not mark it read on the server, and deleting one hides it
  on this device only, where you can bring it back.
- **Each device fetches its own mail**; messages do not travel between your devices. The first fetch of a folder
  goes back one month, and every folder is fetched but spam and trash. Mail is fetched when you press « Fetch
  mail », and once at each unlock; never on a timer.
- **Two accounts, each with an app password.** The account form asks your address and the password, and you
  choose where the password is kept: on this device only, or for the account on all your devices, encrypted. It
  is never written to a configuration file or a log. Deleting an account on one device removes a password kept
  for all your devices from every device.
- **Your password goes only to the server it is for.** Sovereign checks the server's certificate as usual and,
  for Gmail and Fastmail, also against the authorities they use: when a server presents another authority,
  Sovereign asks you, and nothing is fetched unless you trust it. For another provider, the authority is trusted
  at the first connection and named in the account form. Connections are encrypted from the first byte, and only
  public addresses are reached.
- **A message is from a contact only when your provider verified its sender.** Sovereign reads the result Gmail
  or Fastmail recorded when it received the message: a DMARC pass for the sender's domain, or for a parent domain
  of it. Any other mail goes to « Not recognized », marked as not verified, with its address shown, and is never
  mixed with a contact's. For an account at another provider, all mail is in « Not recognized », as its form
  says.
- **The inbox lists your contacts by what you did with them** over the last 30 days, the messages you sent them
  and the documents you made from their mail, with your favourites first. Opening a message counts for nothing.
- **Conversations follow replies, never subjects.** A reply joins the conversation of the message it answers, and
  nothing you decide for one message or contact passes to another through a conversation.
- **A message is shown as text.** Nothing remote is loaded, by a fetch or by opening a message. A link shows the
  address it opens, and opens only when you choose it, in Sovereign's browser. A message that names no character
  set is read as UTF-8 when it is valid UTF-8, and as Windows-1252 otherwise, so older mail keeps its accents.
- **Mail that cannot be read is said, never shown empty.** A part Sovereign cannot read says « A part of this
  message cannot be read. »; a message it cannot read within its limits is kept, its line ending « could not be
  read safely »; a message over 32 MiB is not fetched, and is listed under « Messages too large » with its size and
  date. A fetch that fails says so.
- **Personal data in your mail is handled as in your documents.** Each value found in a message is shown by its
  label, the message as received is kept unchanged and encrypted, and the review window lists the values found in
  messages beside those found in documents.
- **The assistant reads your mail only when you ask about mail**, through its two mail tools, with personal data
  masked and the mail marked as outside content. It finds only what the inbox shows, and its saved record of a
  turn keeps none of a message's text.
- **Asked for your contacts or your messages, the assistant lists them in the Chat, newest first**, by the date
  your server received each message, not the date its sender wrote.
- **What you do in the inbox is yours.** On a message: hide it on this device, make a document from its text or
  from an attachment in the thread you choose, or file it into a thread. On a contact: make it a favourite, choose
  its nature, or file its mail into a thread. Nothing is filed without your choice, a filing can be undone, and what
  you add travels to your other devices, matched to each message there.
- **The mail screens are made for the keyboard and a screen reader from the start**: the account form, the
  inbox, a contact's messages, a message and their dialogs are in the accessibility tree and answer the keyboard.
- **What Sovereign asks of your mail server is logged, without content**: each request made in your open session, let
  through or refused, is written to your session log with its server and its outcome, never with a message or a password.

## The assistant's questions wait for you

- **The assistant's questions wait for your answer.** The confirmation of an action and the choice on a suspected
  injection no longer close after 120 seconds: they wait while your session is open, and are withdrawn when it
  ends. A question nobody answered is never counted as a « no ».
- **While the choice on a suspected injection waits, the flagged content reaches no model**; and while a question
  waits, the rest of Sovereign goes on: a save and a sync complete.
- **On the desktop, after a pause the question is asked again before an answer counts**: when the window lost the
  focus or was hidden, or after five minutes without a key, a click, the wheel or a screen reader's action. It
  then says « Asked again after a pause. »

## Accessibility on the desktop

- **What appears without taking the focus is given to a screen reader, once**: the trash's toast, the
  assistant's replies in the Chat (« Assistant » before the text) and « Assistant is thinking », the errors of the
  login, join and setup forms, the password's strength when its word changes, Search's number of results once you
  pause typing, and the status line's notice. Your own messages are not announced.
- **On the setup's password step, « Next » says what the password still needs** when it cannot go on, in an error
  line drawn on screen and given to a screen reader.
- **Shift+F10 on a lane's label that has the keyboard's focus opens its menu**, as the menu key does, and a
  modifier key pressed alone changes nothing.
- **« Forgot your password? Recover with guardians » on the login screen is reached by Tab**, and opened by Enter,
  Space or a screen reader's press.
- **The password fields of the login and join forms say their key in their name**: the login form's « Password, Alt+F8 to show », and the join form's fields
  by their own labels followed by « , Alt+F8 to show ».
- **A checkbox says its state, and a notice says its title once**, holding the focus from its first frame.
- **A screen reader's highlight can follow what is drawn**: each element of the screens it reads carries the
  rectangle where it is drawn.
- **At 200 %, the setup, the login form and the join form can be completed** in a view 400 pixels high: the view
  follows the focused field and the wheel, and a screen reader's move to a field brings it into view. An open window
  is brought back above the taskbar when the zoom or the window's size changes.
- **The Alerts window answers the keyboard and a screen reader**: its alerts and the documents whose thread was
  deleted are in the accessibility tree as drawn; a screen reader's press on a button acts on its own row, also
  when the list changed since; the selected row holds the focus; and the row the keys act on is always drawn whole.
- **Not reached yet, on the desktop:** the canvas's cards cannot be focused or opened from the keyboard; a card's
  menu, the taskbar and most windows' own controls (History, Settings, Devices, Models, the browser, search
  results…) are read by a screen reader but cannot be pressed by it; the document editor takes no action from a
  screen reader. These need a design of their own.

## What the desktop shows

- **A new palette, in both themes**: twelve lane colours that each carry a readable label, stronger lane bands in
  the dark theme, every level of text, hints included, at 4.5:1 or more, and one brand orange that is never used
  for text. A mark that shows a state reads at 3:1 or more.
- **Text in a colour of meaning reads at 4.5:1 in both themes**: errors, warnings, success and a destructive menu
  row each have a value per theme. The inbox's unread count is now on the orange.
- **A fresh install starts in the default configuration's theme**, dark.
- **The window's title is « Sovereign GE »**, and the Chat opens without a developer's text.
- **Sovereign's own texts use words where a sign could not be drawn**: « Reload » in the browser's bar, and an
  action's outcome in the Chat is said in words, such as « Done: » or « Failed: ».
- **The password's strength word no longer covers a label**, the status bar never cuts an item, and a notice's hint
  names Escape.
- **Enter in Search asks the assistant to search** for what you typed, in the Chat.
- **The guardian enrolment window no longer gives a screen reader a label it does not draw.**
- **Every window draws inside its own frame**, so with a window open, the taskbar and the status line are drawn
  whole.
- **A word wider than its line is broken**, in every window, the Chat and the inbox included.

## The on-device assistant

- **Asking the assistant to « open » a document opens it on the desktop**, as a click on its card does. A document
  no longer on the canvas opens no window and says so, and a restore or a find-and-replace asked by a sentence
  opens no window. Until v0.0.14 the assistant replied that it had opened the document, and nothing opened.
- **If the assistant's conversation log is put back to an earlier state during a session**, from the assistant's
  next reading of it, it reads nothing more from it and writes nothing more to it for that session, and says so once; the next login checks
  the log as before.

## On the phone

- **A link in a document no longer takes the app's own page away.** Tapping a web link asks « Open this address in
  your browser? », with the address's host on its own line and then the whole address; only « Open » hands it to
  your browser. A link to anything else is shown as its text, and a mail address is text.
- **That question answers a screen reader and the keys**: it is an alert dialog named by its question, with
  « Open » and « Cancel » only; the focus starts on « Cancel », and Escape cancels.
- **Close buttons are named « Close »** for a screen reader, in Inbox, a contact's details, Settings and the model
  panel. The number of suggestions is text, no longer a button that opened nothing.
- **« New document » and « New lane » ask in the app's own dialog**, not the system's prompt: Enter creates, Escape
  or Back cancels, and an empty name creates nothing and says why.
- **On a first device, each step of the setup after the welcome gives « Step N of 8 » and its title** to a
  screen reader as it appears, and on the last
  step the focus moves onto « Get Started ».
- **In a merged lane, a document edited after the merge is drawn no later than the lane's end date**, as on the
  desktop, and both show a lane's documents in the same order.
- **A correction to v0.0.13's notes: Sovereign looks for personal data on the phone too**, after you log in and
  after each sync, while the app is open. v0.0.13's notes said « On the desktop ».

## Personal data

- **A secret you remove is removed on every device.** Its value is emptied before the removal travels; Previous
  values keeps a line saying which device removed it and when, without the value, and offers no Restore.
  Dismissing a finding stays a gesture of its own.
- **A review that stops half-way still does the rest**: when a document changed since it was read, the others are
  done, and Sovereign says how many were left and which button to press again. On the phone, the rows left stay
  selected.

## Documents and the browser

- **The notice after the copy of your images and videos is no longer lost** when a sync comes before the copy
  that starts at the unlock: the copy runs once, and its report reaches the notice whichever starts it.
- **« Save page » follows a merge**: when the thread it saves into was merged, the page goes into the thread it was
  merged into.

## Dependencies and documentation

- **Libraries updated for published security advisories:** `url` 2.5.9, `cookie` 0.18.3 and `snow` 0.9.7. No
  advisory is accepted for them.
- **The specification gains a chapter of functions** (chapter 16): every function a person can have Sovereign do,
  and how the desktop, the phone and a sentence to the assistant reach it, failures included.

## Known issues

- **On Windows, the first opening of a new account's database can rarely fail** with « … could not be
  opened: … Access is denied ». Trying again works.

## Known limitations

- **Mail is on the desktop only, and read-only.** Nothing is sent and nothing is written to your mail server.
  Mail on the phone, and sending, come in a later release.
- **A message you read in Sovereign is read on that device only**: it is not marked read on the server, nor on
  your other devices.
- **Two accounts at most, and the address is the login**: a server whose login is not your address cannot be
  added. A server on your own network is not reached.
- **Spam and trash:** where a server marks neither its spam nor its trash folder, Sovereign recognises them by
  their English names only, so a folder named « Corbeille » or « Papierkorb » is fetched. Sovereign is available in
  English only for now.
- **The sender's verdict:** « verified » rests on the result line your mail provider writes when it receives a
  message, recognised by where it stands. It does not cover a message that did not pass through the provider's
  reception (one imported, or placed in a folder by another program), and each provider's way of writing that line
  has been read in a few of its messages only. A verdict is given when a message is fetched and kept; it is not
  given again when Sovereign's rules change. To be widened in v0.0.15.
- **Mail from a sender whose domain publishes no DMARC policy is shown in « Not recognized »**, also when it comes
  from a person you know.
- **On a server that does not announce `UIDNEXT`**, an old message that holds a folder's highest UID is fetched by
  the next sync, although it is older than the first month.
- **A message filed into a thread shows « In {thread} » in the inbox**; the thread's lane on the canvas does not
  show it in this release. A document made from a message is in its thread's lane.
- **In « Messages too large », a folder's name outside plain ASCII** is shown as the server encodes it.
- **Opening a very long message can make the app slow.** To be addressed in v0.0.15.
- **Sovereign does not yet limit how much a mail server you added can make it keep.** To be addressed in v0.0.15.
- **If the files where Sovereign keeps your mail cannot be opened** (for instance after a power loss while they
  were being written), mail stays off and nothing says so. To be addressed in v0.0.15. Your
  messages stay on your mail provider's server.
- **Guardian recovery:** the count of guardians shown as ready can be higher than the number of shares that will
  actually help a recovery: a guardian who is enrolled twice, or who acts in bad faith, can leave fewer usable
  shares than the count says. Until then, enrol each guardian once: if an enrolment ends with a time-out, the share
  may already be stored, and enrolling the same person again can lose it. And a single wrong share from one
  guardian makes a recovery fail rather than trying the other guardians' shares. Both are to be addressed in
  v0.0.15.
- **Keys in memory:** Sovereign's key types erase themselves from memory when they are dropped, but some temporary
  copies made while keys are derived or used are not yet erased. To be addressed in v0.0.15.
- **A very long text pasted into the Chat** (about 120,000 characters or more) can leave the whole window blank
  while that message is on screen.
- **Mixed versions:** a document made from a mail on a v0.0.14 device is kept by a v0.0.13 device with its trust,
  but its origin there reads as the device that sent it. A device still on v0.0.12 does not sync documents with
  newer ones, may announce conflicts that did not happen, and a merge made on it still deletes the source thread.
  Update every device.
- **The media copy:** no screen lists what could not be copied, so you learn how many, not which, and no document
  shows its images yet. A file above 4 GiB is not copied.
- **Accessibility:** on the desktop, the canvas's cards, a card's menu, the taskbar and most windows' own controls
  are not reached by a screen reader or the keyboard yet (see Accessibility above). With a screen reader, a lane's
  label is not reached either, so its menu does not open from it. On the phone, provenance is shown by colour only.
- **Contrast:** on the desktop, the taskbar's launcher letters and the assistant's bubble styles do not all reach
  4.5:1 yet, and the thin scrollbar does not reach 3:1 in the dark theme.
- **In a conversation with the assistant** (rather than a direct request), a write is proposed by the names the
  model used and looked up again after you approve.
- **Undo through the assistant** is for a merge only; a rename or a move is undone by hand. The assistant does
  not export or import files.
- **Two desktops editing the same document at the same time**: the last save wins, and the other text is kept in
  the document's History. Merging both is planned for a later release.
- **The assistant reads requests in English.** When several documents share a title, it does not pick one: act
  from the document itself on the canvas.
- **The personal-data search** finds values by their patterns only.
- **A computer clock set wrong can empty the trash early**: the 30 days are counted on this device's clock.
- **The desktop has no lock and no log out yet**; the session stays open until you quit.
- **The device name, the clipboard clearing and the trash's "already in the trash" message** are desktop-only for
  now.
- **A slow phone can stay on « Loading... »** when it starts: the screen asks three times, 7 seconds apart,
  whether the app is ready, then stops asking.
- **The phone cannot look up names**: it syncs on the local network and with devices given by IP address, not
  through servers given by name.
- **Markdown marks stay visible** (`#`, `**`, `[…](…)`), dimmed beside the formatting they produce, and there is
  no formatting toolbar yet.
- **Restoring from a crowd backup** does not yet recognise the passphrase of accounts created since v0.0.8.
  Guardian access recovery is not affected.
- **The embedded browser's protections are being reworked**; treat it as an ordinary browser.
- **Bulk import and the guardian app are not part of the download assets**: build them from source (see
  `doc/RELEASE.md`).
- **No GPU acceleration** in the desktop app.
- **An old plain-text document whose whole text is a JSON object with a `body` field** is read as that field
  alone, on both desktop and phone.
- **When a phone joins an existing account**, its password fields have no "show" button yet. They stay hidden
  while you type.

## Downloads

| File | What it is |
|---|---|
| `sovereign.exe` | Desktop app for Windows (native shell, CPU-only) |
| `sovereign-linux-x86_64` | Desktop app for Linux (native shell) |
| `sovereign-v0.0.14.apk` | Android app (debug-signed) |
| `SHA256SUMS` | Checksums for the files above |

**Linux under X11 needs `libxkbcommon-x11`** (`libxkbcommon-x11-0` on Debian and Ubuntu); without
it the desktop app says so and stops. Under Wayland it is not needed.

How each file is built, and the checks run before publishing: `doc/RELEASE.md`.

---

*Sovereign GE is developed by Céline Lenoble with Claude (Anthropic).*
