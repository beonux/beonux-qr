<!-- SPDX-License-Identifier: Apache-2.0 OR MIT -->

# beonux-qr - Plan

**0.0.10 is built on its branch: logos that are counted, print formats, SEPA payments, Micro QR and every option that the Beonux shell needs; the merge, a second phone and the package collections now decide which categories reach 9.**

This plan compares `beonux/beonux-qr` at `4923a15` (0.0.9) with 25 QR libraries in twelve languages and with `REPO-STANDARD.md`, on 2027-01-01. Engineering stands at 8.0 and the Repository Standard at 7.8. Two scores went down, because this comparison is stricter than the last one. The goal of 0.0.10, the version that goes with Beonux 0.0.1, is 9 or more in all thirteen categories. The owner approved it on 2027-01-01, in its largest form. The scores stay as they were until the work is on `main`.

| Field | Value |
| --- | --- |
| Status | Accepted |
| As of | 2027-01-01 |
| Baseline | `beonux/beonux-qr` at `4923a15`, release 0.0.9 |
| Family | beonux-qr alone (the crate and the program are called `qrc`) |
| Owner | Sebastien Rousseau |
| Next review | 2027-01-30 |
| Plan version | 3 (history in section 14) |
| View | <https://claude.ai/artifact/96cLrCeQ4hSgTzEWmTAaLz> |

**Key Figures:**

| Figure | Value | Source |
| --- | --- | --- |
| Engineering average | 8.0 / 10, goal 9 | section 5, scored 2027-01-01 |
| Categories at 9 or more | 1 of 13 | section 5, scored 2027-01-01 |
| Time for a long code | 0.47 times that of `fast_qr`; it was 2.0 times in 0.0.9 | section 11, 1,200 bytes, 2027-01-01 |

**Engineering Scorecard:**

| Category | Score | Gap to 10 |
| --- | --- | --- |
| Architecture and Features | 8 | 2 |
| Performance and Resources | 8 | 2 |
| Security and Supply Chain | 8 | 2 |
| Verification and Reliability | 8 | 2 |
| Product, DX and Observability | 8 | 2 |
| **Average** | **8.0** | |

Scored by Claude on 2027-01-01 from the evidence below (was 9, 8, 8, 8, 8 on 2026-12-31); not re-scored by the maintainer.

## 1. Status

### Status on 2027-01-01

Version 0.0.9 is released, on crates.io and on GitHub, and every workflow on `main` is green. The code of 0.0.10 is in pull request #106. Its first 14 commits are signed, and CI passed on them except for one macOS job that got no computer from GitHub. What came after the trial on paper (examples, benches, three proofs, the check of the pages) waits for a signature, and CI has not seen it. The gates below ran on the owner's Mac on all of it.

| Measure | Value | How It Was Measured |
| --- | --- | --- |
| Release | 0.0.9, 2027-01-01, signed tag, 27 files with checksums and provenance | run 53129295990, `gh release view v0.0.9` |
| Default branch CI | every workflow green at `4923a15` | `gh run list` |
| Open alerts | 0 Dependabot, 0 secret scanning, 3 code scanning (Scorecard, settings and people) | `gh api .../alerts` |
| Open issues and PRs | 0 and 0 | `gh issue list`, `gh pr list` |
| OpenSSF Scorecard | 7.6 of 10, read before the release of 0.0.9 | api.scorecard.dev, 2027-01-01 02:12 UTC |
| Examples and benches | every public function that is not deprecated has an example (85), and all 33 examples run; every one that draws or encodes has a bench (30) | `make examples`, `make bench`, 2027-01-01 |
| Coverage | 100% of lines, functions and regions, on the branch | `make coverage`, 2027-01-01 |
| Other gates on the branch | pass: `make check`, `proofs`, `bench`, `readers`, `wasm`, `licences`, `api`, `verify-install`, `examples`, `markdown`; not run: `anneal`, which needs Linux | 2027-01-01 |
| Third-party packages | 31 in `Cargo.lock`, 34 in `fuzz/Cargo.lock`, 36 in `readers/Cargo.lock` | `dependency-baseline.txt` |

### Work Until Every Category Is at 9

| Work | Item | Done When | State |
| --- | --- | --- | --- |
| 1. The Beonux shell can use `qrc` | P0.7 | every option of `dms qr` that changes a code has its answer in `qrc` | Done |
| 2. A release cannot start from the wrong place | P0.8 | a commit off `main` and an undated changelog are refused (the workflow has not run with it) | Partial |
| 3. Long codes in half the time | P1.10 | at most 1.2 times `fast_qr` on all eight texts (0.40 to 0.48 times) | Done |
| 4. A logo that cannot break the code | P1.11 | a logo that covers too much is refused, by count | Done |
| 5. Print: PDF and EPS | P1.12 | both open in two viewers and read back | Done |
| 6. SEPA payments and one-time passwords | P1.13 | each text follows its format in tests | Done |
| 7. Control over the code | P1.14 | least version, mask and a free higher level can be asked for | Done |
| 8. Codes that a screen reader can name | P1.15 | every SVG has a name and a role | Done |
| 9. An outside reader in the gate | P1.16 | a picture that it cannot read fails CI (seen to fail here, not yet in CI) | Partial |
| 10. The last boxes of the standard | P1.17 | section 5 names the gate for each (needs the trial release) | Partial |
| 11. One phone | P2.1 | a dated table in `docs/` (an iPhone read 26 of 27 from a screen and from paper, all but Micro QR) | Done |
| 12. Places to install from | P2.2 | `qrc` installs from two package collections (the recipes are written, the owner sends them in) | Partial |
| 13. Micro QR, Kanji, split codes | P2.3 | each equals the codes of an outside encoder | Done |

### Earlier Status

- 2027-01-01, afternoon: the plan approved, the largest scope chosen (D18); before that the branch held only this plan.
- 2027-01-01, noon: 0.0.9 released; its advisory GHSA-qqqx-ghqx-v62x is public as Medium (6.5).
- 2026-12-31, evening: pull requests #99 and #104 merged; the docs address freed from the worker `qrc-docs`.
- 2026-12-31, morning: the audit at `8400c4a` found 25 faults; nothing was fixed yet.
- 2026-12-30: a one-page plan on `night/2026-12-31` listed what was done for 0.0.9.

## 2. Decisions

### Open

None.

### Made

| ID | Decision | Date | Effect on the Plan |
| --- | --- | --- | --- |
| D18 | Everything goes into 0.0.10, with Micro QR, Kanji mode and split codes (choice B) | 2027-01-01 | P2.3 moves into 0.0.10 |
| D19 | The reader `rqrr` 0.12 may be used, for tests only | 2027-01-01 | P1.16; a lock file of its own |
| D20 | One phone reads the sheet, not two | 2027-01-01 | P2.1; Verification and Product probably stay at 8 |
| D21 | `qrc` is to be installed on macOS, Arch, Debian, Ubuntu, Fedora and RHEL, and as a Flatpak; the owner sends the files in after the release | 2027-01-01 | P2.2; for the Flatpak see D22 |
| D22 | No Flatpak for now: Flathub does not take programs for the terminal | 2027-01-01 | P2.2 |
| D23 | The Beonux shell draws its codes with `qrc` in Beonux 0.0.1 | 2027-01-01 | the last part of P0.7; Beonux 0.0.1 waits for the release of 0.0.10 |
| D24 | The b has bold strokes, a smaller hole and eyes with outer corners. The owner saw it beside one with the larger hole, which `rqrr` does not read in a shadow | 2027-01-01 | F38 |
| D25 | `markdownlint-cli2` may be used, for the checks only | 2027-01-01 | C8; a lock file of its own |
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
| D17 | The release notes of 0.0.9 use simple words, and the advisory is Medium (6.5) | 2027-01-01 | P0.3, P0.6 |
| D16 | `contact@beonux.com` is the private address for reports of conduct | 2026-12-31 | `CODE_OF_CONDUCT.md` |
| D13 | The figure of the Beonux b ships, with the note that the mark is for Beonux only | 2026-12-31 | P1.8 |
| D12 | A figure is the code, and nothing lies over it (`docs/adr/0004-designs-around-the-code.md`); the owner chose the figures and the softest lines | 2026-12-31 | P1.8 |
| D6 | beonux-qr has a plan of its own, in the owner's template | 2026-12-31 | This plan; it takes the place of the page on the night branch |
| D7 | The crate encodes codes itself; the `qrcode` crate is gone (`docs/ARCHITECTURE.md`) | 2026-12-28 | P1.1 holds the encoder to an outside reference |
| D8 | The program reads text only from standard input (`docs/ARCHITECTURE.md`) | 2026-12-28 | P0.4 keeps it so |

## 3. Snapshot

**What it does.** `qrc` turns text into a QR code (model 2, versions 1 to 40, four levels) and draws it as PNG, JPEG, GIF, SVG or terminal text. It has four module shapes, 24 palettes, five figures and a caption. It writes the texts for contacts, Wi-Fi networks, merchant payments, product links, events and messages. Each step of the encoder is its own, tested, fuzzed and in part proved in Lean.

**Stack.** Rust 2021, minimum 1.85; one library, one program and `xtask`; 6,167 lines in `src/` with unit tests; 136 tests; two direct dependencies (`image`, `miniz_oxide`) and one optional (`wasm-bindgen`); nine workflows.

**Family.** beonux-qr alone. Beonux 0.0.1 is its first user: the shell draws codes for Wi-Fi networks and for any text with `dms qr`. Today it does that with two Go modules, `yeqown/go-qrcode/v2` and its writer.

**The plan.** Version 2 followed 0.0.9 to its release. This version looks outward: what others do better, and what a 9 needs.

### Drift Between the Plan and the Code

| Plan Says | Code or Repository Says | Action |
| --- | --- | --- |
| Version 2: Architecture and Features is at 9, and only phones are missing | 11 of 25 READMEs offer a logo, 6 offer PDF and 8 EPS; here a logo is an overlay that nothing checks | score 8, P1.11 and P1.12 |
| Version 2: `qrc` is ready for the shell of Beonux | the shell offers free colours, a transparent ground, a logo and a smallest version; the program has none of them | P0.7 |
| Version 2: Build and Install UX is at 9 | no completion for PowerShell; the three others are written by hand and compared | score 8, P1.17 |
| README: "No speed is compared here, because we have not measured the others" | measured on 2027-01-01 | P1.10 puts the table in the README |

## 4. Commercial Lens

| Pillar | Answer |
| --- | --- |
| What | QR codes that scan, from a small library with few dependencies. The crate stays open; a paid tier has no place in it |
| Why us | An encoder with proofs, full coverage and an outside reference; experience with payment codes |
| Why now | Beonux 0.0.1 needs it, and GS1 wants tills to read 2D codes by the end of 2027 |
| Why this investment | Logos, print and payments are what people leave for today. Micro QR and Kanji are not (D18) |
| Expected returns | Trust and adoption, not revenue: 1,078 downloads in 90 days on 2027-01-01. In Beonux it replaces two Go modules |

**Not in scope commercially:** tracking scans, codes that pass through a server of ours, features behind a licence key.

### The 2027 Horizon

- **2D codes at the till.** GS1 Sunrise 2027 is a goal of the industry, not a law (Claimed, trade pages; GS1's own text was not read). `ProductLink` already writes the web address for it.
- **ISO/IEC 18004:2024.** The fourth edition changes how print quality is graded and clarifies the reference reader. Its foreword names no change to the encoder (Read, preview pages only).
- **SEPA.** The guideline EPC069-12 describes the payment code that European banking apps read. From 2026-11-22 addresses without structure are no longer allowed in SEPA payments (Claimed, EPC153-22); P1.13 writes no address.
- **Codes with a style.** Simulated tests by one vendor say that a logo costs 12 to 18% of the reading distance (Claimed). We found no independent study with phones, so P2.1 is our own evidence.

### Competitors

Stars from the GitHub API and downloads from crates.io, npm and PyPI, all read on 2027-01-01. "Downloads" are 90 days for crates.io and a month for the others.

| Tool | Adoption | Best At | Where beonux-qr Stands |
| --- | --- | --- | --- |
| `qrcode` 0.15 (Rust) | 568 stars, 13.9 million downloads | The default in Rust; Micro QR, EPS | 7 to 10 times faster; no Micro QR |
| `fast_qr` 0.15 (Rust) | 294 stars, 107,798 downloads | Speed | As fast on short texts, half as fast on long ones; smaller codes for mixed text |
| `qrcodegen` 1.8 (six languages) | 6,884 stars, 6.0 million downloads | A clear reference; control over version, mask and level | Same codes, 1.5 to 2.5 times faster; less control |
| segno (Python) | 835 stars, 19.2 million downloads | PDF, EPS, Micro QR, split codes, SEPA; no dependency | Behind on print and SEPA |
| python-qrcode | 4,977 stars, 40.8 million downloads | Habit; styles and logos | Behind on logos |
| node-qrcode (`qrcode`) | 8,200 stars, 193 million downloads | Everywhere in JavaScript | Not the same field |
| `qr` by paulmillr (JavaScript) | 396 stars, 3.8 million downloads | No dependency, writes and reads, 6 KB | Does not read photographs |
| qr-code-styling (JavaScript) | 3,010 stars, 5.2 million downloads | Logos, gradients, shapes | Figures and a contrast check; no logo in a design |
| QRCoder (C#) | 5,185 stars | The widest set of payloads: SEPA, Swiss bills, one-time passwords | Behind on payments |
| php-qrcode and endroid (PHP) | 2,397 and 4,829 stars | PDF, EPS, logos; the first also reads | Behind on print |
| QRCode by dagronf, EFQRCode (Swift) | 724 and 4,760 stars | Styles, PDF, animation | Behind on PDF |
| libqrencode, Zint (C) | 3,068 and 841 stars | In every Linux distribution; Micro QR, rMQR | In none yet |
| zxing-cpp (C++) | 2,175 stars | Reading | Used here as an outside reader |

### What 25 READMEs Offer

A search for words in the README of each project on 2027-01-01. A README that is silent does not prove that a feature is missing.

| Feature | Projects of 25 | In 0.0.9 | In 0.0.10 |
| --- | --- | --- | --- |
| Logo | 11 | an overlay without a check | P1.11, done |
| EPS | 8 | No | P1.12, done |
| Kanji mode | 8 | No | P2.3, done |
| Micro QR | 7 | No | P2.3, done |
| PDF | 6 | No | P1.12, done |
| rMQR | 3 | No | No |
| SEPA payment | 2 | No | P1.13, done |
| One-time passwords | 2 | No | P1.13, done |
| Codes split over several pictures | 2 | No | P2.3, done |
| Fuzzing | 0 | Yes, on every pull request | kept |

**Table stakes beonux-qr lacks:** a logo inside the error correction, PDF and EPS, free colours in the program, a package that installs with one command.

**Advantages beonux-qr can own:** a logo that is counted against the error correction before it is drawn; codes that are proved, fuzzed and read by an outside reader on each change; the smallest code for mixed text by default.

### Research Baseline

| Work | Idea | Use in beonux-qr | Mark |
| --- | --- | --- | --- |
| ISO/IEC 18004 | The code itself | `src/code/`, with the example of annex I as a test | Kept |
| Project Nayuki, QR Code generator | An independent reference encoder | The recorded reference of `tests/reference.rs`; the controls of P1.14 | Kept |
| EPC069-12, version 3 | The text of a SEPA payment code | P1.13 | Added |
| The key address format of authenticator apps | `otpauth://` addresses | P1.13 | Added |
| Counting 64 modules with one instruction | Runs, squares and finders found by shifts of whole rows | P1.10 | Added |
| RFC 2426, vCard 3.0 | A contact must have the property `N` | done in 0.0.9 | Kept |
| Google Anneal | Proofs about compiled Rust | `src/code/step.rs` | Kept |

## 5. Scored Audit

### Engineering Scorecard

| Category | Score | Primary Bottleneck | Key Unlock to 10 |
| --- | --- | --- | --- |
| Architecture and Features | 8/10 | No safe logo, no print format, no control over the code | P0.7, P1.11 to P1.14 |
| Performance and Resources | 8/10 | Scoring the masks takes nine tenths of the time | P1.10 |
| Security and Supply Chain | 8/10 | A release can start from a commit that is not on `main` | P0.8, P1.17 |
| Verification and Reliability | 8/10 | No outside reader in the gate, and no phone | P1.16, P2.1 |
| Product, DX and Observability | 8/10 | Beonux cannot use it yet; nobody outside has tried it | P0.7, P2.1 |

#### Architecture and Features: 8 to 10

**Strong.** Small modules with one job each, no `unsafe`, every function within the complexity ceilings. All 160 pairs of version and level equal an outside encoder. Mixed text is split in the best way: a Czech payment text of 88 bytes fits version 5 here and needs version 6 in `fast_qr`.

**Blockers.**

- F26: the program cannot do what the Beonux shell offers.
- F28: a logo is laid over the code without counting what it hides.
- F29: no format for print.
- F30: no SEPA payment, no one-time password.
- F31: version, mask and a free higher level cannot be chosen.

**Plan blind spots.** Version 2 compared three Rust crates only.

**The 10/10 bar.** 1. Every feature that a third of the 25 projects offer is here, or section 9 says why not. 2. No public function returns a code that it knows cannot be read. 3. The same input always gives the same code. **Gate:** `make check`.

#### Performance and Resources: 8 to 10

**Strong.** Faster than `qrcodegen` and `qrcode` on all eight texts, and level with `fast_qr` on short ones. Every step has a limit that fails CI, and the peak memory is checked.

**Blockers.**

- F27: with 1,200 bytes a code takes 1.42 ms, `fast_qr` 0.70 ms. A profile puts about 90% of the time in `src/code/mask.rs`.

**Plan blind spots.** The limits are ten times the measured time: a step that gets three times slower passes.

**The 10/10 bar.** 1. At most 1.2 times the fastest Rust crate on each of eight texts. 2. The comparison can be run again with one command. 3. Limits at four times the measured time. **Gate:** `make bench`.

#### Security and Supply Chain: 8 to 10

**Strong.** 31 packages behind a baseline, every action pinned by commit, publishing without a stored token, provenance for the source of 0.0.9, private reports.

**Blockers.**

- F32: `release.yml` does not check that the tagged commit is on `main`, nor that the changelog has its day.
- F23: two secrets are used by no workflow, and GitHub does not demand pinned actions.

**Plan blind spots.** The Scorecard cannot reach 9 with one maintainer: see the ceilings below.

**The 10/10 bar.** 1. A release from any other commit than one of `main` is refused. 2. Every file of a release has provenance. 3. OpenSSF Scorecard at 9 or more. **Gate:** `make check`, `Security audit`, `release.yml`.

#### Verification and Reliability: 8 to 10

**Strong.** 100% coverage as a gate, four systems, an outside reference for the modules, Lean proofs, fuzzing on every pull request.

**Blockers.**

- F33: pictures are read by our own reader in CI; outside readers were used by hand only.
- F34: `rqrr` reads no diamonds under noise. It reads the figures since they are drawn anew.
- F38: an iPhone did not read the b. It reads the new one, from a screen and from paper.
- A camera has read printed codes of every kind but Micro QR, with one phone and one printer.

**Plan blind spots.** A picture was only tested clean. Blur, turning, noise and shadow are new in this plan.

**The 10/10 bar.** 1. An outside reader reads every shape, sharp and harmed, in CI. 2. A phone reads each design from paper and from a screen. 3. Each fault leaves a test. **Gate:** `make check`, `make coverage`, `make proofs`, `make readers`.

#### Product, DX and Observability: 8 to 10

**Strong.** Old names still work and say the new one, errors name the remedy, the README is tested as code, a password never stands on the command line.

**Blockers.**

- F26: the first real user, Beonux, cannot switch yet.
- F35: an SVG has no name for a screen reader.
- Nobody has used 0.0.9 as a stranger, from the README, on a fresh computer.

**Plan blind spots.** Accessibility was in no plan.

**The 10/10 bar.** 1. A stranger gets a code within a minute, from a package. 2. Every picture on a page can be named. 3. Beonux ships it. **Gate:** `make check`, `make verify-install`.

### Repository Standard

| # | Category | Score | Evidence | Gate That Holds It |
| --- | --- | --- | --- | --- |
| C1 | Identity and README | 8 | Template order, tested examples, demo; the comparison covers three crates and has no speeds | doctests in `make check` |
| C2 | Documentation | 9 | Manual, manual page, four ADRs, guides from other tools, links checked | `make check` |
| C3 | Build and Install UX | 8 | `make install` and removal, manual page; completions are written by hand, none for PowerShell | `make verify-install` |
| C4 | Releases and Pre-built Binaries | 8 | First real release with checksums, lists of parts and provenance; the archives hold no manual page or completions (F36) | `release.yml` |
| C5 | Packaging and Distribution | 5 | Recipes for Arch, Debian and Fedora, tried in each release; no collection has the package | the trial release |
| C6 | Quality Gates in CI | 8 | 100% coverage, four systems, oldest Rust, nightly, interface check; no beta, no spelling or Markdown check | the ruleset on `main` |
| C7 | Supply Chain and Security | 8 | Baseline, pins, `cargo deny`, REUSE, signed tag; Scorecard 7.6 | `make check`, `Security audit` |
| C8 | Community and Governance | 8 | Every community file and template; one maintainer, and the OpenSSF badge is unfinished | `make licences` |
| | **Average** | **7.8** | | |

### Mandatory Acceptance Floor for 0.0.10

A 9 is given only when its evidence exists and has been seen. Work that is merely built does not count.

| Category | Today | Minimum | Evidence Needed Before Assigning Nine | Who |
| --- | --- | --- | --- | --- |
| Architecture and Features | 8 | 9 | P0.7 and P1.11 to P1.14 merged; the table of 25 projects has no row without an answer | agent |
| Performance and Resources | 8 | 9 | At most 1.2 times `fast_qr` on eight texts, and the tighter limits green in CI | agent |
| Security and Supply Chain | 8 | 9 | P0.8 seen refusing a wrong release; provenance for every file; the two secrets gone | agent, owner |
| Verification and Reliability | 8 | 9 | The outside reader in CI, and the table of two phones; with one phone (D20) it stays at 8 | agent, owner |
| Product, DX and Observability | 8 | 9 | Beonux draws its codes with `qrc`, in 0.0.1 (D23), and a person tries it on a fresh computer | agent, beonux-shell, owner |
| C1 | 8 | 9 | The measured comparison in the README | agent |
| C2 | 9 | 9 | The manual and the guides name each new option | agent |
| C3 | 8 | 9 | Completions for four shells written by the program's own list of options | agent |
| C4 | 8 | 9 | The archives of 0.0.10 hold the manual page and the completions, with provenance | agent, owner (the tag) |
| C5 | 5 | 9 | `qrc` installs from two collections | owner (D21) |
| C6 | 8 | 9 | Beta, spelling and Markdown in CI, required by the ruleset | agent, owner (the ruleset) |
| C7 | 8 | 9 | Scorecard read again after the release, each point below 10 explained; pinned actions demanded | agent, owner |
| C8 | 8 | 9 | The OpenSSF Best Practices form finished with "passing" | owner, with prepared answers |

### Score History

| Date | Engineering | Repository | Change and Reason |
| --- | --- | --- | --- |
| 2026-12-31 | 6.4 | 5.6 | first scores, for `feat/v0.0.9` at `8400c4a` |
| 2026-12-31 | 8.2 | 7.9 | the night work and the fixes of P0.3 to P1.9 |
| 2027-01-01 | 8.0 | 7.8 | Architecture from 9 to 8 and C3 from 9 to 8 against a wider comparison; the release itself is as good as scored |

### Ceilings Code Cannot Lift

| Item | Today | Ceiling Now | What Lifts It |
| --- | --- | --- | --- |
| OpenSSF Scorecard | 7.6 | about 8.4 (Inferred, from its weights) | a second person who reviews each change: Code-Review is 0 and Branch-Protection 3 of 10 |
| Review by a second person | none required | none with one maintainer | a second maintainer |
| Reading by a camera | none | 8 in Verification and Product | a second phone; the owner has one (D20) |
| Use in collections of packages | none | 5 in C5 | the owner sends the recipes in after the release (D21) |

## 6. Findings

F1 to F25 were found at `8400c4a` and F26 to F37 at `4923a15`, and F38 on the branch. Of the first 25, F23 is open, and F20 for the row in the portfolio's index alone. The fixes of the others are in 0.0.9. All of F26 to F38 are open until the branch is on `main`.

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
| F26 | High | Architecture and Features | The program cannot replace the code generator of the Beonux shell: free colours, a transparent ground, a logo and a smallest version are missing | `core/cmd/dms/commands_qr.go` of beonux-shell beside `src/main.rs:18` | Read | P0.7 |
| F27 | Medium | Performance and Resources | Long codes take twice the time of the fastest Rust crate; about 90% goes into scoring the masks, module by module | section 11; `src/code/mask.rs:62` | Verified | P1.10 |
| F28 | Medium | Architecture and Features | A logo is laid over the code and nothing counts what it hides, so the result may not scan; the documentation asks the caller to be careful | `src/compose.rs:47` | Read | P1.11 |
| F29 | Medium | Architecture and Features | No PDF and no EPS, which printers ask for | `src/main.rs:23` | Read | P1.12 |
| F30 | Low | Architecture and Features | No SEPA payment and no one-time password among the payloads | `src/payload/` | Read | P1.13 |
| F31 | Low | Architecture and Features | The caller cannot ask for a version, a mask, or a higher level where it costs nothing | `src/code/mod.rs:92` | Read | P1.14 |
| F32 | Medium | Security and Supply Chain | A signed tag on a commit outside `main` would be published, and a changelog without a day too | `.github/workflows/release.yml`, `scripts/release_notes.py` | Read | P0.8 |
| F33 | Medium | Verification and Reliability | CI reads pictures only with the reader of this repository; a fault that drawing and reading share would pass | `src/code/read.rs`, `tests/scannable.rs` | Read | P1.16 |
| F34 | Low | Verification and Reliability | `rqrr` reads none of the five figures, and no diamonds under strong noise; two other readers read the figures | section 11, 2027-01-01 | Verified | P1.16, P2.1 |
| F35 | Medium | Product, DX and Observability | An SVG has no `title` and no role, so a screen reader cannot say what it is | `src/svg.rs`, `src/design/paint.rs:227` | Verified | P1.15 |
| F36 | Low | Security and Supply Chain | The archives hold the program, the README and the licences, but no manual page and no completions | `docs/PACKAGING.md`, table of files | Read | P1.17 |
| F37 | Low | Verification and Reliability | CI has no beta toolchain and no spelling check. The Markdown check that this finding also missed was there: `scripts/check_form.py` | `.github/workflows/ci.yml` | Verified | P1.17 |
| F38 | Medium | Verification and Reliability | The camera of an iPhone does not read the b of Beonux. Earlier tests used larger and cleaner pictures | `docs/CAMERAS.md` | Verified | P2.1 |

## 7. The Plan

Every item is marked against plan version 2. The items of 0.0.9 that are done keep their row; their details are in this file at the tag `v0.0.9`.

### P0: Critical Fixes and Live Obligations

| Item | Mark | State | Change | Done When |
| --- | --- | --- | --- | --- |
| P0.1 Let the release pull request merge | Kept | Done | Remove the stale required check from `main` | 2026-12-31 |
| P0.2 Land the night work, signed | Kept | Done | Pull request #99 | 2026-12-31 |
| P0.3 Enforce the EMVCo field lengths | Kept | Done | Refuse a field that its format cannot hold | released in 0.0.9, advisory public |
| P0.4 Make the program answer every call | Kept | Done | Arguments of any form, a smallest picture | released in 0.0.9 |
| P0.5 Payloads that follow their formats | Kept | Done | Released in 0.0.9; an iPhone acts on each (P2.1) | P2.1 imports a contact on the phone |
| P0.6 Release 0.0.9 | Kept | Done | Tag, registry, notes, advisory | 2027-01-01 |
| P0.7 The program that Beonux needs | Added | Done | Free colours, a transparent ground, a logo, a smallest version | every option of `dms qr` has its answer in `docs/COMPARISON.md`, 2027-01-01 |
| P0.8 A release that refuses a wrong start | Added | Partial | Two checks before anything is built | both wrong starts are seen refused; the script is, the workflow has not run |

### P1: Core Architecture and Performance (0.0.10)

| Item | Mark | State | Change | Done When |
| --- | --- | --- | --- | --- |
| P1.1 Hold the encoder to an outside reference | Kept | Done | `tests/reference.rs` | green on `main`, 2027-01-01 |
| P1.2 Ship or remove the browser package | Kept | Done | `make wasm` | green on `main`, 2027-01-01 |
| P1.3 Macros and fallbacks without surprises | Kept | Done | `$crate` paths and a fixed order | green on `main`, 2027-01-01 |
| P1.4 A budget for speed | Kept | Done | Limits in `make bench`; P1.10 tightens them | green on `main`, 2027-01-01 |
| P1.5 Close the gaps to the standard | Modified | Partial | One row in the portfolio's index is left | `docs/PLANS.md` in `standards` names this plan |
| P1.6 Watch every source of updates | Modified | Partial | Two secrets and one setting are left, for the owner | no secret is unused, and GitHub demands pinned actions |
| P1.7 Say what scans | Kept | Done | The API and the README say the same | released in 0.0.9 |
| P1.8 Designs: colours, figures, captions | Kept | Done | In 0.0.9; an iPhone read all but the b, and reads each of the new figures (F38) | P2.1 |
| P1.9 More kinds of code | Kept | Done | In 0.0.9; an iPhone acts on each (P2.1) | P2.1 |
| P1.10 Long codes in half the time | Added | Done | Score masks 64 modules at a time | at most 0.48 times `fast_qr` on eight texts, 2027-01-01 |
| P1.11 A logo that cannot break the code | Added | Done | Count what a logo hides, block by block | a logo that hides too much is refused; the count is tested for all 160 pairs |
| P1.12 Print: PDF and EPS | Added | Done | Two writers of our own, in millimetres | macOS and Ghostscript open both, and ZXing reads them back |
| P1.13 SEPA payments and one-time passwords | Added | Done | Two payloads that check their fields | the example of the guideline comes out byte for byte |
| P1.14 Control over the code | Added | Done | Least version, mask, a free higher level | the codes equal those of an outside encoder |
| P1.15 Codes that a screen reader can name | Added | Done | A name and a role in each SVG | the tests find both, and no secret in the name |
| P1.16 An outside reader in the gate | Added | Partial | `make readers` with `rqrr`, sharp and harmed pictures | an unreadable picture fails CI; here it was seen to fail |
| P1.17 The last boxes of the standard | Added | Partial | Completions, archives, beta, spelling, Markdown, provenance for every file | C3, C4, C6 and C7 have their evidence |

### P2: Differentiators Backed by Research

| Item | Mark | State | Change | Done When |
| --- | --- | --- | --- | --- |
| P2.1 Codes in front of a camera | Kept | Done | One printed sheet and one page, read with one phone | a dated table is in `docs/CAMERAS.md` |
| P2.2 Two places to install from | Modified | Partial | Recipes for Arch, Debian, Ubuntu, Fedora, RHEL and Homebrew | `qrc` installs from two collections |
| P2.3 Micro QR, Kanji mode, split codes | Added | Done | The owner chose B of D18 | 416 codes equal libqrencode or segno |

### Order of Work

1. P0.8 and P0.7, because the release and Beonux wait for them.

2. P1.10, alone: it changes the encoder and must change no code.

3. P1.14, P1.11, P1.12, P1.13 and P1.15, in this order; the logo needs the free higher level.

4. P1.16 and P1.17, then the sheet for P2.1 and the recipes for P2.2.

5. One pull request, the scores set again from evidence, and the owner's tag.

### Item Detail

#### P0.5. Payloads that follow their formats

- **For the person:** a scanned card opens as a contact with its name in the right place.
- **Problem:** F10. The code is released, and an iPhone offers to save the card.
- **Change:** none; the sheet of P2.1 holds a contact.
- **Files:** none.
- **Interface:** none.
- **Test first:** the row for the contact in the table of P2.1 is empty.
- **States tested:** done in `tests/payloads.rs`, and with an iPhone.
- **Done when:** the phone shows the right name, number and address.
- **Gate:** by hand, with P2.1.
- **Breaking:** none.
- **Rollback:** not needed.
- **Effort:** S · **Depends on:** D20 · **Owner:** Sebastien Rousseau

#### P0.7. The program that Beonux needs

- **For the person:** a person in Beonux shares a Wi-Fi network or a link and sees a code in the colours of their desktop; nothing about it changes except that it is ours.
- **Problem:** F26.
- **Change:** add `--ink` and `--paper` with a colour such as `#1d1d1f`, `--paper none` for a transparent ground, `--logo FILE` (P1.11) and `--least-version N` (P1.14). Colours pass the contrast check that designs have; with a transparent ground the check cannot know what lies behind, and the help says so. A table in `docs/COMPARISON.md` puts each option of `dms qr` beside ours. Two are left out on purpose: a border under four squares, and the inversion. Copying to the clipboard stays with the shell. The change in beonux-shell belongs to its own session, which gets the table.
- **Files:** `src/main.rs`, split into the program and its options; `src/design/palette.rs`; `tests/program.rs`; `docs/COMPARISON.md`; the manual page and completions.
- **Interface:** four new options; a public way to make a `Palette` from two colours, if `Palette::of` is not enough.
- **Test first:** one test for each setting of `dms qr` that changes a code. Colours, transparent ground, logo and version fail today.
- **States tested:** wrong colours, too little contrast, a logo that is missing, too large or no picture, closed output.
- **Done when:** the tests pass, and the table answers every option of `dms qr`. The shell changes over in Beonux 0.0.1 (D23).
- **Gate:** `make check`.
- **Breaking:** none; it only adds.
- **Rollback:** revert the commit.
- **Effort:** M · **Depends on:** D18, P1.11, P1.14 · **Owner:** Sebastien Rousseau

#### P0.8. A release that refuses a wrong start

- **For the person:** the owner cannot publish by mistake what was not reviewed.
- **Problem:** F32.
- **Change:** the first job of `release.yml` asks GitHub whether the tagged commit is on `main` and stops if not. The notes script refuses a version whose heading in the changelog has no day, except in a trial.
- **Files:** `.github/workflows/release.yml`, `scripts/release_notes.py`, `tests/test_release_notes.py`.
- **Interface:** none.
- **Test first:** the script with a heading without a day passes today; the comparison with a commit of a night branch says `ahead` or `diverged`.
- **States tested:** right commit, wrong commit, no answer from GitHub, trial run.
- **Done when:** both wrong starts are refused in a test or a trial run, and the right one passes.
- **Gate:** `make check` for the script, the trial release for the workflow.
- **Breaking:** none.
- **Rollback:** revert the commit.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.5. Close the gaps to the standard

- **For the person:** whoever looks for a plan finds this one in the portfolio's index.
- **Problem:** F20.
- **Change:** one row in `docs/PLANS.md` of the repository `standards`, prepared for the owner's pull request there.
- **Files:** none here.
- **Interface:** none.
- **Test first:** the index names `qrc` with "No plan".
- **States tested:** none apply.
- **Done when:** the row names this plan.
- **Gate:** the check of the index in `standards`.
- **Breaking:** none.
- **Rollback:** revert the commit.
- **Effort:** S · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.6. Watch every source of updates

- **For the person:** no forgotten key can be stolen.
- **Problem:** F23.
- **Change:** the owner deletes the secrets `CODECOV_TOKEN` and `SNYK_TOKEN` and switches on "Require actions to be pinned to a full-length commit SHA".
- **Files:** none.
- **Interface:** none.
- **Test first:** `gh api` lists both secrets, and `sha_pinning_required` is false.
- **States tested:** none apply.
- **Done when:** both are gone and the setting is on, with every workflow green.
- **Gate:** `gh api`, read at each release.
- **Breaking:** none.
- **Rollback:** a deleted secret has to be made again.
- **Effort:** S · **Depends on:** the owner · **Owner:** Sebastien Rousseau

#### P1.8. Designs: colours, figures, captions

- **For the person:** a heart on an invitation opens the page it promises.
- **Problem:** the code is released; no phone had read a figure from paper until 2027-01-01.
- **Change:** none; the sheet of P2.1 holds each figure.
- **Files:** none.
- **Interface:** none.
- **Test first:** the rows for the figures in the table of P2.1 are empty.
- **States tested:** done in `tests/design.rs`, and with an iPhone from a screen and from paper.
- **Done when:** the phone reads each figure.
- **Gate:** by hand, with P2.1.
- **Breaking:** none.
- **Rollback:** not needed.
- **Effort:** S · **Depends on:** D20 · **Owner:** Sebastien Rousseau

#### P1.9. More kinds of code

- **For the person:** a scanned event lands in the calendar.
- **Problem:** the code is released, and an iPhone has acted on each.
- **Change:** none; the sheet of P2.1 holds an event, a message, a call and a place.
- **Files:** none.
- **Interface:** none.
- **Test first:** the rows for them in the table of P2.1 are empty.
- **States tested:** done in `tests/links.rs` and `tests/payloads.rs`, and with an iPhone.
- **Done when:** the phone offers the right action.
- **Gate:** by hand, with P2.1.
- **Breaking:** none.
- **Rollback:** not needed.
- **Effort:** S · **Depends on:** D20 · **Owner:** Sebastien Rousseau

#### P1.10. Long codes in half the time

- **For the person:** a page with hundreds of labels is ready in half the time, and each code stays the same.
- **Problem:** F27.
- **Change:** keep each row and each column as whole numbers of 64 modules; find runs, squares and finder patterns with shifts and count them with `count_ones`. The reference comparison and the Lean models stay. `make compare` runs the eight texts against three crates in a folder of its own, outside the lock file of the crate. The limits of `make bench` go from ten to four times the measured time.
- **Files:** `src/code/mask.rs`, `benches/`, `docs/`, README table.
- **Interface:** none.
- **Test first:** a test that compares the new score with the present one, kept in the tests as the plain version, over all versions and masks; `make bench` with the tighter limits fails today on long codes.
- **States tested:** every version and mask, all dark, all light; a quiet and a busy computer.
- **Done when:** `make compare` shows at most 1.2 times `fast_qr` on all eight texts, and ten CI runs in a row pass.
- **Gate:** `make bench`, `tests/reference.rs`.
- **Breaking:** none: the same codes, bit for bit.
- **Rollback:** revert the commit.
- **Effort:** M · **Depends on:** none · **Owner:** Sebastien Rousseau

#### P1.11. A logo that cannot break the code

- **For the person:** a shop puts its sign in the middle and can trust that the code still opens.
- **Problem:** F28.
- **Change:** `Design` takes a logo: a PNG or JPEG, at most a fifth as wide as the code. It gets a light field of whole modules. For each block of codewords the library counts how many the field touches and compares it with what the level can repair, of which at most half may be used. If it does not fit, it takes a higher level or a larger version, and otherwise says so. An SVG holds the picture inside itself. Figures take no logo, as ADR 0004 decides.
- **Files:** `src/design/logo.rs`, `src/code/place.rs`, `tests/design.rs`, an ADR.
- **Interface:** `Design::logo`, one more case of `DesignError`, `--logo FILE`.
- **Test first:** a field that covers one codeword more than allowed is refused; today it is drawn.
- **States tested:** small, largest and too large logos, transparent ones, damaged files, every version and level.
- **Done when:** no accepted logo uses more than half of any block, over all 160 pairs, and the outside reader reads them (P1.16).
- **Gate:** `make check`, `make readers`.
- **Breaking:** yes, for code that lists every `DesignError`: it gains a case. The old overlay stays.
- **Rollback:** revert the commit.
- **Effort:** M · **Depends on:** D18, P1.14 · **Owner:** Sebastien Rousseau

#### P1.12. Print: PDF and EPS

- **For the person:** a printer gets a file with sharp edges in the right size, without another program.
- **Problem:** F29.
- **Change:** two small writers from the parts that the SVG already uses: plain vector shapes, a size in millimetres, no fonts. The smallest module that phones still read comes from P2.1 and is then written in the manual.
- **Files:** `src/design/print.rs`, `src/main.rs`, `tests/print.rs`.
- **Interface:** `Artwork::to_pdf` and `to_eps` with a width in millimetres; `--format pdf` and `eps`, `--width MM`.
- **Test first:** the files are missing today; a test checks structure, size on the page and the same shapes as the SVG.
- **States tested:** every shape, figure, caption and palette; the smallest and the largest size.
- **Done when:** macOS Preview and Ghostscript open both, and a picture made from each reads back.
- **Gate:** `make check`; the two viewers by hand before the release, with date and version.
- **Breaking:** none; it only adds.
- **Rollback:** revert the commit.
- **Effort:** M · **Depends on:** D18 · **Owner:** Sebastien Rousseau

#### P1.13. SEPA payments and one-time passwords

- **For the person:** an invoice opens the banking app with the right amount, and a new account lands in the authenticator app.
- **Problem:** F30.
- **Change:** `SepaPayment` after EPC069-12, with the check digits of the IBAN, the amount and the lengths tested, UTF-8, level M and at most version 13. `OneTimePassword` writes an `otpauth://` address; its secret never appears in an error or a debug text. Swiss bills wait: they need a page layout and a cross in the middle.
- **Files:** `src/payload/sepa.rs`, `src/payload/otp.rs`, `tests/payloads.rs`, a fuzz target.
- **Interface:** two new builders, each returning an error that names the field.
- **Test first:** every single mistyped digit of an IBAN is refused; a name with a line break cannot add a field.
- **States tested:** each field right, empty, too long and outside its characters.
- **Done when:** the example of the guideline comes out byte for byte, the fuzz target runs on the pull request, and a phone opens each (P2.1).
- **Gate:** `make check`, ClusterFuzzLite.
- **Breaking:** none; it only adds.
- **Rollback:** revert the commit.
- **Effort:** M · **Depends on:** D18 · **Owner:** Sebastien Rousseau

#### P1.14. Control over the code

- **For the person:** a row of labels has one size, and a code gets stronger where that costs nothing.
- **Problem:** F31.
- **Change:** a small set of wishes beside the level: a least version, a mask, and "raise the level when the version stays the same". Nothing changes for those who ask for nothing.
- **Files:** `src/code/mod.rs`, `src/code/bits.rs`, `src/main.rs`.
- **Interface:** `Wishes` and `QrCode::with`; `--least-version N` and `--strongest`.
- **Test first:** the codes with the same wishes differ from `qrcodegen` today, because they cannot be asked for.
- **States tested:** every version, mask and level; a version too small for the text.
- **Done when:** `tests/reference.rs` holds sums of `qrcodegen` for the wishes, and all agree.
- **Gate:** `make check`.
- **Breaking:** none; it only adds.
- **Rollback:** revert the commit.
- **Effort:** S · **Depends on:** D18 · **Owner:** Sebastien Rousseau

#### P1.15. Codes that a screen reader can name

- **For the person:** a blind reader hears "QR code" and what it is for, not silence.
- **Problem:** F35.
- **Change:** each SVG gets `role="img"` and a `title`. The name is "QR code", or the caption, or words that the caller gives. It is never the content, which may hold a password.
- **Files:** `src/svg.rs`, `src/design/paint.rs`, `src/main.rs`.
- **Interface:** one way to set the name; `--title WORDS`.
- **Test first:** the SVG of today has neither.
- **States tested:** no words, words with special characters, a Wi-Fi code.
- **Done when:** the tests find both in every SVG, and never the password.
- **Gate:** `make check`.
- **Breaking:** the text of an SVG changes, which the changelog names; the picture does not.
- **Rollback:** revert the commit.
- **Effort:** S · **Depends on:** D18 · **Owner:** Sebastien Rousseau

#### P1.16. An outside reader in the gate

- **For the person:** a change that makes codes unreadable never reaches anyone.
- **Problem:** F33 and F34.
- **Change:** a folder `readers/` with its own lock file, like `fuzz/`. `make readers` draws every shape, kind of eyes, level, palette and logo and reads it sharp, blurred, at half size, turned, with noise and in a shadow. Floors are recorded for each row and may only rise. The README and the manual say which readers do not take figures.
- **Files:** `readers/`, `Makefile`, `ci.yml`, `dependency-baseline.txt` with a line for the new lock file.
- **Interface:** none.
- **Test first:** a design whose eyes are one module too small must fail it.
- **States tested:** six harms for each picture.
- **Done when:** the job is green and required, and takes under five minutes.
- **Gate:** `make readers`.
- **Breaking:** none.
- **Rollback:** remove the folder and the job.
- **Effort:** M · **Depends on:** D19 · **Owner:** Sebastien Rousseau

#### P1.17. The last boxes of the standard

- **For the person:** everyone gets the manual page and the completions with the download, in the shell they use.
- **Problem:** F36 and F37.
- **Change:** the program's list of options writes the completions for bash, zsh, fish and PowerShell and the option part of the manual page; the archives hold them; provenance covers every file of the release; CI gets a beta toolchain and two small checks of our own for Markdown and common misspellings; the README gets the measured comparison.
- **Files:** `xtask/`, `completions/`, `man/`, `scripts/`, `release.yml`, `ci.yml`, `README.md`.
- **Interface:** none.
- **Test first:** a check that each archive holds the manual page fails today.
- **States tested:** a release on each system; a changed option without its completion.
- **Done when:** the trial release shows all files, and each new job is required.
- **Gate:** `make check`, `make verify-install`, the trial release.
- **Breaking:** none.
- **Rollback:** revert the commit.
- **Effort:** M · **Depends on:** P0.7 · **Owner:** Sebastien Rousseau

#### P2.1. Codes in front of a camera

- **For the person:** whoever prints a code knows from how far and in which shape it can be read.
- **Problem:** F38; and no camera had read one of our codes from paper.
- **Change:** prepare one sheet to print and one page to show: each shape, figure, logo and payload, at three sizes. The owner reads them with an iPhone and an Android phone, which takes about 20 minutes, and ticks the results.
- **Files:** `docs/CAMERAS.md` and the two files, made by a command.
- **Interface:** none.
- **Test first:** the table with empty cells.
- **States tested:** paper, a light screen and a dark screen.
- **Done when:** each cell has a result, a date and a phone; a design that one phone cannot read is repaired or its limit is written beside it.
- **Gate:** none; done by hand before a release that changes drawing.
- **Breaking:** none.
- **Rollback:** not needed.
- **Effort:** M · **Depends on:** D20, P1.11 to P1.13 · **Owner:** Sebastien Rousseau

#### P2.2. Two places to install from

- **For the person:** `qrc` is there after one command.
- **Problem:** no collection has the package.
- **Change:** prepare the recipe for the Arch User Repository from `pkg/arch` and a formula for a Homebrew tap, both with the checksums of the release. The owner sends them in. Beonux takes the package into its own image. The Debian and Fedora recipes stay ready for a sponsor.
- **Files:** `pkg/arch`, `pkg/homebrew`, `docs/PACKAGING.md`.
- **Interface:** none.
- **Test first:** `scripts/try_package.sh` on a clean Arch image, which passes, and the same for the formula on macOS.
- **States tested:** fresh, again and removal.
- **Done when:** `qrc --version` says 0.0.10 after an install from each.
- **Gate:** the trial release.
- **Breaking:** none.
- **Rollback:** ask the collection to take it back.
- **Effort:** S · **Depends on:** D21, the release · **Owner:** Sebastien Rousseau

#### P2.3. Micro QR, Kanji mode, split codes

- **For the person:** a tiny part carries a code of 11 by 11 squares, and a Japanese text takes less room.
- **Problem:** 8 projects of 25 offer Kanji mode, 7 Micro QR and 2 split codes; nobody has asked for them here.
- **Change:** only with choice B of D18: Micro QR M1 to M4, Kanji mode with a table made from the Unicode data, and up to 16 codes for one text. Whether phone cameras read Micro QR has not been tested; P2.1 would have to say.
- **Files:** `src/code/`, `tests/reference.rs`.
- **Interface:** new types beside `QrCode`.
- **Test first:** sums of codes made by libqrencode.
- **States tested:** every version, level and mode.
- **Done when:** all sums agree, and the outside readers read them where they can.
- **Gate:** `make check`.
- **Breaking:** none; it only adds.
- **Rollback:** revert the commit.
- **Effort:** L · **Depends on:** D18 · **Owner:** Sebastien Rousseau

### Release Map

| Release | Phase | Items | Breaking | Categories Lifted | Target |
| --- | --- | --- | --- | --- | --- |
| 0.0.9 | P0 and P1 | P0.1 to P0.6, P1.1 to P1.9 | Yes | all | released 2027-01-01 |
| 0.0.10 | P0, P1 and P2 | P0.5, P0.7, P0.8, P1.5, P1.6, P1.8, P1.9, P1.10, P1.11, P1.12, P1.13, P1.14, P1.15, P1.16, P1.17, P2.1, P2.2, P2.3 | Yes: new fields of `Design` and `QRCode`, new cases of two errors | all; C1 to C8 | with Beonux 0.0.1 |

## 8. Risks and Trade-offs

| Risk or Trade-off | Likelihood | Impact | Mitigation | Trigger to Act |
| --- | --- | --- | --- | --- |
| The faster scoring chooses another mask than today | Medium | High | The present version stays in the tests and both are compared for every version and mask | any difference |
| 0.0.10 grows and Beonux 0.0.1 has to wait | Medium | High | P0.7 and P0.8 come first; the rest can move to 0.0.11 without undoing them | Beonux names its day |
| A logo passes the count and still fails on a phone | Medium | Medium | Only half of the repair is used, and P2.1 tests logos | one phone that does not read one |
| A new payload is almost right, and a bank refuses it | Low | High | The example of the guideline byte for byte, and a real banking app before "tested" is written | a refused code |
| Scores of 9 are given for work that is merely built | Medium | High | The acceptance floor in section 5 | a 9 without a link to its evidence |
| An encoder of our own hides a fault that a common crate would not have | Low | High | Outside reference, proofs, fuzzing, and the outside reader | any difference from the reference |

## 9. Not to Build

- **Cut** rMQR: 3 of 25 projects have it, and it needs a second encoder.
- **Cut** a reader for photographs: `rqrr`, zxing-cpp and `qr` do it, and the README sends people there.
- **Cut** dynamic codes through a server: the last one sent people's data to a stranger's address (changelog, 0.0.9).
- **Cut** Swiss bills in 0.0.10: the rules ask for a whole payment part on the page, not only a code.
- **Cut** animated codes and gradients: they look good and make reading harder, and nobody needs them for Beonux.
- **Cut** versions for other languages: the program and the browser module serve them.

**Unchanged and still out of scope:** `no_std`, text given on the command line, FNC1 (GS1 Digital Link does not need it).

## 10. Definition of Done

The plan is complete when:

- every Engineering Scorecard category and every Repository Standard category meets its 10/10 bar on the default branch;
- every bar's gate is a required status check;
- the last two releases kept every category (no waivers);
- every claim in the README and docs points to the test or benchmark that proves it;
- the ceilings in section 5 are lifted or still recorded with their reason.

## 11. Method and Evidence

- **Read:** all of `src/code/`, the program, the designs and the workflows at `4923a15`; the code generator of beonux-shell; the READMEs of 25 projects; the settings of the repository on GitHub, on 2027-01-01.
- **Not done:** libraries in other languages were not run, so their speeds are not compared. Word searches in READMEs can miss a feature. The standards behind a paywall were read in their preview pages only. GS1's own pages were not read. One phone read the codes, from a screen and from one printer.

| Command | Result | Date |
| --- | --- | --- |
| eight texts, level M, encoding only, medians on an Apple M1 Pro with other work running | see the next table | 2027-01-01 |
| `sample` on `qrc` with 1,200 bytes | about 90% of the time in `src/code/mask.rs` | 2027-01-01 |
| designs without a figure read by `rqrr` 0.12: 8 styles, 3 texts, 2 levels | 48 of 48 sharp, blurred, at half size and turned by 12 degrees; 26 of 48 with noise, none of them diamonds; 32 of 48 in a shadow | 2027-01-01 |
| the figures read by `rqrr` 0.12, before and after they were drawn anew | none; then 36 of 36 clean, blurred, at half size and turned | 2027-01-01 |
| the five figures read by Apple Vision and by ZXing | 447 and 442 of 450 | 2026-12-31 |
| Scorecard, each check | Code-Review 0, Contributors 0, Signed-Releases 0 (before 0.0.9), Best Practices 2, Branch-Protection 3, all others 10 | 2027-01-01 |
| `make coverage` | 100% of lines, functions and regions | 2026-12-31 |
| comparison with `qrcodegen` 1.8.0, versions 1 to 40, four levels | 160 of 160 equal with the same mask | 2026-12-31 |
| comparison with libqrencode 4.1.1 (Micro QR) and segno 1.6.6 (Kanji) | 416 of 416 equal | 2027-01-01 |
| `make readers`, 252 codes read by `rqrr` 0.12 | 252 clean, blurred and at half size, 250 turned; with noise and in a shadow between none and all, by kind | 2027-01-01 |
| the sheet for a phone, read by ZXing 3.2.3 | 27 of 27 | 2027-01-01 |
| the same sheet, read by an iPhone from a screen | 25 of 27; not the b and not Micro QR | 2027-01-01 |
| the same sheet from paper, printed by a Brother HL-L2400DW | 26 of 27; not Micro QR | 2027-01-01 |
| the b in front of an iPhone, each code with its own address: round eyes; outer corners with the larger hole; the b as it is | 1 of 6; 3 of 3; 3 of 3 | 2027-01-01 |
| fuzzing of `account`, `encode` and `logo`, 50 seconds each | no fault | 2027-01-01 |
| the eight texts again after P1.10, rustc 1.101.0 | 18.5, 14.2, 22.5, 27.6, 22.0, 54.8, 318 and 37.7 microseconds; `fast_qr` 38.3, 31.2, 46.6, 68.7, 46.4, 114, 680 and 81.8 | 2027-01-01 |

Before P1.10, with 0.0.9:

| Text | Bytes | Version: qrc, fast_qr, qrcode, qrcodegen | Microseconds: qrc, fast_qr, qrcode, qrcodegen |
| --- | --- | --- | --- |
| Web address | 27 | 3, 3, 3, 3 | 40, 38, 355, 73 |
| Web address in capitals | 27 | 2, 2, 2, 2 | 29, 30, 250, 43 |
| GS1 link | 56 | 4, 4, 4, 4 | 52, 47, 476, 100 |
| Czech payment | 88 | 5, 6, 5, 6 | 71, 71, 630, 181 |
| Wi-Fi network | 47 | 4, 4, 4, 4 | 52, 47, 478, 98 |
| Digits | 400 | 9, 9, 9, 9 | 189, 110, 1,405, 353 |
| Plain text | 1,200 | 29, 29, 29, 29 | 1,420, 702, 9,473, 2,341 |
| Japanese | 108 | 7, 7, 7, 7 | 100, 81, 969, 223 |

## 12. Family Members

| Repository | Role | Latest Release | Plan Coverage |
| --- | --- | --- | --- |
| `beonux/beonux-qr` | lead and only member | 0.0.9 | this plan |

## 13. Sources

Read on 2027-01-01, unless a line says otherwise.

- Verified: stars, licences, last changes and READMEs of 25 projects, from the GitHub API, such as <https://github.com/heuer/segno>, <https://github.com/nayuki/QR-Code-generator>, <https://github.com/Shane32/QRCoder> and <https://github.com/erwanvivien/fast_qr>
- Verified: downloads, from the interfaces of crates.io, npm and PyPI, <https://crates.io/crates/qrc>
- Verified: the OpenSSF Scorecard of this repository, <https://scorecard.dev/viewer/?uri=github.com/beonux/beonux-qr>
- Verified: the foreword of ISO/IEC 18004:2024 in a search result of its preview, <https://webstore.ansi.org/preview-pages/ISO/preview_ISO+IEC+18004-2024.pdf>
- Verified: EPC069-12, version 3.0, read in full on 2027-01-01; a newer one may exist, as a Belgian guideline speaks of rules from February 2026, <https://europeanpaymentscouncil.eu/sites/default/files/kb/file/2022-09/EPC069-12%20v3.0%20Quick%20Response%20Code%20-%20Guidelines%20to%20Enable%20the%20Data%20Capture%20for%20the%20Initiation%20of%20an%20SCT_0.pdf>
- Unverified: EPC153-22 on addresses, from a search result, <https://europeanpaymentscouncil.eu/sites/default/files/kb/file/2024-11/EPC153-22%20v2.0%20EPC%20guidance%20document%20-%20Provision%20of%20Addresses%20under%20the%20EPC%20Payment%20Schemes.pdf>
- Unverified: Sunrise 2027, from a trade page, <https://www.videojet.com/us/homepage/resources/learn/gs1-sunrise-2027.html>
- Verified: what Flathub takes, and that programs for the terminal are not among it, <https://docs.flathub.org/docs/for-app-authors/requirements>
- Unverified: the cost of a logo in reading distance, one vendor's simulation, <https://www.favecard.co/en/blog/qr-code-size/>
- Verified: RFC 2426, vCard MIME Directory Profile, 2026-12-31, <https://www.rfc-editor.org/rfc/rfc2426>
- Verified: ZXing, Barcode Contents, the Wi-Fi convention, 2026-12-31, <https://github.com/zxing/zxing/wiki/Barcode-Contents>
- Verified: GS1 Digital Link, the example number and the order of the keys in tests, 2026-12-31, <https://ref.gs1.org/standards/digital-link/>

## 14. Plan History

| Plan Version | Date | Change |
| --- | --- | --- |
| 1 | 2026-12-31 | first plan, from the audit at `8400c4a` |
| 2 | 2026-12-31 | the fixes made locally, decisions D1 to D5 made, designs and more kinds of code added, scores raised |
| 3 | 2027-01-01 | rewritten for 0.0.10: comparison with 25 projects, findings F26 to F37, decisions D18 to D21, an acceptance floor of 9; two scores lowered. The same day approved, D18 to D21 made, and the code written |
