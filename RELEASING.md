# Releasing

A release is triggered by pushing a `vX.Y.Z` tag. The
[release workflow](.github/workflows/release.yml) then:

1. **Verifies** that the tag matches the `Cargo.toml` version and that
   `CHANGELOG.md` has a section for it, runs formatting, lints, all tests
   (including the POSIX tests and task scenarios), lints the manual page, and
   does a `cargo publish --dry-run`.
2. **Builds** static Linux (musl, x86_64 and aarch64), macOS (x86_64 and
   aarch64) and Windows (x86_64) binaries. Each archive,
   `rrstdown-cli-vX.Y.Z-<target>.tar.gz` (`.zip` on Windows), contains the
   `rrstdown` binary, the manual page, the README, the license and the
   changelog, and gets a SHA-256 checksum and a build-provenance attestation.
3. **Drafts the GitHub Release** with the archives, `SHA256SUMS` and the
   changelog section as notes.
4. **Publishes the crate** `rrstdown-cli` to crates.io (skipped if that
   version is already published).
5. **Publishes the container image** `ghcr.io/umbertocicciaa/rrstdown-cli`
   (linux/amd64 and linux/arm64, tagged `X.Y.Z`, `X.Y` and `latest`).
6. **Publishes the GitHub Release.** Pre-release versions (`X.Y.Z-rc.N`) are
   marked as pre-releases and never as latest.

The whole process is automatic, and every job can be re-run safely if it
fails.

## Cutting a release

```sh
# 1. Bump `version` in Cargo.toml (and refresh Cargo.lock), and the version
#    and date in the .TH line of doc/rrstdown.1
cargo check
# 2. In CHANGELOG.md, move the Unreleased entries into a new
#    "## [X.Y.Z] - YYYY-MM-DD" section and update the links at the bottom.
# 3. Commit, tag and push
git commit -am "release: vX.Y.Z"
git tag -a vX.Y.Z -m "vX.Y.Z"
git push origin main vX.Y.Z
```

## One-time setup

Needed once, before the first tag is pushed.

1. **GitHub repository** `umbertocicciaa/rrstdown-cli`, default branch
   `main`.
2. **First crates.io publish by hand.** Trusted Publishing can only be
   configured for a crate that already exists:
   ```sh
   cargo login            # API token with the publish-new scope
   cargo publish --locked
   ```
   Then push the `v0.1.0` tag; the workflow sees that the version is already
   on crates.io and skips that step.
3. **Trusted Publishing on crates.io.** In the crate's settings, add a
   trusted publisher: repository `umbertocicciaa/rrstdown-cli`, workflow
   `release.yml`, environment `release`. Then revoke the API token.
4. **GitHub environment.** Settings → Environments → New environment
   `release`, no required reviewers, deployment branches and tags limited to
   tags matching `v*`.
5. **Container image visibility.** After the first release, set the
   `rrstdown-cli` package to public under the account's Packages settings,
   and link it to the repository.
