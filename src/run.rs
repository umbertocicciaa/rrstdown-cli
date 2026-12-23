//! Executes a parsed command.
//!
//! Standard input, output and error are passed in, so the whole behavior
//! (exit status, diagnostics, output) can be tested without a process.

use std::borrow::Cow;
use std::ffi::{OsStr, OsString};
use std::fs;
use std::io::{self, Read, Write};
use std::path::Path;

use crate::args::{self, Command, Convert};

/// Exit status: success.
pub(crate) const SUCCESS: u8 = 0;
/// Exit status: an input could not be read or the output could not be written.
pub(crate) const FAILURE: u8 = 1;
/// Exit status: invalid command-line syntax.
pub(crate) const USAGE_ERROR: u8 = 2;

const NAME: &str = "rrstdown";
const USAGE: &str = "usage: rrstdown [-o output] [file...]";
const UTF8_BOM: &[u8] = b"\xEF\xBB\xBF";

const HELP: &str = "\
usage: rrstdown [-o output] [file...]

Convert CommonMark (Markdown) to HTML.

Reads the files in order as one document (standard input if there are none,
or for a file named -) and writes the HTML to standard output.

Options:
  -o output   write the HTML to output instead of standard output
  -h, --help  show this help and exit
  -V, --version
              show version information and exit

Options must come before the files; use -- to end the options.

Exit status:
  0  success
  1  a file could not be read or the output could not be written
  2  invalid command line

Examples:
  rrstdown README.md > README.html
  rrstdown -o book.html intro.md chapter-1.md chapter-2.md
  curl -fsSL https://example.com/notes.md | rrstdown

See rrstdown(1) for details.
";

/// The process's standard streams.
pub(crate) struct Io<R, W, E> {
    pub(crate) stdin: R,
    pub(crate) stdout: W,
    pub(crate) stderr: E,
    /// Whether standard input is an interactive terminal.
    pub(crate) stdin_is_terminal: bool,
    /// Whether standard error is an interactive terminal.
    pub(crate) stderr_is_terminal: bool,
}

/// Runs the utility with the arguments that follow its name and returns the
/// exit status.
pub(crate) fn run<R: Read, W: Write, E: Write>(
    args: impl IntoIterator<Item = OsString>,
    io: &mut Io<R, W, E>,
) -> u8 {
    match args::parse(args) {
        Err(err) => {
            let _ = writeln!(io.stderr, "{NAME}: {err}");
            let _ = writeln!(io.stderr, "{USAGE}");
            let _ = writeln!(io.stderr, "Try '{NAME} -h' for more information.");
            USAGE_ERROR
        }
        Ok(Command::Help) => write_stdout(io, HELP.as_bytes()),
        Ok(Command::Version) => {
            let version = format!(
                "{NAME} (rrstdown-cli) {}\nImplements CommonMark 0.31.2.\nLicense: MIT\n",
                env!("CARGO_PKG_VERSION")
            );
            write_stdout(io, version.as_bytes())
        }
        Ok(Command::Convert(convert)) => run_convert(convert, io),
    }
}

fn run_convert<R: Read, W: Write, E: Write>(convert: Convert, io: &mut Io<R, W, E>) -> u8 {
    let inputs = if convert.inputs.is_empty() {
        vec![OsString::from("-")]
    } else {
        convert.inputs
    };

    if io.stdin_is_terminal && io.stderr_is_terminal && inputs.iter().any(|i| is_std(i)) {
        let _ = writeln!(
            io.stderr,
            "{NAME}: reading Markdown from the terminal; end it with Ctrl-D (Ctrl-Z then Enter on Windows)"
        );
    }

    // Read every input before writing anything, so a failed read never
    // leaves a partial output, and `-o` may name one of the inputs.
    let mut markdown = String::new();
    let mut failed = false;
    for input in &inputs {
        let bytes = if is_std(input) {
            let mut buf = Vec::new();
            io.stdin.read_to_end(&mut buf).map(|_| buf)
        } else {
            fs::read(input)
        };
        match bytes {
            Ok(bytes) => append_input(&mut markdown, &bytes, input, &mut io.stderr),
            Err(err) => {
                failed = true;
                report(&mut io.stderr, &display_input(input), &err);
                if err.kind() == io::ErrorKind::NotFound
                    && input.as_encoded_bytes().starts_with(b"-")
                {
                    let _ = writeln!(
                        io.stderr,
                        "{NAME}: note: options must come before the files; for a file whose name \
                         starts with -, write ./{}",
                        input.to_string_lossy()
                    );
                }
            }
        }
    }
    if failed {
        return FAILURE;
    }

    let html = rrstdown::compile(&markdown);
    match convert.output {
        Some(path) if !is_std(&path) => match fs::write(&path, html) {
            Ok(()) => SUCCESS,
            Err(err) => {
                report(
                    &mut io.stderr,
                    &Path::new(&path).display().to_string(),
                    &err,
                );
                FAILURE
            }
        },
        _ => write_stdout(io, html.as_bytes()),
    }
}

/// Appends one input to the document: strips a UTF-8 byte order mark,
/// replaces invalid UTF-8 with U+FFFD (with a warning), and makes sure
/// consecutive inputs are separated by a line ending.
fn append_input(markdown: &mut String, bytes: &[u8], input: &OsStr, stderr: &mut impl Write) {
    let bytes = bytes.strip_prefix(UTF8_BOM).unwrap_or(bytes);
    let text = String::from_utf8_lossy(bytes);
    if let Cow::Owned(_) = text {
        let _ = writeln!(
            stderr,
            "{NAME}: {}: warning: invalid UTF-8 replaced with U+FFFD",
            display_input(input)
        );
    }
    if !text.is_empty() && !markdown.is_empty() && !markdown.ends_with(['\n', '\r']) {
        markdown.push('\n');
    }
    markdown.push_str(&text);
}

fn write_stdout<R, W: Write, E: Write>(io: &mut Io<R, W, E>, bytes: &[u8]) -> u8 {
    match io.stdout.write_all(bytes).and_then(|()| io.stdout.flush()) {
        Ok(()) => SUCCESS,
        // The reader went away (Unix normally ends the process with SIGPIPE
        // first); there is nobody left to tell.
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => FAILURE,
        Err(err) => {
            report(&mut io.stderr, "standard output", &err);
            FAILURE
        }
    }
}

fn is_std(operand: &OsStr) -> bool {
    operand == "-"
}

fn display_input(input: &OsStr) -> String {
    if is_std(input) {
        "standard input".to_owned()
    } else {
        Path::new(input).display().to_string()
    }
}

/// Writes `rrstdown: <subject>: <reason>`.
fn report(stderr: &mut impl Write, subject: &str, err: &io::Error) {
    let _ = writeln!(stderr, "{NAME}: {subject}: {}", describe(err));
}

/// The system's description of an error, without Rust's ` (os error N)` suffix.
fn describe(err: &io::Error) -> String {
    let text = err.to_string();
    match (err.raw_os_error(), text.rfind(" (os error ")) {
        (Some(_), Some(i)) => text[..i].to_owned(),
        _ => text,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::path::PathBuf;

    struct Outcome {
        status: u8,
        stdout: String,
        stderr: String,
    }

    fn run_with(args: &[&OsStr], stdin: &[u8], terminals: bool) -> Outcome {
        let mut io = Io {
            stdin,
            stdout: Vec::new(),
            stderr: Vec::new(),
            stdin_is_terminal: terminals,
            stderr_is_terminal: terminals,
        };
        let status = run(args.iter().map(|a| a.to_os_string()), &mut io);
        Outcome {
            status,
            stdout: String::from_utf8(io.stdout).unwrap(),
            stderr: String::from_utf8(io.stderr).unwrap(),
        }
    }

    fn run_args(args: &[&str], stdin: &str) -> Outcome {
        let args: Vec<&OsStr> = args.iter().map(OsStr::new).collect();
        run_with(&args, stdin.as_bytes(), false)
    }

    /// A fresh directory for one test.
    fn temp_dir(test: &str) -> PathBuf {
        let dir = env::temp_dir().join(format!("rrstdown-cli-unit-{}-{test}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn stdin_to_stdout() {
        let out = run_args(&[], "# Hi\n");
        assert_eq!(
            (out.status, out.stdout.as_str(), out.stderr.as_str()),
            (0, "<h1>Hi</h1>\n", "")
        );
        let out = run_args(&["-"], "*a*");
        assert_eq!(out.stdout, "<p><em>a</em></p>\n");
    }

    #[test]
    fn files_are_one_document_in_order() {
        let dir = temp_dir("order");
        fs::write(dir.join("a.md"), "[x]\n").unwrap();
        // No final newline: a line ending is inserted before the next input.
        fs::write(dir.join("b.md"), "# B").unwrap();
        fs::write(dir.join("c.md"), "[x]: /url\n").unwrap();
        fs::write(dir.join("empty.md"), "").unwrap();
        let path = |f: &str| dir.join(f).into_os_string();
        let (a, b, c, e) = (path("a.md"), path("b.md"), path("c.md"), path("empty.md"));
        let out = run_with(&[&a, &e, &b, &c], b"", false);
        assert_eq!(out.stdout, "<p><a href=\"/url\">x</a></p>\n<h1>B</h1>\n");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn stdin_between_files() {
        let dir = temp_dir("stdin-between");
        fs::write(dir.join("a.md"), "a\n\n").unwrap();
        let a = dir.join("a.md").into_os_string();
        let dash = OsString::from("-");
        let out = run_with(&[&a, &dash, &a], b"b\n\n", false);
        assert_eq!(out.stdout, "<p>a</p>\n<p>b</p>\n<p>a</p>\n");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn output_file_and_same_file_as_input() {
        let dir = temp_dir("output");
        let file = dir.join("doc.md");
        fs::write(&file, "*x*").unwrap();
        let file_arg = file.clone().into_os_string();
        let out = run_with(&[OsStr::new("-o"), &file_arg, &file_arg], b"", false);
        assert_eq!(
            (out.status, out.stdout.as_str(), out.stderr.as_str()),
            (0, "", "")
        );
        assert_eq!(fs::read_to_string(&file).unwrap(), "<p><em>x</em></p>\n");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn dash_output_is_stdout() {
        let out = run_args(&["-o", "-"], "x");
        assert_eq!(out.stdout, "<p>x</p>\n");
    }

    #[test]
    fn unreadable_inputs_are_all_reported_and_nothing_is_written() {
        let dir = temp_dir("unreadable");
        let out_file = dir.join("out.html");
        let missing = dir.join("missing.md").into_os_string();
        let args = [
            OsStr::new("-o"),
            out_file.as_os_str(),
            &missing,
            OsStr::new("-x"),
            dir.as_os_str(),
        ];
        let out = run_with(&args, b"", false);
        assert_eq!(out.status, FAILURE);
        assert!(!out_file.exists());
        let lines: Vec<&str> = out.stderr.lines().collect();
        assert_eq!(lines.len(), 4, "{}", out.stderr);
        assert!(lines[0].starts_with(&format!("rrstdown: {}: ", Path::new(&missing).display())));
        assert!(lines[1].starts_with("rrstdown: -x: "));
        assert!(lines[2].starts_with("rrstdown: note: options must come before the files"));
        assert!(lines[2].ends_with("write ./-x"));
        assert!(lines[3].starts_with(&format!("rrstdown: {}: ", dir.display())));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unwritable_output() {
        let dir = temp_dir("unwritable");
        let target = dir.join("no-such-dir").join("out.html");
        let out = run_with(&[OsStr::new("-o"), target.as_os_str()], b"x", false);
        assert_eq!(out.status, FAILURE);
        assert!(
            out.stderr
                .starts_with(&format!("rrstdown: {}: ", target.display()))
        );
        assert_eq!(out.stderr.lines().count(), 1);
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn usage_errors() {
        let out = run_args(&["-x"], "");
        assert_eq!(out.status, USAGE_ERROR);
        assert_eq!(out.stdout, "");
        assert_eq!(
            out.stderr,
            "rrstdown: illegal option -- x\nusage: rrstdown [-o output] [file...]\n\
             Try 'rrstdown -h' for more information.\n"
        );
        assert_eq!(run_args(&["-o"], "").status, USAGE_ERROR);
    }

    #[test]
    fn help_and_version() {
        let out = run_args(&["-h"], "");
        assert_eq!((out.status, out.stderr.as_str()), (0, ""));
        assert!(
            out.stdout
                .starts_with("usage: rrstdown [-o output] [file...]\n")
        );
        assert!(
            out.stdout.lines().all(|l| l.chars().count() <= 80),
            "help fits 80 columns"
        );
        let out = run_args(&["-V"], "");
        assert_eq!(out.status, 0);
        assert!(out.stdout.starts_with(&format!(
            "rrstdown (rrstdown-cli) {}\n",
            env!("CARGO_PKG_VERSION")
        )));
    }

    #[test]
    fn bom_and_invalid_utf8() {
        let out = run_with(&[], b"\xEF\xBB\xBF# T\n", false);
        assert_eq!(
            (out.stdout.as_str(), out.stderr.as_str()),
            ("<h1>T</h1>\n", "")
        );
        let out = run_with(&[], b"a\xFFb", false);
        assert_eq!(out.status, 0);
        assert_eq!(out.stdout, "<p>a\u{FFFD}b</p>\n");
        assert_eq!(
            out.stderr,
            "rrstdown: standard input: warning: invalid UTF-8 replaced with U+FFFD\n"
        );
    }

    #[test]
    fn terminal_hint_only_when_interactive() {
        let out = run_with(&[], b"x", true);
        assert!(
            out.stderr
                .starts_with("rrstdown: reading Markdown from the terminal")
        );
        assert_eq!(out.stdout, "<p>x</p>\n");
        assert_eq!(run_with(&[], b"x", false).stderr, "");
        let named = temp_dir("hint");
        fs::write(named.join("a.md"), "x").unwrap();
        let a = named.join("a.md").into_os_string();
        assert_eq!(run_with(&[&a], b"", true).stderr, "");
        fs::remove_dir_all(named).unwrap();
    }

    /// A writer that fails like a closed pipe or a full disk.
    struct Failing(io::ErrorKind);

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> io::Result<usize> {
            Err(io::Error::from(self.0))
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn run_failing_stdout(kind: io::ErrorKind) -> (u8, String) {
        let mut io = Io {
            stdin: &b"x"[..],
            stdout: Failing(kind),
            stderr: Vec::new(),
            stdin_is_terminal: false,
            stderr_is_terminal: false,
        };
        let status = run(Vec::new(), &mut io);
        (status, String::from_utf8(io.stderr).unwrap())
    }

    #[test]
    fn stdout_write_errors() {
        assert_eq!(
            run_failing_stdout(io::ErrorKind::BrokenPipe),
            (FAILURE, String::new())
        );
        let (status, stderr) = run_failing_stdout(io::ErrorKind::StorageFull);
        assert_eq!(status, FAILURE);
        assert!(
            stderr.starts_with("rrstdown: standard output: "),
            "{stderr}"
        );
    }

    #[test]
    fn describe_strips_os_error_suffix() {
        let os = io::Error::from_raw_os_error(2);
        assert!(!describe(&os).contains("os error"));
        let custom = io::Error::other("custom (os error 5)");
        assert_eq!(describe(&custom), "custom (os error 5)");
    }
}
