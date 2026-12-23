//! POSIX conformance of the utility as a process: standard streams, exit
//! status, diagnostics and signals. See `docs/conformance/POSIX.md`.

mod common;

use common::{run, run_in, stderr, stdout, temp_dir};
use std::fs;

#[test]
fn filter_reads_stdin_writes_stdout() {
    let out = run(&[], "# Title\n");
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(stdout(&out), "<h1>Title</h1>\n");
    assert_eq!(stderr(&out), "", "no diagnostics on success");
}

#[test]
fn empty_input_gives_empty_output() {
    let out = run(&[], "");
    assert_eq!((out.status.code(), stdout(&out)), (Some(0), String::new()));
}

#[test]
fn usage_error_exit_status_and_format() {
    for (args, message) in [
        (&["-x"][..], "rrstdown: illegal option -- x\n"),
        (&["-o"][..], "rrstdown: option requires an argument -- o\n"),
        (
            &["--frobnicate"][..],
            "rrstdown: unrecognized option '--frobnicate'\n",
        ),
    ] {
        let out = run(args, "");
        assert_eq!(out.status.code(), Some(2), "{args:?}");
        assert_eq!(stdout(&out), "", "{args:?}: nothing on stdout");
        assert!(
            stderr(&out).starts_with(message),
            "{args:?}: {}",
            stderr(&out)
        );
        assert!(stderr(&out).contains("usage: rrstdown [-o output] [file...]\n"));
    }
}

#[test]
fn file_error_exit_status_and_format() {
    let dir = temp_dir("file-error");
    let out = run_in(Some(&dir), &["missing.md"], "");
    assert_eq!(out.status.code(), Some(1));
    assert_eq!(stdout(&out), "");
    let err = stderr(&out);
    assert!(err.starts_with("rrstdown: missing.md: "), "{err}");
    assert!(!err.contains("os error"), "{err}");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn help_and_version_go_to_stdout() {
    for args in [&["-h"][..], &["--help"], &["-V"], &["--version"]] {
        let out = run(args, "");
        assert_eq!(out.status.code(), Some(0), "{args:?}");
        assert!(!stdout(&out).is_empty(), "{args:?}");
        assert_eq!(stderr(&out), "", "{args:?}");
    }
}

#[test]
fn double_dash_and_dash_operands() {
    let dir = temp_dir("operands");
    fs::write(dir.join("-h"), "*file named -h*").unwrap();
    let out = run_in(Some(&dir), &["--", "-h", "-"], "from stdin");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(stdout(&out), "<p><em>file named -h</em>\nfrom stdin</p>\n");
    fs::remove_dir_all(dir).unwrap();
}

#[test]
fn output_file_is_created_with_content() {
    let dir = temp_dir("output");
    let out = run_in(Some(&dir), &["-o", "out.html"], "x");
    assert_eq!((out.status.code(), stdout(&out)), (Some(0), String::new()));
    assert_eq!(
        fs::read_to_string(dir.join("out.html")).unwrap(),
        "<p>x</p>\n"
    );
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn non_utf8_file_names_work() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let dir = temp_dir("non-utf8-name");
    let name = OsStr::from_bytes(b"caf\xE9.md");
    if fs::write(dir.join(name), "# ok").is_err() {
        // Some file systems (e.g. APFS) reject non-UTF-8 names.
        return;
    }
    let out = common::rrstdown()
        .current_dir(&dir)
        .arg(name)
        .output()
        .unwrap();
    assert_eq!(stdout(&out), "<h1>ok</h1>\n");
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(unix)]
#[test]
fn closed_stdout_ends_with_sigpipe_like_other_filters() {
    use std::io::Write;
    use std::os::unix::process::ExitStatusExt;
    use std::process::Stdio;

    let mut child = common::rrstdown()
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    // Close the read end of stdout before any output is produced.
    drop(child.stdout.take());
    let markdown = "paragraph\n\n".repeat(200_000);
    let _ = child.stdin.take().unwrap().write_all(markdown.as_bytes());
    let out = child.wait_with_output().unwrap();
    assert_eq!(
        out.status.signal(),
        Some(libc_sigpipe()),
        "{:?}",
        out.status
    );
    assert_eq!(stderr(&out), "", "no diagnostic for a closed pipe");
}

#[cfg(unix)]
fn libc_sigpipe() -> i32 {
    13 // SIGPIPE is 13 on every POSIX system Rust supports.
}
