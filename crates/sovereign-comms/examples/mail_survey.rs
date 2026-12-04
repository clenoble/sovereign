//! The mailbox survey, run by the person on one of her own mailboxes, when she chooses.
//!
//! ```text
//! cargo run -p sovereign-comms --features email --example mail_survey -- \
//!     --host imap.example.com --user her-login --output <a file she names>
//! ```
//!
//! - Her password is read at a prompt that does not echo it, kept in memory only, and never written
//!   or logged (SV3).
//! - The output goes to the file she names, and only there (SV4); she reads it before anyone else.
//!   An existing file is not overwritten.
//! - Nothing is written in her Sovereign data directory (SV10): the run's consent and the gate's log
//!   live in a temporary directory that is removed on every exit.
//! - The connection goes through the mail gate with its pinned roots (SV9): her password leaves only
//!   for a server they vouch for.
//! - Ctrl-C stops the survey and still removes its temporary directory, and writes no output.
//! - While it reads, the console says which folder it is at, by number, and how many messages it
//!   holds; never a folder's name, and none of it goes into the output.
//!
//! **No logger is installed here, and none may be added:** `async-imap` logs the `LOGIN` line, her
//! password in it, and every server response at trace level.

#[cfg(feature = "email")]
fn main() {
    std::process::exit(survey::main());
}

#[cfg(not(feature = "email"))]
fn main() {
    eprintln!("The mailbox survey needs the mail feature: add `--features email`.");
    std::process::exit(2);
}

#[cfg(feature = "email")]
mod survey {
    use std::path::PathBuf;

    use sovereign_comms::gate::GateConfig;
    use sovereign_comms::EmailAccountConfig;

    const USAGE: &str = "usage: mail_survey --host <IMAP server> --user <login> --output <file> [--port <port, 993 by default>]";

    struct Args {
        host: String,
        user: String,
        port: u16,
        output: PathBuf,
    }

    fn args() -> Result<Args, String> {
        let mut host = None;
        let mut user = None;
        let mut port = 993u16;
        let mut output = None;
        let mut it = std::env::args().skip(1);
        while let Some(a) = it.next() {
            let mut value = || it.next().ok_or_else(|| format!("{a} needs a value\n{USAGE}"));
            match a.as_str() {
                "--host" => host = Some(value()?),
                "--user" => user = Some(value()?),
                "--port" => port = value()?.parse().map_err(|_| format!("--port takes a number\n{USAGE}"))?,
                "--output" => output = Some(PathBuf::from(value()?)),
                "-h" | "--help" => return Err(USAGE.into()),
                other => return Err(format!("unknown argument {other:?}\n{USAGE}")),
            }
        }
        Ok(Args {
            host: host.ok_or_else(|| format!("--host is needed\n{USAGE}"))?,
            user: user.ok_or_else(|| format!("--user is needed\n{USAGE}"))?,
            port,
            output: output.ok_or_else(|| format!("--output is needed: the file the survey writes, where you choose\n{USAGE}"))?,
        })
    }

    pub fn main() -> i32 {
        let a = match args() {
            Ok(a) => a,
            Err(e) => {
                eprintln!("{e}");
                return 2;
            }
        };
        if a.output.exists() {
            eprintln!("{} exists already: the survey does not overwrite a file. Name another.", a.output.display());
            return 2;
        }
        let password = match rpassword::prompt_password(format!("Password for {} (not shown, not kept): ", a.host)) {
            Ok(p) => p,
            Err(e) => {
                eprintln!("the password could not be read: {e}");
                return 2;
            }
        };
        let account = EmailAccountConfig {
            imap_host: a.host,
            imap_port: a.port,
            smtp_host: String::new(),
            smtp_port: 0,
            username: a.user,
            display_name: None,
        };
        let runtime = match tokio::runtime::Runtime::new() {
            Ok(r) => r,
            Err(e) => {
                eprintln!("the survey could not start: {e}");
                return 1;
            }
        };
        let scratch = std::env::temp_dir();
        // Ctrl-C drops the survey's future, so its temporary directory is removed as on any exit.
        let result = runtime.block_on(async {
            tokio::select! {
                r = sovereign_comms::survey::run_with_progress(&account, &password, GateConfig::builtin(), &scratch, &a.output, |p| {
                    // On the console only, numbers only: never a folder's name, never in the output.
                    eprintln!("folder {} of {}: {} messages", p.folder, p.of, p.messages);
                }) => Some(r),
                _ = tokio::signal::ctrl_c() => None,
            }
        });
        drop(password);
        match result {
            Some(Ok(_)) => {
                println!("The survey is written to {}. Read it first; it holds structure and counts only.", a.output.display());
                0
            }
            Some(Err(e)) => {
                eprintln!("The survey stopped, and wrote nothing: {e}");
                1
            }
            None => {
                eprintln!("Stopped by Ctrl-C: nothing written, the temporary directory removed.");
                130
            }
        }
    }
}
