# Engineering rules for AI coding agents

*Srpski: [AI_ENGINEERING_RULES.sr.md](AI_ENGINEERING_RULES.sr.md)*

Every change to Neo Boing Platinum OS, whether a coding agent or a person wrote it, passes the same checks. Tests, the architecture documents and the owner's decisions decide what is accepted, not how sure the author sounds. These rules add to [CONTRIBUTING.md](CONTRIBUTING.md), *The rules a change must keep*; where the two differ, the stricter rule wins.

*Inspired by:* an engineering note on Rust microkernels prepared for the project (December 2026), the Linux kernel's `submitting-patches` (Linux, 2005) and seL4's proof-first culture (NICTA, 2009). Serbian angle: the old JUS standards habit of "no product without a test report".

## The rules

| # | Rule | How it is checked |
|---|---|---|
| 1 | **CI is green on the final commit** of a pull request before it merges. A green run on an earlier commit does not count. | The `boot` workflow on the PR's head commit |
| 2 | **Never remove, skip or weaken a test to get green.** Fix the code, or change the expected lines in the same commit with the reason in the commit message. | Review of the diff |
| 3 | **Never claim a boot without an observed boot.** "Boots on QEMU" needs the test script's output; "works on the owner's PC" needs the owner's test report (REAL-PC-TEST). ARM stays "untested" until an ARM tester reports. | CI log or the owner's report, linked in the PR |
| 4 | **Never claim a feature is done without evidence:** a test, a CI line, a screenshot or a test list item. Planned work is written as planned. | PR description, `docs/PROGRESS.md` |
| 5 | **Every bug fix comes with a regression test** that fails before the fix and passes after it. Where a test is not possible yet (real hardware only), add an item to the real PC test list instead and say so. | Review of the diff |
| 6 | **No silent changes to the kernel architecture.** A change to Fortress's design, the capability model or the system-call interface needs a written proposal in `docs/decisions/` first and the owner's yes. | `docs/decisions/` |
| 7 | **No new `unsafe` without a `// SAFETY:` comment** that states the invariant it relies on. | Review of the diff |
| 8 | **No change to a system call's meaning without a migration plan.** Add a new call or a version instead of changing an old one silently. | `docs/decisions/`, CONTRIBUTING *Adding a system call* |
| 9 | **Do not replace working code with a guess.** Keep the working path until the new one passes the same tests. | CI |
| 10 | **Docs in English and Serbian together**, in the same pull request; the English has no Serbian left in it, the Serbian is in Latin script. | Both files in the diff |
| 11 | **Write "Win key" / "Win taster"**, never "Neo key", in docs, tests and anything the OS prints (`Win+Tab`, never `Neo+Tab`). | Review of the diff |
| 12 | **No shortcuts on Z or Y.** The two keys swap between the Serbian and English layouts. Check that a key is free in `main` before assigning it. | Review of the diff |
| 13 | **x86_64 first.** The AArch64 build must pass; the AArch64 boot test does not block a merge. New features land on x86_64 with an ARM stub that builds. | The `aarch64` CI job |
| 14 | **Formatting and lints:** `cargo fmt --check` in the root, `user/` and `loader/`; `cargo clippy` on the kernel (both architectures), `user/` and `loader/`. Clippy's deny lints fail the run; fix new warnings in the code you touch. | The `format` and `clippy` CI jobs |
| 15 | **Free step numbers are checked in `main` and in open pull requests** before a new step number is used. | ROADMAP-1.0, open PRs |
| 16 | **Update the docs with the code**: `docs/PROGRESS.md`, the help page of the program and the test list, in the same pull request. | Review of the diff |

## What this file does not do

- It does not change the kernel or its plan. The order of work stays in [docs/ROADMAP-1.0.md](docs/ROADMAP-1.0.md).
- It does not raise the CI bar for old code overnight: clippy warnings in existing code are fixed as that code is touched.
- The release criteria for 1.0 are in [docs/ROADMAP-1.0.md](docs/ROADMAP-1.0.md), *Release criteria for 1.0*.
