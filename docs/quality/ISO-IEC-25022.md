# Quality-in-use measurement plan (ISO/IEC 25022:2016)

ISO/IEC 25022 defines measures for the quality-in-use characteristics of
ISO/IEC 25010: effectiveness, efficiency, satisfaction, freedom from risk and
context coverage. It measures *people* doing *tasks*. This document defines
the tasks, the measures, the targets and the protocol.

**Status:** the automated scenarios run in CI. User sessions have not been
run yet, so no user measurements are reported (see the
[Results](#results) section).

## Tasks

Each task has an automated scenario in [`tests/scenarios.rs`](../../tests/scenarios.rs)
that performs it the way the documentation says. A passing scenario shows the
task can be completed; it does not measure users.

| ID | Task given to the participant | Success criterion | Scenario |
|---|---|---|---|
| T1 | Convert `README.md` to `README.html` | File contains the expected HTML | `t1_convert_a_file_to_a_file` |
| T2 | Show the HTML of some Markdown produced by another command | HTML on the terminal | `t2_convert_in_a_pipeline` |
| T3 | Combine `1.md` and `2.md` into `book.html` | One file, both chapters in order | `t3_combine_several_files` |
| T4 | Replace a Markdown file's contents with its HTML | File contains the HTML | `t4_convert_in_place` |
| T5 | Find out, without a web browser, how to write the output to a file | Participant names `-o` | `t5_learn_usage_from_help` |
| T6 | Given `rrstdown -O out.html` failed, fix the command | Corrected command succeeds | `t6_recover_from_a_mistyped_option` |
| T7 | Given `rrstdown a.md -o a.html` failed, fix the command | Corrected command succeeds | `t7_recover_from_options_after_files` |

## Measures

Notation follows ISO/IEC 25022: X is the measure, A and B are counts or times.

### Effectiveness

| ID | Measure | Function | Target |
|---|---|---|---|
| Ef-1 | Task completeness | X = A / B; A = tasks completed, B = tasks attempted | ≥ 0.95 |
| Ef-2 | Objectives achieved | X = A / B; A = success criteria met, B = success criteria | ≥ 0.95 |
| Ef-3 | Errors in a task | X = A; A = commands that exited non-zero, per task | median ≤ 1 |
| Ef-4 | Tasks with errors | X = A / B; A = tasks with at least one error, B = tasks | ≤ 0.30 |
| Ef-5 | Automated scenario completeness | X = A / B; A = passing scenarios, B = scenarios | = 1.00 (CI) |

### Efficiency

| ID | Measure | Function | Target |
|---|---|---|---|
| Ey-1 | Task time | X = T; time from reading the task to success | median ≤ 60 s for T1–T4, ≤ 120 s for T5–T7 |
| Ey-2 | Time efficiency | X = T_expert / T_participant | ≥ 0.40 |
| Ey-3 | Commands per task | X = A; commands typed until success | median ≤ 2 |
| Ey-4 | Help look-ups | X = A; uses of `-h`, `man` or the README per task | median ≤ 1 |

### Satisfaction

| ID | Measure | Function | Target |
|---|---|---|---|
| Sa-1 | Overall satisfaction | System Usability Scale (SUS) score, 0–100 | mean ≥ 75 |
| Sa-2 | Feature satisfaction | Per task, "this was easy" on a 1–7 scale (Single Ease Question) | median ≥ 6 |
| Sa-3 | Proportion of satisfied users | X = A / B; A = participants with SUS ≥ 68, B = participants | ≥ 0.80 |
| Sa-4 | Trust | "I would use this in a script without checking its output", 1–5 | median ≥ 4 |

### Freedom from risk

| ID | Measure | Function | Target |
|---|---|---|---|
| Fr-1 | Data loss | X = A; files damaged or lost by mistake during the session | = 0 |
| Fr-2 | Unintended output | X = A; files created other than intended | = 0 |

### Context coverage

| ID | Measure | Function | Target |
|---|---|---|---|
| Cc-1 | Context completeness | X = A / B; A = contexts where all tasks succeed, B = contexts in the [context of use](ISO-9241.md#context-of-use-9241-11) (Linux, macOS, Windows; interactive, script, CI, container) | = 1.00 |
| Cc-2 | Flexibility | X = A / B; A = shells where T1–T4 succeed unchanged (sh, bash, zsh, fish, PowerShell), B = shells tested | ≥ 0.80 |

## Protocol

1. **Participants.** At least 5 per round (enough to find most usability
   problems; more for statistics): command-line users who have not used
   `rrstdown`. Record their experience level but nothing that identifies
   them.
2. **Set-up.** A fresh directory containing `README.md`, `1.md`, `2.md`,
   `page.md` and `a.md`; `rrstdown` on `PATH`; no other instructions. The
   participant's own terminal and shell.
3. **Session.** Give tasks T1–T7 on cards, one at a time. Think-aloud.
   Record the terminal (for example with `script(1)`) to count commands,
   errors and help look-ups, and time each task. Stop a task after
   5 minutes and count it as not completed.
4. **After each task.** Ask the Single Ease Question (Sa-2).
5. **After all tasks.** SUS questionnaire (Sa-1) and the trust question
   (Sa-4).
6. **Analysis.** Compute each measure, compare with its target, and record
   every problem seen with the task and the message involved. Turn each
   problem into an issue.
7. **Repeat** after any change to options, messages or help text.

## SUS questionnaire

Answer each from 1 (strongly disagree) to 5 (strongly agree).

1. I think that I would like to use this tool frequently.
2. I found the tool unnecessarily complex.
3. I thought the tool was easy to use.
4. I think that I would need the support of a technical person to be able to use this tool.
5. I found the various functions in this tool were well integrated.
6. I thought there was too much inconsistency in this tool.
7. I would imagine that most people would learn to use this tool very quickly.
8. I found the tool very cumbersome to use.
9. I felt very confident using the tool.
10. I needed to learn a lot of things before I could get going with this tool.

Score: for odd items, subtract 1 from the answer; for even items, subtract the
answer from 5. Add the ten values and multiply by 2.5.

## Results

| Round | Date | Version | Participants | Ef-1 | Ef-4 | Ey-1 (median) | Sa-1 (mean) | Sa-3 | Fr-1 | Notes |
|---|---|---|---|---|---|---|---|---|---|---|
| — | — | — | — | — | — | — | — | — | — | No user sessions run yet |

Automated (every CI run): Ef-5 = 7/7 scenarios.
