//! Command-line parsing following the POSIX Utility Syntax Guidelines
//! (IEEE Std 1003.1, Base Definitions, 12.2).
//!
//! Synopsis: `rrstdown [-o output] [file...]`
//!
//! - Options are single alphanumeric characters preceded by `-` (G3, G4) and
//!   may be grouped behind one `-` (G5).
//! - The option-argument of `-o` is required (G7) and may be the next
//!   argument (G6) or the rest of the same argument, as `getopt()` allows.
//! - Option parsing stops at the first operand (G9) or at `--` (G10);
//!   everything after is an operand, even if it starts with `-`.
//! - A lone `-` is an operand meaning standard input or output (G13).
//! - A repeated `-o` is processed in order, so the last one wins (G11).
//!
//! `--help` and `--version` are accepted as extensions; they cannot be
//! confused with conforming usage.

use std::ffi::{OsStr, OsString};

/// What the user asked for.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Command {
    Help,
    Version,
    Convert(Convert),
}

/// A conversion request.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Convert {
    /// Output path; `None` (or `-`) means standard output.
    pub(crate) output: Option<OsString>,
    /// Input operands in order; empty means standard input.
    pub(crate) inputs: Vec<OsString>,
}

/// A command-line syntax error.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum UsageError {
    /// An option character that is not recognized.
    IllegalOption(char),
    /// A long option that is not recognized.
    UnrecognizedLongOption(OsString),
    /// An option that requires an option-argument was given none.
    MissingArgument(char),
}

impl std::fmt::Display for UsageError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Wording of the traditional getopt() diagnostics.
        match self {
            UsageError::IllegalOption(c) => write!(f, "illegal option -- {}", c.escape_debug()),
            UsageError::UnrecognizedLongOption(option) => {
                write!(f, "unrecognized option '{}'", option.to_string_lossy())
            }
            UsageError::MissingArgument(c) => write!(f, "option requires an argument -- {c}"),
        }
    }
}

/// Parses the arguments that follow the utility name.
pub(crate) fn parse(args: impl IntoIterator<Item = OsString>) -> Result<Command, UsageError> {
    let mut args = args.into_iter();
    let mut convert = Convert::default();
    let mut help = false;
    let mut version = false;

    while let Some(arg) = args.next() {
        let bytes = arg.as_encoded_bytes();
        if bytes == b"--" {
            break;
        }
        if bytes == b"--help" {
            help = true;
            continue;
        }
        if bytes == b"--version" {
            version = true;
            continue;
        }
        if bytes.starts_with(b"--") {
            return Err(UsageError::UnrecognizedLongOption(arg));
        }
        if bytes.len() < 2 || bytes[0] != b'-' {
            // The first operand ends option parsing.
            convert.inputs.push(arg);
            break;
        }

        // A group of options, e.g. `-hV` or `-ofile`.
        let mut i = 1;
        while i < bytes.len() {
            match bytes[i] {
                b'h' => help = true,
                b'V' => version = true,
                b'o' => {
                    let attached = &bytes[i + 1..];
                    let value = if attached.is_empty() {
                        args.next().ok_or(UsageError::MissingArgument('o'))?
                    } else {
                        // SAFETY: `attached` starts right after the ASCII
                        // byte `o`, a valid UTF-8 boundary, so it is a
                        // valid split of the encoded bytes.
                        #[allow(unsafe_code)]
                        unsafe { OsStr::from_encoded_bytes_unchecked(attached) }.to_owned()
                    };
                    convert.output = Some(value);
                    break;
                }
                _ => return Err(UsageError::IllegalOption(option_char(&bytes[i..]))),
            }
            i += 1;
        }
    }

    convert.inputs.extend(args);
    Ok(if help {
        Command::Help
    } else if version {
        Command::Version
    } else {
        Command::Convert(convert)
    })
}

/// The (possibly multi-byte) option character at the start of `bytes`.
fn option_char(bytes: &[u8]) -> char {
    String::from_utf8_lossy(bytes)
        .chars()
        .next()
        .unwrap_or(char::REPLACEMENT_CHARACTER)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse_strs(args: &[&str]) -> Result<Command, UsageError> {
        parse(args.iter().map(OsString::from))
    }

    /// The expected result of `parse` for a conversion.
    #[allow(clippy::unnecessary_wraps, reason = "compared with parse()'s Result")]
    fn convert(output: Option<&str>, inputs: &[&str]) -> Result<Command, UsageError> {
        Ok(Command::Convert(Convert {
            output: output.map(OsString::from),
            inputs: inputs.iter().map(OsString::from).collect(),
        }))
    }

    #[test]
    fn no_arguments_reads_stdin_writes_stdout() {
        assert_eq!(parse_strs(&[]), convert(None, &[]));
    }

    #[test]
    fn operands_in_order() {
        assert_eq!(
            parse_strs(&["a.md", "b.md"]),
            convert(None, &["a.md", "b.md"])
        );
    }

    #[test]
    fn output_option_separate_or_attached() {
        // Guideline 6, and getopt()'s attached form.
        assert_eq!(
            parse_strs(&["-o", "out.html", "a.md"]),
            convert(Some("out.html"), &["a.md"])
        );
        assert_eq!(
            parse_strs(&["-oout.html", "a.md"]),
            convert(Some("out.html"), &["a.md"])
        );
    }

    #[test]
    fn option_argument_may_start_with_dash() {
        assert_eq!(parse_strs(&["-o", "-"]), convert(Some("-"), &[]));
        assert_eq!(parse_strs(&["-o", "-h"]), convert(Some("-h"), &[]));
    }

    #[test]
    fn option_argument_is_required() {
        // Guideline 7.
        assert_eq!(parse_strs(&["-o"]), Err(UsageError::MissingArgument('o')));
    }

    #[test]
    fn grouped_options() {
        // Guideline 5.
        assert_eq!(parse_strs(&["-hV"]), Ok(Command::Help));
        assert_eq!(parse_strs(&["-Vo", "x"]), Ok(Command::Version));
    }

    #[test]
    fn options_end_at_first_operand() {
        // Guideline 9: after an operand, `-o` is an operand too.
        assert_eq!(
            parse_strs(&["a.md", "-o", "x"]),
            convert(None, &["a.md", "-o", "x"])
        );
    }

    #[test]
    fn double_dash_ends_options() {
        // Guideline 10.
        assert_eq!(parse_strs(&["--", "-h"]), convert(None, &["-h"]));
        assert_eq!(
            parse_strs(&["-o", "x", "--", "--"]),
            convert(Some("x"), &["--"])
        );
    }

    #[test]
    fn lone_dash_is_an_operand() {
        // Guideline 13.
        assert_eq!(parse_strs(&["-", "a.md"]), convert(None, &["-", "a.md"]));
    }

    #[test]
    fn repeated_option_last_wins() {
        // Guideline 11.
        assert_eq!(parse_strs(&["-o", "a", "-o", "b"]), convert(Some("b"), &[]));
    }

    #[test]
    fn help_and_version() {
        assert_eq!(parse_strs(&["-h"]), Ok(Command::Help));
        assert_eq!(parse_strs(&["--help"]), Ok(Command::Help));
        assert_eq!(parse_strs(&["-V"]), Ok(Command::Version));
        assert_eq!(parse_strs(&["--version"]), Ok(Command::Version));
        assert_eq!(parse_strs(&["-V", "-h"]), Ok(Command::Help));
    }

    #[test]
    fn unknown_options() {
        assert_eq!(parse_strs(&["-x"]), Err(UsageError::IllegalOption('x')));
        assert_eq!(parse_strs(&["-hx"]), Err(UsageError::IllegalOption('x')));
        assert_eq!(parse_strs(&["-é"]), Err(UsageError::IllegalOption('é')));
        assert_eq!(parse_strs(&["-hé"]), Err(UsageError::IllegalOption('é')));
        assert_eq!(
            parse_strs(&["--output"]),
            Err(UsageError::UnrecognizedLongOption("--output".into()))
        );
    }

    #[test]
    fn diagnostics_wording() {
        assert_eq!(
            UsageError::IllegalOption('x').to_string(),
            "illegal option -- x"
        );
        assert_eq!(
            UsageError::IllegalOption('\n').to_string(),
            "illegal option -- \\n"
        );
        assert_eq!(
            UsageError::MissingArgument('o').to_string(),
            "option requires an argument -- o"
        );
        assert_eq!(
            UsageError::UnrecognizedLongOption("--x".into()).to_string(),
            "unrecognized option '--x'"
        );
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_operands_are_preserved() {
        use std::os::unix::ffi::OsStringExt;
        let name = OsString::from_vec(vec![b'a', 0xFF]);
        let attached = OsString::from_vec(vec![b'-', b'o', 0xFE]);
        assert_eq!(
            parse([attached, name.clone()]),
            Ok(Command::Convert(Convert {
                output: Some(OsString::from_vec(vec![0xFE])),
                inputs: vec![name],
            }))
        );
    }

    #[cfg(unix)]
    #[test]
    fn non_utf8_illegal_option() {
        use std::os::unix::ffi::OsStringExt;
        let arg = OsString::from_vec(vec![b'-', 0xFF]);
        assert_eq!(
            parse([arg]),
            Err(UsageError::IllegalOption(char::REPLACEMENT_CHARACTER))
        );
    }
}
