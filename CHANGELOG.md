# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.1.0] - 2026-12-23

First release as a separate crate. The command-line tool used to be the
`rrstdown` binary of the `rrstdown` crate (0.1.0), which is now a library only.

### Added

- `rrstdown [-o output] [file...]`: converts CommonMark 0.31.2 to HTML as a
  filter. Files are joined in order; standard input is read when there are no
  files or for `-`.
- `-o output`, `-h`/`--help`, `-V`/`--version`.
- POSIX Utility Syntax Guidelines: grouped options, `--`, `-`, options before
  operands. Exit status 0, 1 (file errors) and 2 (usage errors). Diagnostics
  as `rrstdown: subject: message` on standard error. Default SIGPIPE
  behavior.
- All inputs are read before any output is written; every unreadable input
  is reported and no output is written.
- A UTF-8 byte order mark is ignored; invalid UTF-8 is replaced with U+FFFD
  and a warning is printed.
- A reminder of how to end input when reading from a terminal.
- Manual page `rrstdown(1)`.
- Standards documents for POSIX.1-2024, ISO/IEC 25010:2023, ISO 9241 and
  ISO/IEC 25022:2016.
- Release binaries for Linux (musl), macOS and Windows, a container image
  on ghcr.io and `cargo binstall` support.

### Changed

- Compared with the `rrstdown` 0.1.0 binary, the command line changed from
  `rrstdown input output` to `rrstdown [-o output] [file...]`. Use
  `rrstdown -o output input` for the old behavior.

[Unreleased]: https://github.com/umbertocicciaa/rrstdown-cli/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/umbertocicciaa/rrstdown-cli/releases/tag/v0.1.0
