# Standards documentation

| Standard | Document | What it covers here |
|---|---|---|
| POSIX.1-2024 (IEEE Std 1003.1, ISO/IEC/IEEE 9945) | [conformance/POSIX.md](conformance/POSIX.md) | Command syntax, standard streams, exit status, signals, portability |
| ISO/IEC 25010:2023 | [quality/ISO-IEC-25010.md](quality/ISO-IEC-25010.md) | Product quality requirements and how each is verified |
| ISO 9241 (parts 11, 110, 112, 171) | [quality/ISO-9241.md](quality/ISO-9241.md) | Usability and interaction design of the command line |
| ISO/IEC 25022:2016 | [quality/ISO-IEC-25022.md](quality/ISO-IEC-25022.md) | Plan for measuring effectiveness, efficiency and satisfaction in use |

## What these documents claim

They record design decisions, map each requirement to the behavior that meets
it, and name the test that checks it. They are a self-assessment:

- No certification is claimed. POSIX certification is run by The Open Group
  for whole operating systems, not single utilities. The ISO standards above
  are quality models and guidance, and no certification scheme exists for
  them at all.
- ISO/IEC 25022 measures how *people* use the product. The automated task
  scenarios (`tests/scenarios.rs`) show that every task *can* be completed as
  documented. Real effectiveness, efficiency and satisfaction figures need
  sessions with real users, following the protocol in
  [ISO-IEC-25022.md](quality/ISO-IEC-25022.md). Until those sessions are run,
  the results table there stays empty.
