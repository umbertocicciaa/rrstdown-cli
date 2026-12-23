//! Task scenarios of the ISO/IEC 25022 quality-in-use measurement plan
//! (`docs/quality/ISO-IEC-25022.md`). Each test performs one task the way
//! the documentation tells a user to, and checks that the task's goal is
//! reached; together they give the automated task-completion measure.

mod common;

use common::{run, run_in, stderr, stdout, temp_dir};
use std::fs;

/// T1: convert a Markdown file to an HTML file.
#[test]
fn t1_convert_a_file_to_a_file() {
    let dir = temp_dir("t1");
    fs::write(dir.join("README.md"), "# Project\n\nHello *world*.\n").unwrap();
    let out = run_in(Some(&dir), &["-o", "README.html", "README.md"], "");
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        fs::read_to_string(dir.join("README.html")).unwrap(),
        "<h1>Project</h1>\n<p>Hello <em>world</em>.</p>\n"
    );
    fs::remove_dir_all(dir).unwrap();
}

/// T2: use the tool in a pipeline (standard input to standard output).
#[test]
fn t2_convert_in_a_pipeline() {
    let out = run(&[], "- one\n- two\n");
    assert!(out.status.success());
    assert_eq!(stdout(&out), "<ul>\n<li>one</li>\n<li>two</li>\n</ul>\n");
}

/// T3: combine several files into one HTML document.
#[test]
fn t3_combine_several_files() {
    let dir = temp_dir("t3");
    fs::write(dir.join("1.md"), "# Chapter 1").unwrap();
    fs::write(dir.join("2.md"), "# Chapter 2\n").unwrap();
    let out = run_in(Some(&dir), &["-o", "book.html", "1.md", "2.md"], "");
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        fs::read_to_string(dir.join("book.html")).unwrap(),
        "<h1>Chapter 1</h1>\n<h1>Chapter 2</h1>\n"
    );
    fs::remove_dir_all(dir).unwrap();
}

/// T4: convert a file in place (output overwrites the input).
#[test]
fn t4_convert_in_place() {
    let dir = temp_dir("t4");
    fs::write(dir.join("page"), "**bold**").unwrap();
    let out = run_in(Some(&dir), &["-o", "page", "page"], "");
    assert!(out.status.success(), "{}", stderr(&out));
    assert_eq!(
        fs::read_to_string(dir.join("page")).unwrap(),
        "<p><strong>bold</strong></p>\n"
    );
    fs::remove_dir_all(dir).unwrap();
}

/// T5: find out how to use the tool from the tool itself.
#[test]
fn t5_learn_usage_from_help() {
    let help = stdout(&run(&["-h"], ""));
    for needed in [
        "usage: rrstdown [-o output] [file...]",
        "-o output",
        "Exit status:",
        "Examples:",
    ] {
        assert!(help.contains(needed), "help lacks {needed:?}");
    }
}

/// T6: recover from a mistyped option using only the error message.
#[test]
fn t6_recover_from_a_mistyped_option() {
    let err = stderr(&run(&["-O", "out.html"], ""));
    assert!(
        err.contains("illegal option -- O"),
        "names the problem: {err}"
    );
    assert!(
        err.contains("usage: rrstdown [-o output]"),
        "shows the right form: {err}"
    );
    assert!(err.contains("rrstdown -h"), "points to help: {err}");
}

/// T7: recover from options placed after the files.
#[test]
fn t7_recover_from_options_after_files() {
    let dir = temp_dir("t7");
    fs::write(dir.join("a.md"), "a").unwrap();
    let out = run_in(Some(&dir), &["a.md", "-o", "a.html"], "");
    assert_eq!(out.status.code(), Some(1));
    assert!(
        !dir.join("a.html").exists(),
        "no partial or misplaced output"
    );
    let err = stderr(&out);
    assert!(
        err.contains("options must come before the files"),
        "explains the fix: {err}"
    );
    fs::remove_dir_all(dir).unwrap();
}
