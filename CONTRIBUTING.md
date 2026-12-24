# Contributing to rrstdown-cli

Thank you for your interest in contributing. Bug reports, documentation fixes
and code are all welcome.

This repository is the command-line tool. Markdown parsing and HTML rendering
belong to the [rrstdown](https://github.com/umbertocicciaa/rrstdown) library:
if the HTML itself is wrong, please report it there.

## Reporting bugs

Search the
[existing issues](https://github.com/umbertocicciaa/rrstdown-cli/issues) first,
then open a new one with:

- the exact command you ran and, if relevant, a minimal input file;
- what you expected and what happened, including standard error and the exit
  status (`echo $?`);
- the output of `rrstdown --version`, your operating system, and how you
  installed the tool.

### Security issues

Do not report vulnerabilities in public issues. Follow the
[security policy](SECURITY.md) instead.

## Proposing changes

Small fixes can go straight to a pull request. Open an issue first for new
options, changes to existing behavior and new dependencies, so that the design
can be agreed before you spend time on it. The tool is a small POSIX-style
filter, and every option must serve a task documented in
[docs/quality/ISO-IEC-25022.md](docs/quality/ISO-IEC-25022.md).

## Development setup

Install Rust with [rustup](https://rustup.rs/). The toolchain and components are
selected by `rust-toolchain.toml`. Then fork the repository and run:

```sh
git clone https://github.com/<your-username>/rrstdown-cli.git
cd rrstdown-cli
cargo test
echo '# Hello' | cargo run
```

| Path | Contents |
|---|---|
| `src/args.rs` | Argument parsing |
| `src/run.rs` | Reading, converting and writing |
| `src/main.rs` | Process set-up |
| `tests/posix.rs` | Streams, exit status, diagnostics and signals |
| `tests/scenarios.rs` | Documented user tasks, end to end |
| `doc/rrstdown.1` | Manual page |
| `docs/` | [Standards documents](docs/README.md) |

To test against a local checkout of the library in `../rrstdown`:

```sh
cargo test --config 'patch.crates-io.rrstdown.path="../rrstdown"'
```

This can rewrite `Cargo.lock`; do not commit that change.

## Before you open a pull request

Run the same checks as CI:

```sh
cargo fmt --check
cargo clippy --all-targets --locked -- -D warnings
cargo test --locked
mandoc -Tlint -W warning doc/rrstdown.1    # if you changed the manual page
```

CI runs the tests on Linux, macOS and Windows, requires at least 90 % line
coverage (`cargo cov`, which needs `cargo install cargo-llvm-cov`), and checks
the minimum supported Rust version (`rust-version` in `Cargo.toml`).

Please make sure that:

- every bug fix or feature has a test that fails without the change;
- a change in behavior is reflected everywhere it is described: `--help`, the
  manual page, [README.md](README.md) and the documents in `docs/`;
- diagnostics go to standard error as `rrstdown: subject: message`, and the
  exit status stays 0 (success), 1 (file error) or 2 (usage error);
- `unsafe` code is avoided; where it is unavoidable, it has a `SAFETY` comment;
- user-visible changes have an entry under `[Unreleased]` in
  [CHANGELOG.md](CHANGELOG.md), in the
  [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) format.

Do not change the crate version; that is part of [releasing](RELEASING.md).

## Commits and pull requests

1. Create a branch from `main`.
2. Write commit messages as
   [Conventional Commits](https://www.conventionalcommits.org/en/v1.0.0/), for
   example `fix: report unreadable directories`. Common types here are `feat`,
   `fix`, `refactor`, `docs`, `test`, `ci` and `chore`. Mark breaking changes
   with `!`, as in `feat!: ...`.
3. Keep each pull request to one topic, explain what changes and why, and link
   the issue it closes (`Closes #123`).
4. Make sure CI passes, and respond to review comments with further commits.

The project follows [Semantic Versioning](https://semver.org/). Options, output
and exit statuses are the public interface, so point out any change that could
break existing scripts.

## Conduct

This project follows the [Contributor Covenant](CODE_OF_CONDUCT.md). By taking
part, you agree to uphold it.

## License

The project is licensed under the [MIT License](LICENSE). By contributing, you
agree that your contribution is licensed under the same terms.
