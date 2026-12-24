# Security Policy

## Supported versions

Security fixes are made for the latest release only. Please check that the
problem still exists there before reporting it.

| Version | Supported |
|---|---|
| Latest release | Yes |
| Older releases | No |

## Reporting a vulnerability

**Do not report vulnerabilities in public issues, pull requests or commits.**

Report privately through GitHub:
[open a private vulnerability report](https://github.com/umbertocicciaa/rrstdown-cli/security/advisories/new)
(repository → Security → Report a vulnerability). Only the maintainers can see
it. If that page is not available to you, open an issue that asks for a private
contact and contains no details.

Please include:

- the output of `rrstdown --version`, your operating system, and how you
  installed the tool;
- the exact command and a minimal input that show the problem;
- the impact: what an attacker could achieve;
- a suggested fix, if you have one.

## Scope

These are vulnerabilities:

- a crash, memory error or endless loop on any input or command line;
- reading or writing files other than those named on the command line;
- a problem in the release archives, the container image, their checksums or
  attestations, or the release workflow.

These are not:

- **Raw HTML and URLs such as `javascript:` in the output.** CommonMark requires
  both to pass through. The tool does not sanitize: run the output through an
  HTML sanitizer before showing untrusted content in a browser.
- Overwriting the file named with `-o`, which is documented behavior.

Vulnerabilities in Markdown parsing or HTML rendering belong to the
[rrstdown](https://github.com/umbertocicciaa/rrstdown/security/policy) library.
If you are not sure which one is affected, report it here.

## Verifying downloads

Release archives have SHA-256 checksums and build-provenance attestations. See
[Install](README.md#install) for how to verify them.

## What to expect

These are targets for a volunteer-maintained project, not guarantees:

1. **Within 7 days:** your report is acknowledged.
2. **Within 14 days:** you are told whether it is accepted, with an assessment
   of its severity, or why it is not.
3. **Within 90 days:** a fix is released. You are kept informed of progress, and
   told if more time is needed.

## Disclosure

The project follows coordinated disclosure. Please keep the details private
until a fix is released, or until 90 days after your report if there is no fix
by then, unless we agree on another date.

When the fix is released, a
[GitHub security advisory](https://github.com/umbertocicciaa/rrstdown-cli/security/advisories)
is published, with a CVE identifier where appropriate, and the fix is listed in
[CHANGELOG.md](CHANGELOG.md) under "Security". You are credited in the advisory
unless you prefer not to be.
