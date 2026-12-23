//! Helpers shared by the integration tests.

#![allow(dead_code, reason = "each test crate uses a subset")]
#![allow(
    clippy::must_use_candidate,
    clippy::missing_panics_doc,
    reason = "test helpers panic by design"
)]

use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Output, Stdio};

/// The `rrstdown` binary under test.
pub(crate) fn rrstdown() -> Command {
    Command::new(env!("CARGO_BIN_EXE_rrstdown"))
}

/// Runs `rrstdown` with `args`, feeding `stdin`.
pub(crate) fn run(args: &[&str], stdin: &str) -> Output {
    run_in(None, args, stdin)
}

/// Like [`run`], in working directory `dir`.
pub(crate) fn run_in(dir: Option<&PathBuf>, args: &[&str], stdin: &str) -> Output {
    let mut command = rrstdown();
    command
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    let mut child = command.spawn().expect("spawn rrstdown");
    child
        .stdin
        .take()
        .expect("stdin")
        .write_all(stdin.as_bytes())
        .expect("write stdin");
    child.wait_with_output().expect("wait for rrstdown")
}

pub(crate) fn stdout(output: &Output) -> String {
    String::from_utf8(output.stdout.clone()).expect("UTF-8 stdout")
}

pub(crate) fn stderr(output: &Output) -> String {
    String::from_utf8(output.stderr.clone()).expect("UTF-8 stderr")
}

/// A fresh, empty directory unique to `name` and this process.
pub(crate) fn temp_dir(name: &str) -> PathBuf {
    let dir = env::temp_dir().join(format!("rrstdown-cli-it-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("create temp dir");
    dir
}
