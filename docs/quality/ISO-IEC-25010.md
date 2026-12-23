# Product quality requirements (ISO/IEC 25010:2023)

ISO/IEC 25010:2023 defines nine product quality characteristics. This
document gives requirements for `rrstdown` under each one that applies,
with an ID, a pass criterion and how it is verified. Requirements are
checked in CI unless the verification says "review" (checked by a person
for each release) or "release" (checked by the release workflow).

The conversion itself is done by the
[`rrstdown`](https://github.com/umbertocicciaa/rrstdown) library, which has
its own tests (the full CommonMark 0.31.2 spec suite, pathological inputs and
coverage). The requirements here are about the command-line tool.

## 1. Functional suitability

| ID | Requirement | Criterion | Verification |
|---|---|---|---|
| FS-1 Completeness | Converts files, standard input, several inputs, to a file or standard output | All task scenarios pass | `tests/scenarios.rs` |
| FS-2 Correctness | Output is the CommonMark 0.31.2 rendering of the input | Library passes 652/652 spec examples; CLI output equals `rrstdown::compile` of the joined input | library CI; `run::tests` |
| FS-3 Appropriateness | No option exists that a documented task does not need | Every option appears in a task in [ISO-IEC-25022.md](ISO-IEC-25022.md) | review |

## 2. Performance efficiency

| ID | Requirement | Criterion | Verification |
|---|---|---|---|
| PE-1 Time behaviour | Conversion is linear in input size | Library pathological tests finish within their time limits | library CI |
| PE-2 Resource utilization | Memory is proportional to input size; nesting depth cannot overflow the stack | Library deep-nesting tests pass on the default stack | library CI |
| PE-3 Capacity | 100 000+ paragraphs through a pipe | Completes | `tests/posix.rs::closed_stdout_ends_with_sigpipe_like_other_filters` (2.4 MB input) |

## 3. Compatibility

| ID | Requirement | Criterion | Verification |
|---|---|---|---|
| CO-1 Interoperability | Behaves as a POSIX filter: streams, `-`, `--`, exit status, SIGPIPE | Every row of [POSIX.md](../conformance/POSIX.md) has a passing test | `tests/posix.rs`, unit tests |
| CO-2 Co-existence | Writes nothing but the `-o` file; reads no configuration or environment | No file other than the output is created | review; `tests/posix.rs::output_file_is_created_with_content` |

## 4. Interaction capability

(Called *usability* in ISO/IEC 25010:2011.) See [ISO-9241.md](ISO-9241.md)
for the design principles.

| ID | Requirement | Criterion | Verification |
|---|---|---|---|
| IC-1 Appropriateness recognizability | `-h` says in one sentence what the tool does | First line after the synopsis describes it | `tests/scenarios.rs::t5_learn_usage_from_help` |
| IC-2 Learnability | `-h` shows the synopsis, every option, exit status and examples | Present | `tests/scenarios.rs::t5_learn_usage_from_help` |
| IC-3 Operability | Works with no options for the common case | `rrstdown file` and `… \| rrstdown` work | `tests/scenarios.rs::t1_*`, `t2_*` |
| IC-4 User error protection | Mistakes produce no output and a message that says how to fix them | Usage errors name the problem, show the synopsis and point to `-h`; options placed after files get a note | `tests/scenarios.rs::t6_*`, `t7_*` |
| IC-5 User engagement | Messages are short, plain and consistent (`rrstdown: subject: message`) | review of every message | review; `run::tests::*` |
| IC-6 Inclusivity | Text only; no colour, no animation, no terminal control sequences | review | review |
| IC-7 User assistance | Man page with POSIX sections; README with examples | `mandoc -Tlint` passes | CI |
| IC-8 Self-descriptiveness | Waiting for terminal input is announced | Hint when stdin and stderr are terminals | `run::tests::terminal_hint_only_when_interactive` |

## 5. Reliability

| ID | Requirement | Criterion | Verification |
|---|---|---|---|
| RE-1 Faultlessness | No panic on any input | Library fuzz-style pathological tests; CLI decodes invalid UTF-8 instead of failing | library CI; `run::tests::bom_and_invalid_utf8` |
| RE-2 Availability | No network, no services | — | review |
| RE-3 Fault tolerance | One unreadable input does not hide errors in the others | Every failed input is reported | `run::tests::unreadable_inputs_are_all_reported_and_nothing_is_written` |
| RE-4 Recoverability | A failed run leaves the previous output file unchanged | No output is written when an input fails | same test |

## 6. Security

| ID | Requirement | Criterion | Verification |
|---|---|---|---|
| SE-1 Confidentiality | Reads only the named files; no network | — | review |
| SE-2 Integrity | No `unsafe` beyond two documented blocks | `#![deny(unsafe_code)]`; each block has `SAFETY` | clippy in CI |
| SE-3 Authenticity | Release binaries have SHA-256 checksums and build-provenance attestations | Release assets include `SHA256SUMS` and attestations | release |
| SE-4 Accountability | Release is built from a tag by CI only | Tag-triggered workflow | release |
| SE-5 Resistance | Raw HTML passes through as CommonMark requires; documented | Man page EXTENDED DESCRIPTION warns about untrusted input | review |

## 7. Maintainability

| ID | Requirement | Criterion | Verification |
|---|---|---|---|
| MA-1 Modularity | Argument parsing, execution and process set-up are separate (`args`, `run`, `main`) | — | review |
| MA-2 Testability | Execution takes its streams as parameters | ≥ 90 % line coverage | CI coverage job |
| MA-3 Analysability | `clippy::pedantic` clean, `rustfmt` clean | 0 warnings | CI |
| MA-4 Modifiability | Minimum supported Rust version is tested | `cargo check` on MSRV | CI `msrv` job |

## 8. Flexibility

(Called *portability* in ISO/IEC 25010:2011.)

| ID | Requirement | Criterion | Verification |
|---|---|---|---|
| FL-1 Adaptability | Runs on Linux, macOS and Windows | Tests pass on all three | CI matrix |
| FL-2 Installability | Installs with one command | `cargo install`, `cargo binstall`, release archive, container image | release |
| FL-3 Replaceability | Drop-in in pipelines in place of other Markdown filters | Filter interface as `cmark` | `tests/posix.rs` |
| FL-4 Scalability | Input size limited only by memory | — | PE-3 |

## 9. Safety

| ID | Requirement | Criterion | Verification |
|---|---|---|---|
| SA-1 Operational constraint | Never writes to a file the user did not name with `-o` | — | review |
| SA-2 Fail safe | On an input error, the output file is not created or truncated | — | RE-4 |
| SA-3 Hazard warning | Overwriting with `-o` is documented | Man page OPTIONS | review |
