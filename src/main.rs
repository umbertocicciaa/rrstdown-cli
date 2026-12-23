//! `rrstdown`: converts CommonMark (Markdown) to HTML.
//!
//! See `rrstdown -h` and the rrstdown(1) manual page (`doc/rrstdown.1`).

#![deny(unsafe_code)]

mod args;
mod run;

use std::env;
use std::io::{self, IsTerminal};
use std::process::ExitCode;

fn main() -> ExitCode {
    restore_default_sigpipe();
    let mut io = run::Io {
        stdin: io::stdin().lock(),
        stdout: io::stdout().lock(),
        stderr: io::stderr().lock(),
        stdin_is_terminal: io::stdin().is_terminal(),
        stderr_is_terminal: io::stderr().is_terminal(),
    };
    ExitCode::from(run::run(env::args_os().skip(1), &mut io))
}

/// Rust ignores SIGPIPE by default; restore the POSIX default so that, like
/// other filters, `rrstdown | head` ends quietly when the reader exits.
#[cfg(unix)]
fn restore_default_sigpipe() {
    // SAFETY: called once at startup, before any other thread exists;
    // setting a signal's disposition to SIG_DFL has no other preconditions.
    #[allow(unsafe_code)]
    unsafe {
        libc::signal(libc::SIGPIPE, libc::SIG_DFL);
    }
}

#[cfg(not(unix))]
fn restore_default_sigpipe() {}
