# POSIX conformance

Reference: POSIX.1-2024, IEEE Std 1003.1-2024 / ISO/IEC/IEEE 9945. XBD means
the Base Definitions volume, XCU the Shell and Utilities volume.

`rrstdown` is not a POSIX-specified utility. It is written so that a user who
knows the POSIX utility conventions, and a script written for them, find
nothing unexpected. Its manual page, [`doc/rrstdown.1`](../../doc/rrstdown.1),
uses the section layout of an XCU utility description.

## Utility Syntax Guidelines (XBD 12.2)

Synopsis: `rrstdown [-o output] [file...]`

| Guideline | Requirement | Behavior | Verified by |
|---|---|---|---|
| 1 | Utility name 2–9 characters, lowercase letters and digits | `rrstdown` (8) | — |
| 2 | Name contains only lowercase letters and digits | yes | — |
| 3 | Each option name is one alphanumeric character | `-o`, `-h`, `-V` | `args::tests::unknown_options` |
| 4 | Options are preceded by `-` | yes | `args::tests::unknown_options` |
| 5 | Options without arguments can be grouped behind one `-` | `-hV`, `-ho file` | `args::tests::grouped_options` |
| 6 | An option and its argument are separate arguments (attached accepted) | `-o out`, `-oout` | `args::tests::output_option_separate_or_attached` |
| 7 | Option arguments are not optional | `-o` without an argument is a usage error | `args::tests::option_argument_is_required` |
| 8 | Multiple option arguments are one argument | not applicable (`-o` takes one pathname) | — |
| 9 | All options precede operands | the first operand ends option parsing; `a.md -o x` treats `-o` and `x` as files | `args::tests::options_end_at_first_operand`, `tests/scenarios.rs::t7_*` |
| 10 | `--` ends the options and is otherwise ignored | yes | `args::tests::double_dash_ends_options`, `tests/posix.rs::double_dash_and_dash_operands` |
| 11 | Order of options relative to each other has no effect, except where documented | documented: a repeated `-o` uses the last one | `args::tests::repeated_option_last_wins` |
| 12 | Order of operands may matter | it does: files are joined in order | `run::tests::files_are_one_document_in_order` |
| 13 | `-` as an operand means standard input | yes, also between files; `-o -` means standard output | `args::tests::lone_dash_is_an_operand`, `run::tests::stdin_between_files`, `run::tests::dash_output_is_stdout` |
| 14 | An argument starting with `-` that is not `--` is an option, until an operand is seen | yes; the option argument of `-o` may start with `-` | `args::tests::option_argument_may_start_with_dash` |

Extensions, as allowed by XBD 12.2: `--help` and `--version`. Any other
argument starting with `--` is a usage error rather than an operand.

Option arguments and operands are handled as raw bytes on Unix
(`OsString`), so pathnames that are not valid UTF-8 work
(`args::tests::non_utf8_operands_are_preserved`,
`tests/posix.rs::non_utf8_file_names_work`).

## Utility description defaults (XCU 1.4)

| Section | Behavior | Verified by |
|---|---|---|
| STDIN | Read only when no file operands are given, or for `-` | `run::tests::stdin_to_stdout`, `tests/posix.rs::filter_reads_stdin_writes_stdout` |
| INPUT FILES | Text files; a UTF-8 BOM is ignored; invalid UTF-8 is replaced and warned about | `run::tests::bom_and_invalid_utf8` |
| ENVIRONMENT VARIABLES | None. Output does not depend on the locale; messages are English | — |
| ASYNCHRONOUS EVENTS | Default. SIGPIPE is restored to `SIG_DFL` at start-up (the Rust runtime ignores it by default), so a closed pipe ends the process with SIGPIPE like `cat` | `tests/posix.rs::closed_stdout_ends_with_sigpipe_like_other_filters` |
| STDOUT | Only the HTML, help or version text | `tests/posix.rs::help_and_version_go_to_stdout` |
| STDERR | Only diagnostics, formatted `rrstdown: subject: message` | `tests/posix.rs::usage_error_exit_status_and_format`, `tests/posix.rs::file_error_exit_status_and_format` |
| OUTPUT FILES | The `-o` pathname, created or truncated | `tests/posix.rs::output_file_is_created_with_content` |
| EXIT STATUS | 0 success, 1 file or output error, 2 usage error (`>0` means an error, as XCU 1.4 requires) | `tests/posix.rs`, `run::tests::usage_errors` |
| CONSEQUENCES OF ERRORS | All inputs are read before any output is written; on a read error, nothing is written | `run::tests::unreadable_inputs_are_all_reported_and_nothing_is_written` |

## Diagnostics (XCU 1.4, "STDERR")

- A usage error writes the reason, the synopsis and a pointer to `-h`, and
  exits with 2. The wording follows `getopt()` (XSH): `illegal option -- x`,
  `option requires an argument -- o`.
- File errors give the pathname and the system's description (`strerror`
  text, without Rust's `(os error N)` suffix).
- Every input that cannot be read is reported, not only the first.
- Nothing is written to standard error on success, except a one-line reminder
  when standard input and standard error are both terminals and standard
  input is about to be read.

## Portability

| Area | Decision |
|---|---|
| Platforms | Linux (glibc and musl), macOS, Windows. Unix-only behavior (SIGPIPE, non-UTF-8 names) is compiled conditionally |
| Line endings | LF, CRLF and CR in input are all accepted, as CommonMark requires; output uses LF |
| Binary dependencies | Release binaries for Linux are static (musl); the container image is `FROM scratch` |
| `unsafe` | Two blocks, each with a `SAFETY` comment: restoring SIGPIPE, and slicing an `OsStr` at an ASCII byte. `main.rs` denies `unsafe_code` elsewhere |
