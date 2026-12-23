# rrstdown-cli

`rrstdown` is a command-line tool that converts CommonMark (Markdown) to HTML.
It is a POSIX-style filter built on the
[`rrstdown`](https://crates.io/crates/rrstdown) library, which passes all
652 examples of the CommonMark 0.31.2 specification.

```console
$ echo '# Hello, *world*' | rrstdown
<h1>Hello, <em>world</em></h1>
```

## Install

```sh
cargo install rrstdown-cli        # build from source
cargo binstall rrstdown-cli       # download a prebuilt binary
```

Prebuilt archives for Linux (static, x86_64 and aarch64), macOS (x86_64 and
Apple silicon) and Windows (x86_64) are attached to each
[GitHub Release](https://github.com/umbertocicciaa/rrstdown-cli/releases),
with SHA-256 checksums and build-provenance attestations:

```sh
gh attestation verify rrstdown-cli-v0.1.0-x86_64-unknown-linux-musl.tar.gz \
  --repo umbertocicciaa/rrstdown-cli
```

Each archive contains the manual page `rrstdown.1`; copy it to
`/usr/local/share/man/man1/` to use `man rrstdown`.

Container image (linux/amd64, linux/arm64):

```sh
docker run --rm -i ghcr.io/umbertocicciaa/rrstdown-cli < README.md > README.html
```

## Usage

```text
rrstdown [-o output] [file...]
```

The files are read in order and joined into one document, like `cat` does.
With no files, or for a file named `-`, standard input is read. The HTML goes
to standard output, or to `output` with `-o`.

```sh
rrstdown README.md > README.html
rrstdown -o book.html intro.md chapter-1.md chapter-2.md
curl -fsSL https://example.com/notes.md | rrstdown | less
```

| Option | Meaning |
|---|---|
| `-o output` | Write the HTML to `output` (`-` means standard output) |
| `-h`, `--help` | Show help and exit |
| `-V`, `--version` | Show version information and exit |

Options come before the files; `--` ends the options. A file whose name
starts with `-` can be given as `./-name`.

| Exit status | Meaning |
|---|---|
| 0 | Success |
| 1 | A file could not be read or the output could not be written |
| 2 | Invalid command line |

Every input is read before anything is written. If any input cannot be read,
each failure is reported and no output is written, so an existing output
file is left as it was.

The full reference is the manual page, [`doc/rrstdown.1`](doc/rrstdown.1)
(`man ./doc/rrstdown.1`).

Raw HTML in the input is copied to the output, as CommonMark requires.
Sanitize the result before showing untrusted input in a browser.

## Standards

The tool is designed and documented against these standards. The documents
are a self-assessment; no certification is claimed. See
[docs/README.md](docs/README.md).

- **POSIX.1-2024** (IEEE Std 1003.1, ISO/IEC/IEEE 9945): Utility Syntax
  Guidelines, standard streams, exit status, SIGPIPE.
  [Conformance table](docs/conformance/POSIX.md)
- **ISO/IEC 25010:2023**: product quality requirements, each with a
  verification. [Requirements](docs/quality/ISO-IEC-25010.md)
- **ISO 9241-11, -110, -112, -171**: usability, interaction principles,
  information presentation and accessibility.
  [Design mapping](docs/quality/ISO-9241.md)
- **ISO/IEC 25022:2016**: quality-in-use measures, with task scenarios that
  run in CI and a protocol for user sessions.
  [Measurement plan](docs/quality/ISO-IEC-25022.md)

## Development

```sh
cargo test        # unit tests, POSIX tests and task scenarios
cargo cov         # coverage (needs cargo-llvm-cov)
mandoc -Tlint doc/rrstdown.1
```

See [RELEASING.md](RELEASING.md) for releases.

## License

[MIT](LICENSE)
