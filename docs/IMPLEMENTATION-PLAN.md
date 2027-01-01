<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# beonux-qr - Plan

**The faults of the audit are fixed and tested on this computer, and codes can now have colours, figures and captions that two readers accept; all of it is on `main` and green in CI; what stands between this and 0.0.9 is the owner's signature on the release, and after it a camera.**

This plan audits `beonux/beonux-qr` against `AGENTS.md`, `REPO-STANDARD.md` and the plan template. The audit was made at `8400c4a` (`feat/v0.0.9`) on 2026-12-31; the scores are for the local work built on `night/2026-12-31` (`62c34b2`) the same day, merged with pull request #99. Engineering rises from 6.4 to 8.2 and the Repository Standard from 5.6 to 7.9. No score is above 8 where its gate has not yet run in CI or a person outside must act.

| Field | Value |
| --- | --- |
| Status | Draft |
| As of | 2027-01-01 |
| Baseline | `beonux/beonux-qr` at `8400c4a`, release 0.0.8 |
| Family | beonux-qr alone (the crate and the program are called `qrc`) |
| Owner | Sebastien Rousseau |
| Next review | 2027-01-30 |
| Plan version | 2 (history in section 14) |
| View | <https://claude.ai/artifact/96cLrCeQ4hSgTzEWmTAaLz> |

**Key Figures:**

| Figure | Value | Source |
| --- | --- | --- |
| Engineering average | 8.2 / 10, from 6.4 | section 5, scored 2026-12-31 |
| Codes equal to an outside encoder | 160 of 160 pairs of version and level | `tests/reference.rs`, 2026-12-31 |
| Findings open | 6 of 25: 1 High, 2 Medium, 3 Low | section 6, 2026-12-31 |

**Engineering Scorecard:**

| Category | Score | Gap to 10 |
| --- | --- | --- |
| Architecture and Features | 9 | 1 |
| Performance and Resources | 8 | 2 |
| Security and Supply Chain | 8 | 2 |
| Verification and Reliability | 8 | 2 |
| Product, DX and Observability | 8 | 2 |
| **Average** | **8.2** | |

Scored by Claude on 2026-12-31 from the evidence below; not re-scored by the maintainer.

## 1. Status

### Status on 2027-01-01

Version 0.0.8 is released. `feat/v0.0.9` holds an encoder of its own, the program `qrc`, Lean proofs, packaging, a manual, a release on trial, a lower minimum Rust, the fixes of this plan and the designs. Every commit is signed. Pull request #99 brought it to `main` with 68 checks passed and none failed. Pull request #104 took three updates. The docs of 0.0.9 are live on `docs.qrclib.com`, and crates.io accepts the release workflow of this repository. Next is the release of 0.0.9.

| Measure | Value | How It Was Measured |
| --- | --- | --- |
| Release | 0.0.8, 2026-12-06, signed tag, 21 archives with checksums | `gh release view v0.0.8`, `git tag -v v0.0.8` |
| Default branch CI | every workflow green at `73c968d`, the deploy of the docs included | `gh run list --branch main` |
| Release branch CI | 14 of 14 jobs green at `8400c4a` | run 52796413394 |
| Night branch CI | 14 of 14 jobs green at `62c34b2`; trial release green | runs 52964569204 and 52964569190 |
| Open alerts | 0 Dependabot, 3 code scanning (Scorecard, settings of the owner), 0 secret scanning; 3 code-scanning alerts dismissed, each with a reason (sample passwords) | `gh api .../alerts` |
| Open issues and PRs | 0 and 0 | `gh issue list`, `gh pr list` |
| OpenSSF Scorecard | 7.6 of 10 for `main` | api.securityscorecards.dev, 2026-12-31 |
| Coverage | 100% of lines, functions and regions | CI job `make coverage`, run 52796413394 |
| Tests | 129 pass: 97 tests and 32 examples in the documentation | `make test`, 2026-12-31 |
| Third-party packages | 31 in `Cargo.lock`, 34 in `fuzz/Cargo.lock`; no known advisory | `make dependencies`, `cargo audit` |

| Item | State | Evidence | What Is Left |
| --- | --- | --- | --- |
| P0.1 Let the release pull request merge | Done | the other required checks read again and unchanged, 2026-12-31 | nothing |
| P0.2 Land the night work, signed | Done | 57 signed commits, pull request #99 merged, 2026-12-31 | nothing |
| P0.3 Enforce the EMVCo field lengths | Partial | tests seen failing first; 678,048 fuzz runs; green in CI; advisory saved as a private draft | the owner sets its severity and publishes it with 0.0.9 |
| P0.4 Make the program answer every call | Done | five calls are tests now, green in CI | nothing |
| P0.5 Payloads that follow their formats | Partial | `tests/payloads.rs`, green in CI | an import on two phones |
| P0.6 Prepare 0.0.9 | Partial | the version is 0.0.9 in every file; pull requests #99 and #104 merged; docs live; trusted publisher seen on crates.io, 2026-12-31 | the signed tag |
| P1.1 to P1.9 | Partial | section 7 | CI for all; the upload of the demo, two secrets and one setting for P1.5 and P1.6 |

**Next:** the demo goes to cloudcdn.pro, then the owner signs the tag of 0.0.9.

### Earlier Status

- 2026-12-31, evening: pull requests #99 and #104 merged; the docs address freed from the worker `qrc-docs`.
- 2026-12-31, morning: the audit at `8400c4a` found 25 faults; nothing was fixed yet.
- 2026-12-30: a one-page plan on `night/2026-12-31` listed what was done for 0.0.9; this plan replaces it.

## 2. Decisions

### Open

| ID | Question | Options | Recommendation | Blocks |
| None | | | | |

### Made

| ID | Decision | Date | Effect on the Plan |
| --- | --- | --- | --- |
| D1 | The stale required check `cargo deny` is removed from `main` | 2026-12-31 | P0.1 is done |
| D2 | The night work is replayed onto the local `feat/v0.0.9` with the owner's signature; the night branch stays | 2026-12-31 | P0.2: signed the same day |
| D3 | `to_emvco` returns an error | 2026-12-31 | P0.3 |
| D4 | The browser module stays: `make wasm` builds it in CI, without a `cdylib` in the manifest. Taken by the author within D2; the owner can still drop it | 2026-12-31 | P1.2 |
| D5 | The minimum Rust is 1.85 | 2026-12-31 | P0.2 |
| D11 | Hexadecimal network names are not put in quotes: phones disagree about them, and quotes can break a password of digits | 2026-12-31 | F11 is documented, not changed |
| D9 | CI installs `cargo-semver-checks` 0.52.0 | 2026-12-31 | `make api`, C6 |
| D10 | `ttyd` is installed on the owner's computer, and the demo is recorded from `.github/demo.tape` | 2026-12-31 | P1.5 |
| D14 | The branch is pushed after signing, and the one pull request opened | 2026-12-31 | P0.6 |
| D15 | 0.0.9 is released on 2027-01-01, from `main` only; the night branch has no fix of the payment fields | 2026-12-31 | P0.6 |
| D16 | `contact@beonux.com` is the private address for reports of conduct | 2026-12-31 | `CODE_OF_CONDUCT.md` |
| D13 | The figure of the Beonux b ships, with the note that the mark is for Beonux only | 2026-12-31 | P1.8 |
| D12 | A figure is the code, and nothing lies over it (`docs/adr/0004-designs-around-the-code.md`); the owner chose the figures and the softest lines | 2026-12-31 | P1.8 |
| D6 | beonux-qr has a plan of its own, in the owner's template | 2026-12-31 | This plan; it takes the place of the page on the night branch |
| D7 | The crate encodes codes itself; the `qrcode` crate is gone (`docs/ARCHITECTURE.md`) | 2026-12-28 | P1.1 holds the encoder to an outside reference |
| D8 | The program reads text only from standard input (`docs/ARCHITECTURE.md`) | 2026-12-28 | P0.4 keeps it so |

## 3. Snapshot

**What it does.** `qrc` turns text into a QR code (model 2, versions 1 to 40, four levels) and draws it as PNG, JPEG, GIF, SVG or terminal text, with four module shapes, logos and watermarks. It also writes the texts for contacts, Wi-Fi networks and merchant payments. What sets it apart is that each step of the encoder is its own, tested, fuzzed and in part proved in Lean.

**Stack.** Rust 2021, minimum 1.89.0; one library, one program and `xtask`; 3,588 lines in `src/` with unit tests, 2,447 in tests, examples and the benchmark; two direct dependencies (`image`, `miniz_oxide`) and one optional (`wasm-bindgen`); eight workflows; 13 checks required by the ruleset and 4 by the older branch protection.

**Family.** beonux-qr alone. It belongs to the Beonux organisation, whose `beonux-core` has a plan of its own.

**The plan.** The first in this template. The page on the night branch covers what is done for 0.0.9 and fails `check_plan.py` on its sections, dates and scorecards.

### Drift Between the Plan and the Code

| Plan Says | Code or Repository Says | Action |
| --- | --- | --- |
| Night plan: nothing is left for 0.0.9 but a camera test and features nobody asked for | 25 findings, two of which stop the merge | this plan |
| README, line 345: all targets but `make fuzz` run in CI for every pull request | No pull request exists yet, so the fuzz workflow has never run on this work | P0.6 |
| README, line 91: `wasm` gives bindings for browsers | `wasm-pack build` refuses the crate | P1.2 |

## 4. Commercial Lens

| Pillar | Answer |
| --- | --- |
| What | QR codes that scan, from a small library with few dependencies. The crate stays open; a paid tier has no place in it |
| Why us | An encoder with proofs and full coverage; the payment experience to get EMVCo codes right |
| Why now | Retailers are moving to 2D codes at the till under GS1 Sunrise 2027 (section 13) |
| Why this investment | 0.0.8 on crates.io draws codes without the light border that scanners need; shipping 0.0.9 mends that for its users |
| Expected returns | Trust and adoption, not revenue: 1,062 downloads in 90 days on 2026-12-31. Its use inside Beonux is not yet measured |

**Not in scope commercially:** tracking scans, codes that pass through a server of ours, features behind a licence key.

### The 2027 Horizon

- **2D codes at the till.** GS1 Sunrise 2027 asks retailers to read 2D codes beside barcodes. A GS1 Digital Link is a web address, which `qrc` can already encode; FNC1 is not needed for it (Inferred).

### Competitors

Stars from `gh api` and downloads from crates.io, both on 2026-12-31.

| Tool | Adoption | Best At | Where beonux-qr Stands |
| --- | --- | --- | --- |
| `qrcode` 0.15.0 | 568 stars, 13.8 million downloads in 90 days | The default choice in Rust; Micro QR | Far smaller; adds shapes and payloads |
| `qrcodegen` 1.8.0 | 6,882 stars, 5.9 million downloads in 90 days | A clear reference in six languages | Same codes, checked today; adds drawing |
| `fast_qr` 0.15.0 | 294 stars, 107,647 downloads in 90 days | Shapes; says it is fast | Speed not compared |
| libqrencode | 3,068 stars, last push 2025-10-10 | The `qrencode` program found on most Linux systems | `qrc` is the memory-safe alternative, not yet packaged anywhere |
| `qrc` 0.0.8 | 15 stars, 1,062 downloads in 90 days | Payloads, proofs | this project |

**Table stakes beonux-qr lacks:** input checks in the payload builders; a program in any distribution; a browser package that builds.

**Advantages beonux-qr can own:** payment and contact payloads that cannot come out malformed; an encoder whose correctness is shown rather than claimed.

### Research Baseline

| Work | Idea | Use in beonux-qr | Mark |
| --- | --- | --- | --- |
| ISO/IEC 18004 | The code itself | `src/code/`, with the example of annex I as a test | Kept |
| Project Nayuki, QR Code generator | An independent reference encoder | The recorded reference of P1.1 | Added |
| RFC 2426, vCard 3.0 | A contact must have the property `N`; `URL` is a single address | P0.5 | Added |
| Google Anneal | Proofs about compiled Rust | `src/code/step.rs` | Kept |

## 5. Scored Audit

### Engineering Scorecard

| Category | Score | Primary Bottleneck | Key Unlock to 10 |
| --- | --- | --- | --- |
| Architecture and Features | 9/10 | No phone has imported the contact and the event yet | An import on two phones (P0.5, P1.9) |
| Performance and Resources | 8/10 | The limits have not run on the computers of CI | Ten green runs (P1.4) |
| Security and Supply Chain | 8/10 | No release carries the provenance yet; Scorecard says 7.6 | The release of 0.0.9 (P0.6) |
| Verification and Reliability | 8/10 | No camera, and fuzzing in CI has not run on this work | The pull request and P2.1 |
| Product, DX and Observability | 8/10 | The README does not show the recorded demo yet | The upload to cloudcdn.pro (P1.5) |

#### Architecture and Features: 9 to 10

**Strong.** The encoder is four small modules with one job each (`src/code/`), a plain `Vec` of modules as its data, and no `unsafe`. All 160 pairs of version and level give the same modules as `qrcodegen` when the mask is the same; 28 choose another mask, which the standard allows. Every function in `src/` is within the complexity ceilings.

**Blockers.**

- None in the code: F3, F10, F12, F13, F15 and F16 are fixed locally, F11 is decided (D11).

**Plan blind spots.** The night plan treats the payload builders as finished.

**The 10/10 bar.** 1. No public payload function returns text that its format forbids. 2. Every feature in the README is built in CI the way a user builds it. 3. The same input always gives the same code. **Gate:** `make check`.

#### Performance and Resources: 8 to 10

**Strong.** Nine steps are timed by `make bench` and shown in the README with computer and date; the size of input and picture is limited in the program (`src/main.rs:29`).

**Blockers.**

- F17 is fixed locally; the limits have only met one quiet laptop.

**Plan blind spots.** Designs are not timed yet.

**The 10/10 bar.** 1. Encoding and drawing have a budget that fails the gate. 2. Peak memory for the widest picture is measured. 3. A comparison with the three crates above, or none claimed. **Gate:** `make bench`.

#### Security and Supply Chain: 8 to 10

**Strong.** 31 packages, held by a baseline that only shrinks; every action pinned by commit; read-only workflow rights by default; publishing without a stored token; private vulnerability reports switched on; no known advisory.

**Blockers.**

- F5: whether crates.io trusts the repository under its new address is not confirmed.
- F23: two secrets are not used, and pinned actions are not required.

**Plan blind spots.** The move to the Beonux organisation was not followed through to crates.io in any plan.

**The 10/10 bar.** 1. No builder breaks its own `SECURITY.md`. 2. Every release file has a checksum and provenance. 3. OpenSSF Scorecard at 9 or more. **Gate:** `make check`, `Security audit`, the release workflow.

#### Verification and Reliability: 8 to 10

**Strong.** 100% coverage as a gate, tests on four systems, all 160 pairs read back, Lean proofs whose tables are compared with the code, and one function proved on the compiled code. Apple's Vision reader read all 24 pictures tried, in every shape.

**Blockers.**

- F4: the fuzz workflow has never run on this work.

**Plan blind spots.** The older branch protection still names a check that this branch removed.

**The 10/10 bar.** 1. A reference from outside the repository is compared in the gate. 2. Fuzzing runs on every pull request. 3. A printed code is read by a camera before each release. **Gate:** `make check`, `make coverage`, `make proofs`, `make anneal`, ClusterFuzzLite.

#### Product, DX and Observability: 8 to 10

**Strong.** Old names still work and say the new one; errors are short and name the remedy; the README is tested as code; the program never takes a password from the command line.

**Blockers.**

- F18: the demo is recorded, and waits for its upload to cloudcdn.pro before the README can show it.

**Plan blind spots.** The program had tests for its own cases, not for a stranger's first tries.

**The 10/10 bar.** 1. No input makes the program panic. 2. It never reports success for a code that cannot be scanned. 3. A stranger gets a code within a minute from the README. **Gate:** `make check`.

### Repository Standard

| # | Category | Score | Evidence | Gate That Holds It |
| --- | --- | --- | --- | --- |
| C1 | Identity and README | 8 | Template order, tested examples, dated benchmarks; the demo waits for its upload (F18) | doctests in `make check` |
| C2 | Documentation | 9 | Manual, manual page, four ADRs, documentation of every public name | `make check` |
| C3 | Build and Install UX | 9 | `make install` and removal, manual page, completions for three shells | `make verify-install` |
| C4 | Releases and Pre-built Binaries | 8 | Signed tags, 21 targets, lists of parts and provenance in the trial release; no real release with them yet | `release.yml` on a pull request that changes it |
| C5 | Packaging and Distribution | 5 | Recipes for Arch, Debian and Fedora, built and installed in the trial release; no distribution has the package | the trial release |
| C6 | Quality Gates in CI | 8 | 14 jobs, 100% coverage, minimum Rust; an interface check that has not run in CI yet | the ruleset on `main` |
| C7 | Supply Chain and Security | 8 | Baseline, pins, `cargo deny`, REUSE; Scorecard says 7.6 | `make check`, `make licences`, `Security audit` |
| C8 | Community and Governance | 8 | Every community file, templates and `.compliance.yml`; one maintainer | `make licences` |
| | **Average** | **7.9** | | |

### Score History

| Date | Engineering | Repository | Change and Reason |
| --- | --- | --- | --- |
| 2026-12-31 | 6.4 | 5.6 | first scores, for `feat/v0.0.9` at `8400c4a` |
| 2026-12-31 | 8.2 | 7.9 | the night work and the fixes of P0.3 to P1.9, local and not pushed |

### Ceilings Code Cannot Lift

| Item | Today | Ceiling Now | What Lifts It |
| --- | --- | --- | --- |
| Review by a second person | none required | none with one maintainer | a second maintainer |
| Use in distributions | none | recipes only | a distribution accepts the package |
| Scores of 9 where CI must agree | local runs | 8 | the pull request is green |
| Provenance on a real release | trial release only | 8 | 0.0.9 is released |

## 6. Findings

As found at `8400c4a`. Open are F2, F4, F5, F18 and F23, and F20 for the row in the portfolio's index alone. The others are fixed in the local commits, each with its test, and count as closed once CI has run them.

| ID | Severity | Category | Finding | Evidence | Provenance | Fixed By |
| --- | --- | --- | --- | --- | --- | --- |
| F1 | High | Verification and Reliability | `main` requires a check called `cargo deny`; this branch and the night branch have no such job, so their pull request would wait for ever, for administrators too | branch protection of `main`; job present at `ci.yml:109` on `main`, absent on both branches | Verified | P0.1 |
| F2 | High | Verification and Reliability | None of the 19 commits that `night/2026-12-31` adds is signed, and `main` requires signatures | `git log --format=%G?` shows `N`; GitHub says `unsigned` | Verified | P0.2 |
| F3 | High | Security and Supply Chain | EMVCo fields are documented as ASCII and under 100 characters, but nothing enforces it, so a longer value gives a malformed payment text; `SECURITY.md` counts this kind of fault as a vulnerability | `src/payload/emvco.rs:9` and `:42`; in every release since 0.0.6 | Verified | P0.3 |
| F4 | Medium | Verification and Reliability | The fuzz workflow starts only on pull requests, and none is open, so CI has never fuzzed the new encoder | `.github/workflows/cflite_pr.yml:15` | Verified | P0.6 |
| F5 | Medium | Security and Supply Chain | Publishing relies on crates.io trusting this repository and workflow; the repository has moved since 0.0.8, and nobody has recorded that the setting followed | `release.yml`, comment above "Authenticate with crates.io" | Unverified | P0.6 |
| F6 | Medium | Security and Supply Chain | The release workflow on this branch attaches no checksums, list of parts or provenance, and writes notes outside the standard's form | `.github/workflows/release.yml:188` | Read | P0.2 |
| F7 | Low | Product, DX and Observability | An argument that is not valid UTF-8 makes `qrc` panic | `src/main.rs:171`; exit 101 | Verified | P0.4 |
| F8 | Low | Product, DX and Observability | `-h`, `--size=100` and `--size 100 --help` get misleading errors | "the text comes from standard input", "--size=100 needs a value" | Verified | P0.4 |
| F9 | Medium | Product, DX and Observability | A picture with less than one pixel for each module is written with exit 0 | `qrc --format png --size 10` | Verified | P0.4 |
| F10 | Medium | Architecture and Features | A contact without `name()` has no `N` property, which vCard 3.0 requires, and commas in an address of a website are escaped, which changes the address | `src/payload/vcard.rs:142` and `:157`; RFC 2426, sections 3.1.2 and 3.6.8 | Verified | P0.5 |
| F11 | Low | Architecture and Features | A network name or password that looks like a hexadecimal number is not put in quotes, as the ZXing convention asks | `src/payload/wifi.rs:103` | Read | P0.5 |
| F12 | Medium | Architecture and Features | The browser feature cannot be packaged: `wasm-pack` needs a `cdylib`, and the crate is only a `lib` | `Cargo.toml`, `crate-type`; `wasm-pack build` fails | Verified | P1.2 |
| F13 | Medium | Architecture and Features | In the browser, long text panics, an unknown level becomes M without a word, and a width of 0 gives an empty picture | `src/wasm.rs:31`, `:57` and `:63` | Verified | P1.2 |
| F14 | Medium | Verification and Reliability | The reader used by tests and fuzzing shares the block tables with the encoder, so a wrong entry there could pass every test | `src/code/ecc.rs`, `unprotect` calls `shape` | Read | P1.1 |
| F15 | Low | Product, DX and Observability | Macros fail to compile unless the caller also imports `QRCode` | `qrc::qr_code!` gives E0433 | Verified | P1.3 |
| F16 | Low | Architecture and Features | `from_translations` without the wanted language and without English picks a random one | 50 runs gave 3 different codes; `src/lib.rs:238` | Verified | P1.3 |
| F17 | Medium | Performance and Resources | No benchmark has a limit, so a slowdown cannot fail | `ci.yml`, job `make bench` | Read | P1.4 |
| F18 | Low | Product, DX and Observability | The README has no demo, which the standard asks for on every primary README | `README.md`, also on the night branch | Verified | P1.5 |
| F19 | Low | Security and Supply Chain | Dependabot does not watch `fuzz/` or the fuzzing image, and `miniz_oxide` is held at 0.8.9 to avoid a second copy without a rule that says so, while `main` has 0.9.1 | `.github/dependabot.yml`; `cargo tree -i miniz_oxide` | Verified | P1.6 |
| F20 | Low | Product, DX and Observability | `.compliance.yml` is missing, no gate checks this plan, and the portfolio's index of plans does not list the repository | repository root; `docs/PLANS.md` in `standards` | Verified | P1.5 |
| F21 | Low | Product, DX and Observability | The API says that blended codes are scannable; the README says to test each one. A second reader, `rqrr`, missed one of five blends at the defaults and 6 of 12 diamond pictures; Vision read all it was given | `src/compose.rs:129`, `src/art.rs:13` | Verified | P1.7 |
| F22 | Low | Product, DX and Observability | `cargo xtask ci` claims to be the full CI and runs three of the eight checks | `xtask/src/main.rs:9` | Read | P1.5 |
| F23 | Low | Security and Supply Chain | The secrets `CODECOV_TOKEN` and `SNYK_TOKEN` are used by no workflow, and the setting that requires pinned actions is off | `gh api .../actions/secrets` and `.../actions/permissions` | Verified | P1.6 |
| F24 | Low | Verification and Reliability | Six examples are over the complexity ceilings; the night branch has none left | `complexity-baseline.txt` | Verified | P0.2 |
| F25 | Low | Verification and Reliability | The night branch turns `deny(missing_docs)` into `warn`; clippy still fails on it, a plain build does not | `src/lib.rs` on `62c34b2` | Read | P0.2 |

## 7. The Plan

Every item is marked against plan version 1. Each phase is shippable on its own.

### P0: Critical Fixes and Live Obligations (0.0.9)

| Item | Mark | State | Change | Done When |
| --- | --- | --- | --- | --- |
| P0.1 Let the release pull request merge | Kept | Done | Remove the stale required check from `main` (D1) | the protection of `main` names only checks that CI reports |
| P0.2 Land the night work, signed | Kept | Done | Replay 19 commits onto `feat/v0.0.9` with signatures (D2, D5) | every commit from `main` to `feat/v0.0.9` shows `G`, and CI is green |
| P0.3 Enforce the EMVCo field lengths | Kept | Partial | Refuse a field that its format cannot hold (D3) | no input gives a text that reads back differently |
| P0.4 Make the program answer every call | Kept | Done | Arguments of any form, and a smallest picture | the five calls of F7 to F9 pass as tests |
| P0.5 Payloads that follow their formats | Modified | Partial | `N` always, addresses unescaped (D11 drops the quotes) | the two outputs match their formats in tests |
| P0.6 Prepare 0.0.9 | Kept | Partial | Version, changelog date, one pull request, confirmed publisher | the pull request is green with fuzzing, and the owner has confirmed crates.io |

### P1: Core Architecture and Performance (0.0.9)

| Item | Mark | State | Change | Done When |
| --- | --- | --- | --- | --- |
| P1.1 Hold the encoder to an outside reference | Kept | Partial | Record sums of `qrcodegen` codes and compare them in the tests | a wrong table entry fails `make check` |
| P1.2 Ship or remove the browser package | Kept | Partial | As D4 decides | CI builds the package, or the feature is gone |
| P1.3 Macros and fallbacks without surprises | Kept | Partial | `$crate` paths and a fixed order | both cases of F15 and F16 pass as tests |
| P1.4 A budget for speed | Kept | Partial | Limits for encoding and drawing | a step slowed on purpose fails the gate |
| P1.5 Close the gaps to the standard | Kept | Partial | Demo, `.compliance.yml`, plan check, one gate | the plan check and the demo are part of `make check` |
| P1.6 Watch every source of updates | Kept | Partial | Dependabot for `fuzz/` and the image; a rule for `miniz_oxide`; settings | no update source is unwatched, no secret unused |
| P1.7 Say what scans | Kept | Partial | Correct the claims for art, and test shapes with a second reader | the API and the README say the same |
| P1.8 Designs: colours, figures, captions | Added | Partial | 24 palettes, 5 figures and the b of Beonux, each the code itself in one style, a caption | every figure and palette holds the whole code in a test, and two readers read them |
| P1.9 More kinds of code | Added | Partial | GS1 Digital Link, events, letters, text messages, calls, places | each follows its format in tests, and two phones act on each |

### P2: Differentiators Backed by Research (0.0.10 and later)

| Item | Mark | State | Change | Done When |
| --- | --- | --- | --- | --- |
| P2.1 Codes in front of a camera | Kept | Open | Read printed and shown codes with phones | a dated table of shapes, sizes and phones is in `docs/` |
| P2.2 A first distribution | Kept | Open | Hand one recipe of the night branch to a distribution | one distribution lists `qrc` |

### Item Detail

#### P0.1. Let the release pull request merge

- **For the person:** the owner opens the pull request for 0.0.9, sees it turn green and can merge it.
- **Problem:** F1.
- **Change:** delete `cargo deny` from the required checks of the older branch protection. The ruleset `main` keeps its 13 checks, `make check` among them, which runs `cargo deny`.
- **Files:** none; a setting on GitHub.
- **Interface:** none.

```bash
gh api -X DELETE repos/beonux/beonux-qr/branches/main/protection/required_status_checks/contexts -f 'contexts[]=cargo deny'
```

- **Test first:** compare the required checks with the job names of `ci.yml`; today one is missing.
- **States tested:** again (a second call changes nothing) and refused (without administrator rights); the others do not apply to a setting.
- **Done when:** the comparison finds no missing name.
- **Gate:** the release pull request itself.
- **Breaking:** none.
- **Rollback:** add the name again with `POST` on the same address.
- **Effort:** S · **Depends on:** D1 · **Owner:** Sebastien Rousseau

#### P0.2. Land the night work, signed

- **For the person:** `make install`, a manual page, completions and recipes for Arch, Debian and Fedora arrive with 0.0.9, and each release file can be verified.
- **Problem:** F2, F6, F24, F25.
- **Change:** replay the 19 commits onto `feat/v0.0.9` with the owner's signature, leave `night/2026-12-31` untouched, leave `warn(missing_docs)` as it is, since `make lint` fails on every warning, and keep this plan where the night branch has its own page.
- **Files:** 84 files outside `fuzz/` and `tests/`, with 2,696 lines added; only `docs/IMPLEMENTATION-PLAN.md` meets a change made here.
- **Interface:** minimum Rust 1.85 instead of 1.89.0 (D5); new `make` targets `install`, `uninstall`, `verify-install`, `seeds`.
- **Test first:** `git log --format=%G? main..feat/v0.0.9` must show only `G`.
- **States tested:** fresh, again and removal by `make verify-install`; unattended by the trial release; upgraded and offline are not tested there.
- **Done when:** all signatures are good and CI and the trial release are green on the result.
- **Gate:** `required_signatures` in the ruleset on `main`.
- **Breaking:** none; a lower minimum Rust breaks nobody.
- **Rollback:** reset the unpushed branch to `8400c4a`; after a push, revert.
- **Effort:** M · **Depends on:** D2, D5 · **Owner:** Sebastien Rousseau

#### P0.3. Enforce the EMVCo field lengths

- **For the person:** a merchant's payment code is right, or the program is told which field is too long. A malformed payment text can no longer be printed.
- **Problem:** F3.
- **Change:** check each field against its format before writing it, and return an error that names the field. Handle the report as `SECURITY.md` says, privately, since released versions have the same gap.
- **Files:** `src/payload/emvco.rs`, `tests/payloads.rs`, `fuzz/fuzz_targets/`, `CHANGELOG.md`, `SECURITY.md` if an advisory follows.
- **Interface:** `to_emvco` returns a `Result`; `Display` is removed, since it cannot fail politely.

```rust
pub fn to_emvco(&self) -> Result<String, EmvcoError>;
```

- **Test first:** a field one character over its limit; today it gives a text, then it must give an error. A property test reads every accepted text back into the same fields.
- **States tested:** every field at its limit, one over, empty, and outside ASCII; the states of a program do not apply to a function.
- **Done when:** the read-back test and a new fuzz target find no difference.
- **Gate:** `make check`, ClusterFuzzLite.
- **Breaking:** yes: `to_emvco` returns a `Result`; named in the changelog.
- **Rollback:** revert the commit.
- **Effort:** S · **Depends on:** D3 · **Owner:** Sebastien Rousseau

#### P0.4. Make the program answer every call

- **For the person:** whatever they type, `qrc` does it or says what to type instead, and a picture that it writes can be scanned.
- **Problem:** F7, F8, F9.
- **Change:** read arguments with `args_os`; accept `-h`, `--help` anywhere and `--name=value`; refuse a picture with fewer than two pixels for each module and name the smallest size.
- **Files:** `src/main.rs`, `tests/program.rs`; the manual and completions once P0.2 is in.
- **Interface:** `-h`, `--option=value`; a new error for pictures that are too small.
- **Test first:** the five calls of section 11 as tests in `tests/program.rs`; all fail today.
- **States tested:** fresh, again, unattended (no terminal) and refused (bad input); offline does not apply, the program has no network.
- **Done when:** the tests pass and the fuzz target for arguments finds no panic.
- **Gate:** `make check`.
- **Breaking:** a PNG below the smallest size is now an error.
- **Rollback:** revert the commit.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P0.5. Payloads that follow their formats

- **For the person:** a scanned contact opens with name and website intact, and a network whose name looks like a number joins.
- **Problem:** F10, F11.
- **Change:** always write `N`, from the full name when no parts are given; write `URL` without text escapes and without line breaks. Hexadecimal names stay unquoted (D11).
- **Files:** `src/payload/vcard.rs`, `src/payload/wifi.rs`, `tests/payloads.rs`.
- **Interface:** none; the text written changes.
- **Test first:** a card without `name()` must contain `N:`; an address with a comma must come out unchanged.
- **States tested:** each field empty, plain and with every special character; the states of a program do not apply.
- **Done when:** the tests pass, and an iPhone and an Android phone import the example contact.
- **Gate:** `make check`.
- **Breaking:** no signature changes; the text does, and the changelog says so.
- **Rollback:** revert the commit.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P0.6. Prepare 0.0.9

- **For the person:** `cargo install qrc` gives them the program that the README describes.
- **Problem:** F4, F5.
- **Change:** raise the version in `Cargo.toml`, `Cargo.lock` and `CITATION.cff`; date the changelog; open the one pull request from `feat/v0.0.9` to `main`; let the owner confirm the trusted publisher on crates.io.
- **Files:** `Cargo.toml`, `Cargo.lock`, `CITATION.cff`, `CHANGELOG.md`, `README.md`.
- **Interface:** version 0.0.9.
- **Test first:** `scripts/check_versions.py` of the night branch, which names every file that does not follow.
- **States tested:** fresh (install from the packed crate) and upgraded (a program written for 0.0.8 still builds, with notes); the rest are covered by P0.4.
- **Done when:** the pull request is green with ClusterFuzzLite, `cargo publish --dry-run` passes, and the owner has confirmed the publisher.
- **Gate:** the ruleset on `main`.
- **Breaking:** as the changelog lists.
- **Rollback:** before the tag, close the pull request; a published crate can only be yanked.
- **Effort:** S · **Depends on:** P0.1, P0.2, P0.3, P0.4, P0.5 · **Owner:** Sebastien Rousseau

#### P1.1. Hold the encoder to an outside reference

- **For the person:** nothing changes on the surface; a wrong code cannot be released.
- **Problem:** F14.
- **Change:** record, for each version and level, a sum over the modules that `qrcodegen` makes with the mask that `qrc` chose, and compare it in the tests. The reference is a recorded file, so no dependency is added.
- **Files:** `tests/reference.rs`, `tests/fixtures/reference.txt`, a note on how it was made.
- **Interface:** none.
- **Test first:** change one entry of `BLOCKS` in a way that keeps the totals; today the read-back tests can pass, then the reference fails.
- **States tested:** all 160 pairs; the states of a program do not apply.
- **Done when:** the changed entry fails `make check`.
- **Gate:** `make check`.
- **Breaking:** none.
- **Rollback:** remove the test.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.2. Ship or remove the browser package

- **For the person:** a web developer either installs a package that works or is not promised one.
- **Problem:** F12, F13.
- **Change:** by D4, either remove the feature and `wasm-bindgen`, or add a `cdylib`, return errors instead of panics and build the package in CI.
- **Files:** `src/wasm.rs`, `Cargo.toml`, `README.md`, `ci.yml`.
- **Interface:** the feature `wasm`.
- **Test first:** `wasm-pack build --features wasm`, which fails today.
- **States tested:** long text, unknown level and width 0 if it stays; none if it goes.
- **Done when:** CI builds the package, or `grep -r wasm src Cargo.toml` finds nothing.
- **Gate:** `make check`.
- **Breaking:** yes if removed; named in the changelog.
- **Rollback:** revert the commit.
- **Effort:** S to remove, M to ship · **Depends on:** D4 · **Owner:** Sebastien Rousseau

#### P1.3. Macros and fallbacks without surprises

- **For the person:** `qrc::qr_code!` works by itself, and the same translations always give the same code.
- **Problem:** F15, F16.
- **Change:** write `$crate::QRCode` in every macro; fall back to the first language in alphabetical order.
- **Files:** `src/macros.rs`, `src/lib.rs`, `tests/qr.rs`.
- **Interface:** none.
- **Test first:** a test file that uses each macro without imports, and one that asks 50 times for a missing language.
- **States tested:** again (repeated calls); the others do not apply.
- **Done when:** both tests pass.
- **Gate:** `make check`.
- **Breaking:** none.
- **Rollback:** revert the commit.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.4. A budget for speed

- **For the person:** the program stays as quick as the README says.
- **Problem:** F17.
- **Change:** `make bench` compares encoding and drawing with a limit several times the measured time, wide enough for shared runners, and measures peak memory for the widest picture.
- **Files:** `benches/qrc.rs`, a budget file, `Makefile`.
- **Interface:** none.
- **Test first:** slow one step on purpose; the job must fail.
- **States tested:** a quiet and a busy computer; the others do not apply.
- **Done when:** the slowed step fails and ten runs in a row on CI pass.
- **Gate:** `make bench`.
- **Breaking:** none.
- **Rollback:** raise the limit in a reviewed change.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.5. Close the gaps to the standard

- **For the person:** a visitor sees what `qrc` makes before reading a word.
- **Problem:** F18, F20, F22.
- **Change:** a demo from a committed recipe, served from cloudcdn.pro; `.compliance.yml`; the plan check in `make check`; `cargo xtask ci` calls `make check` or goes. The row in the portfolio's index belongs to the `standards` repository and is handed to its session.
- **Files:** `.github/demo.tape`, `README.md`, `.compliance.yml`, `Makefile`, `xtask/`.
- **Interface:** `make demo`.
- **Test first:** `check_plan.py` as part of `make check`, seen failing on the page of the night branch.
- **States tested:** the demo in light and dark; the others do not apply.
- **Done when:** the README shows the demo and `make check` checks the plan.
- **Gate:** `make check`.
- **Breaking:** `cargo xtask` for contributors, if it goes.
- **Rollback:** revert the commit.
- **Effort:** M · **Depends on:** P0.2 · **Owner:** Sebastien Rousseau

#### P1.6. Watch every source of updates

- **For the person:** fixes in what `qrc` is built on arrive without anybody looking for them.
- **Problem:** F19, F23.
- **Change:** add `fuzz/` and the image of ClusterFuzzLite to Dependabot; add a rule that holds `miniz_oxide` at the version `png` uses, with the reason; the owner deletes the two unused secrets and requires pinned actions.
- **Files:** `.github/dependabot.yml`, `docs/DEPENDENCIES.md`.
- **Interface:** none.
- **Test first:** list the folders with a lock file or an image and compare them with `dependabot.yml`; two are missing today.
- **States tested:** none apply; it is configuration.
- **Done when:** the comparison finds nothing missing and Dependabot's next run is green.
- **Gate:** Dependabot.
- **Breaking:** none.
- **Rollback:** revert the commit; a deleted secret has to be made again.
- **Effort:** S · **Depends on:** P0.2 · **Owner:** Sebastien Rousseau

#### P1.7. Say what scans

- **For the person:** they know before printing which styles are safe and which need a test.
- **Problem:** F21.
- **Change:** the documentation of `blended_with` says what the README says; a table shows what two readers made of each shape and size.
- **Files:** `src/compose.rs`, `src/art.rs`, `README.md`, `examples/art_qr.rs`.
- **Interface:** none.
- **Test first:** a search for "scannable" in the public documentation, each hit with its evidence.
- **States tested:** light, dark and patterned backgrounds; the states of a program do not apply.
- **Done when:** no claim is left without evidence.
- **Gate:** review; no program can judge it.
- **Breaking:** none.
- **Rollback:** revert the commit.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.8. Designs: colours, figures, captions

- **For the person:** their code looks like theirs, a heart for a playlist or the b for Beonux, says what a scan does, and still scans.
- **Problem:** shapes of modules were the only choice; the owner asked for more on 2026-12-31.
- **Change:** `QRCode::designed` with a `Palette`, an `Outline`, `Eyes` and a caption. A figure is solid ink with the code flowing through it as light lines, in proportions of the golden ratio. For the b the bits that a scanner skips are chosen so that its hole is light, with the error correction whole. Colours under 4.5 to 1 are refused.
- **Files:** `src/design/`, `src/main.rs`, `tests/design.rs`, `examples/gallery.rs`, `examples/campaign.rs`, `docs/adr/0004-designs-around-the-code.md`.
- **Interface:** the module `qrc::design`; `--outline`, `--palette`, `--eyes`, `--caption`.
- **Test first:** `every_figure_holds_the_whole_code`; it failed on curves that cut a module, and they were changed. For the b: `the_letter_b_is_a_code_with_an_empty_hole`, `the_picture_of_the_letter_is_its_code`.
- **States tested:** every figure with every shape, each palette, captions at and over the limit, texts too long for the b, and refused colours; paper is not tested. The b holds 18 characters or an address of up to 27, and `rqrr` reads no figure, because their eyes are round. A figure has no light border of four modules.
- **Done when:** the tests pass in CI and a phone reads each figure from paper (P2.1).
- **Gate:** `make check`, `make coverage`.
- **Breaking:** none; it only adds.
- **Rollback:** revert the commit.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.9. More kinds of code

- **For the person:** a label that the till and the shopper both read, an event that lands in the calendar, a message that is already written.
- **Problem:** four kinds of text had a builder; products, events and messages had none.
- **Change:** `ProductLink` (GS1 Digital Link, with its check digit), `Event`, and `message::{email, sms, call, place}`.
- **Files:** `src/payload/link.rs`, `src/payload/event.rs`, `src/payload/message.rs`, `tests/links.rs`, four examples.
- **Interface:** the names above.
- **Test first:** every single mistyped digit of a product number is refused; an address cannot add a field to a letter.
- **States tested:** each field right, empty, too long and outside its characters; no till and no phone has read one.
- **Done when:** the tests pass in CI and two phones act on each kind.
- **Gate:** `make check`.
- **Breaking:** none; it only adds.
- **Rollback:** revert the commit.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P2.1. Codes in front of a camera

- **For the person:** a printed code works on the phone in their hand.
- **Problem:** every test so far reads the picture itself, never paper or a screen.
- **Change:** print and show each shape at three sizes and read them with an iPhone and an Android phone.
- **Files:** `docs/SCANNING.md`.
- **Interface:** none.
- **Test first:** the table with empty cells.
- **States tested:** paper, a light screen and a dark screen.
- **Done when:** every cell has a result, a date and a phone.
- **Gate:** none; it is done by hand before a release that changes drawing.
- **Breaking:** none.
- **Rollback:** not needed.
- **Effort:** M · **Depends on:** P0.6 · **Owner:** Sebastien Rousseau

#### P2.2. A first distribution

- **For the person:** they install `qrc` with the tool that their system already has.
- **Problem:** `qrc` is only on crates.io (C5).
- **Change:** the owner submits one recipe from `pkg/` of the night branch, the Arch one first, since it needs no sponsor.
- **Files:** `pkg/arch/PKGBUILD`.
- **Interface:** the package `beonux-qr`.
- **Test first:** `scripts/try_package.sh` on a clean Arch image, which passes in the trial release.
- **States tested:** fresh, again and removal, by that script.
- **Done when:** the package can be installed from the distribution.
- **Gate:** the job "Package (Arch Linux)" of the night branch.
- **Breaking:** none.
- **Rollback:** ask the distribution to withdraw it.
- **Effort:** S · **Depends on:** P0.6 · **Owner:** Sebastien Rousseau

### Release Map

| Release | Phase | Items | Breaking | Categories Lifted | Target |
| --- | --- | --- | --- | --- | --- |
| 0.0.9 | P0 and P1 | P0.1, P0.2, P0.3, P0.4, P0.5, P0.6, P1.1, P1.2, P1.3, P1.4, P1.5, P1.6, P1.7, P1.8, P1.9 | Yes | all; C1 to C8 | next |
| 0.0.10 | P2 | P2.1, P2.2 | No | Verification, Product; C5 | after 0.0.9 |

**This week:** the release, the advisory, and the upload of the demo.

## 8. Risks and Trade-offs

| Risk or Trade-off | Likelihood | Impact | Mitigation | Trigger to Act |
| --- | --- | --- | --- | --- |
| An encoder of our own hides a fault that a common crate would not have | Low | High | The outside comparison of P1.1, proofs, fuzzing | any difference from the reference |
| A tag publishes a crate, which cannot be taken back | Medium | High | The trial release of the night branch, and P0.6 | the owner asks for the tag |
| Two branches with the same goal drift apart | High | Medium | P0.2 before any other large change | a commit on `feat/v0.0.9` that touches a file of the night branch |
| Anneal is experimental, version 0.2.0-alpha.19 | Medium | Low | It proves one function; the Lean models stand without it | the job `make anneal` breaks on an update |

## 9. Not to Build

- **Cut** Micro QR, rMQR and Kanji mode: nobody has asked, and `qrcode` makes Micro QR codes.
- **Cut** a reader for photographs: other crates do it, and the README sends people there.
- **Cut** dynamic codes through a server: the last one sent people's data to a stranger's address (changelog, 0.0.9).
- **Cut** a speed comparison with other crates until P1.4 can measure it fairly.

**Unchanged and still out of scope:** `no_std`, structured append, text given on the command line.

## 10. Definition of Done

The plan is complete when:

- every Engineering Scorecard category and every Repository Standard category meets its 10/10 bar on the default branch;
- every bar's gate is a required status check;
- the last two releases kept every category (no waivers);
- every claim in the README and docs points to the test or benchmark that proves it;
- the ceilings in section 5 are lifted or still recorded with their reason.

## 11. Method and Evidence

- **Read:** all of `src/`, the workflows, manifests, policies and README at `8400c4a`; the difference to `62c34b2`; the settings of the repository on GitHub, on 2026-12-31.
- **Not done:** the Lean and Anneal proofs were not run on this computer (Lean is not installed), nor were coverage and the benchmarks; all four rest on CI at the same commit. No camera was used. The crates.io setting was not seen. The Lean proofs were not reviewed line by line. The pages of the night branch were read in part.

| Command | Result | Date |
| --- | --- | --- |
| `make fmt lint test doc` | pass, 129 tests | 2026-12-31 |
| `make deny complexity names dependencies`, `reuse lint`, `actionlint` | pass; 6 examples in the baseline | 2026-12-31 |
| `cargo audit`, for both lock files | no advisory | 2026-12-31 |
| comparison with `qrcodegen` 1.8.0, bytes, versions 1 to 40, four levels | 160 of 160 equal with the same mask; 132 choose the same mask; no difference in version, `qrcode` 0.15 included, for 1 to 2,953 bytes | 2026-12-31 |
| pictures read by Apple Vision | 27 of 27: four shapes, three lengths, two sizes, three blends | 2026-12-31 |
| pictures read by `rqrr` 0.10 | all but 6 of the 48 plain pictures, those six all diamonds; 4 of 5 blends at the defaults | 2026-12-31 |
| fuzzing, `encode` and `draw`, a minute each | 60,502 and 6,971 runs, no crash | 2026-12-31 |
| `qrc` with `\xff`, `-h`, `--size=100`, `--size 100 --help`, `--format png --size 10` | exit 101, 1, 1, 1 and 0 | 2026-12-31 |
| `wasm-pack build --features wasm` | fails: the crate type must be `cdylib` | 2026-12-31 |
| `make coverage` on the local work | 100% of lines, functions and regions | 2026-12-31 |
| designs without a figure read by `rqrr` 0.10 | 96 of 96: 4 shapes, 2 kinds of eyes, 3 texts, 4 sizes | 2026-12-31 |
| designs without a figure read by Apple Vision | 40 of 40, all 24 palettes among them | 2026-12-31 |
| the five figures read by Apple Vision and by ZXing (zxing-cpp) | 447 and 442 of 450: 3 patterns, 2 palettes, 3 texts; sharp, small, tilted, blurred, PNG | 2026-12-31 |
| the b read by the same | black 45 and 45 of 45; porcelain 35 and 45 of 45. The owner chose the softest lines knowing this | 2026-12-31 |
| figures read by `rqrr` 0.10 | none: it needs square corners on the eyes | 2026-12-31 |
| a wrong entry in the block table, on purpose | only `tests/reference.rs` fails | 2026-12-31 |
| `make api` against 0.0.8 | one removed feature; passes with its entry in the changelog, fails without. The tool did not see that `to_emvco` returns another type | 2026-12-31 |
| a step slowed on purpose | `make bench` ends with 1 | 2026-12-31 |
| `check_plan.py` on the page of the night branch | fails: sections, dates, scorecards | 2026-12-31 |

## 12. Family Members

| Repository | Role | Latest Release | Plan Coverage |
| --- | --- | --- | --- |
| `beonux/beonux-qr` | lead and only member | 0.0.8 | this plan |

## 13. Sources

Repository facts read on 2026-12-31 at `8400c4a` with git, gh and cargo. Outside sources were checked on the same day.

- Verified: RFC 2426, vCard MIME Directory Profile, <https://www.rfc-editor.org/rfc/rfc2426>
- Verified: ZXing, Barcode Contents, the Wi-Fi convention, <https://github.com/zxing/zxing/wiki/Barcode-Contents>
- Verified: GS1 US, Sunrise 2027, the page exists; its details were not read, <https://www.gs1us.org/industries-and-insights/by-topic/sunrise-2027>
- Verified: Project Nayuki, QR Code generator library, <https://github.com/nayuki/QR-Code-generator>
- Verified: crates.io figures, <https://crates.io/crates/qrc>
- Verified: GS1 Digital Link, the example number and the order of the keys in tests; no GS1 service has checked a link, <https://ref.gs1.org/standards/digital-link/>
- Verified: macOS system colours, read from AppKit on macOS 27.3 in its light appearance
- Verified: the OpenSSF Scorecard result of this repository, 7.6, <https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-qr>
- Verified on 2026-12-31 in the settings of the crate: the trusted publisher of `qrc` on crates.io is `beonux/beonux-qr` with `release.yml`

## 14. Plan History

| Plan Version | Date | Change |
| --- | --- | --- |
| 1 | 2026-12-31 | first plan, from the audit at `8400c4a` |
| 2 | 2026-12-31 | the fixes made locally, decisions D1 to D5 made, designs and more kinds of code added, scores raised |
