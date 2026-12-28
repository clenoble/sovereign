//! The four files mail opens at the unlock, and the gesture that sets one aside when it does not
//! open (spec ch. 13, C-COMMS CM29).
//!
//! « Start again » renames the file with its date, unchanged, beside the others: nothing of it is
//! deleted or rewritten, and mail then opens with that part empty.

use std::path::{Path, PathBuf};

use sovereign_core::auth::PersonaKind;

/// One of the four files mail opens at the unlock.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MailPart {
    /// The index: the list of messages.
    Messages,
    /// The accounts' configuration.
    Accounts,
    /// The passwords kept on this device.
    Passwords,
    /// The gate's consents: the permissions for mail servers.
    Permissions,
}

impl MailPart {
    /// Where the persona's file of this part is, under the device's data directory `base`.
    pub fn path(self, base: &Path, persona: PersonaKind) -> PathBuf {
        match self {
            MailPart::Messages => super::dir_of(base, persona).join(super::INDEX),
            MailPart::Accounts => super::accounts::accounts_path(base, persona),
            MailPart::Passwords => super::accounts::credentials_path(base, persona),
            MailPart::Permissions => crate::gate::consents_file(base, persona),
        }
    }
}

/// Sets the persona's file of `part` aside: renamed in its folder with its date (the day it was last
/// written), unchanged, never over another file. Returns its new path. A file that is not there is
/// nothing to set aside, and gives `None`.
pub fn set_aside(base: &Path, persona: PersonaKind, part: MailPart) -> std::io::Result<Option<PathBuf>> {
    let path = part.path(base, persona);
    let meta = match std::fs::symlink_metadata(&path) {
        Ok(m) => m,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e),
    };
    let when: chrono::DateTime<chrono::Local> = meta.modified().map(Into::into).unwrap_or_else(|_| chrono::Local::now());
    let date = when.format("%Y-%m-%d").to_string();
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    let folder = path.parent().map(Path::to_path_buf).unwrap_or_default();
    for n in 1..1000 {
        let new_name = if n == 1 { format!("{name}.set-aside-{date}") } else { format!("{name}.set-aside-{date}-{n}") };
        let to = folder.join(new_name);
        if std::fs::symlink_metadata(&to).is_ok() {
            continue;
        }
        std::fs::rename(&path, &to)?;
        return Ok(Some(to));
    }
    Err(std::io::Error::other("no free name to set the file aside"))
}
