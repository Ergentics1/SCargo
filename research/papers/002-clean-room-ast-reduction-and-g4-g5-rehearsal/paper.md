# Zero-Trust AST Proof Compression and G4–G5 Airlock Rehearsal for a 15-Million-Line Lean 4 Formalization of the Riemann Hypothesis

**Ergentics Working Paper Series — Paper 002**  
**Organization**: Ergentics · **Copyright**: © 2026 Ergentics, LLC (MIT License)  
**Edition**: Working Paper v1.2 (Clean-Room Concrete Patch, Arc 8 Cluster-Atomic 5-Zone Synthesis, G4–G5 Rehearsal & Arc 9 Live Remote Lean `v4.36.0` Wave 1 Study)  
**Interactive Companion Reader**: [Offline HTML Reader (`index.html`, zero-CDN)](index.html)  
**Companion Study**: [Working Paper 001 (v2.1)](../001-riemannian-formulary-and-reduction-architecture/paper.md)  
**Subject Areas**: Formalized Mathematics · Proof Engineering · Compiler & AST Compression · Reproducible Verification  
**Keywords**: Lean 4, Riemann Hypothesis, AST Proof Compression, Unified-Diff Verification, Cluster-Atomic Bin-Packing, Clean-Room Airlock, Continuous-Integration Attestation, Cross-Language Parity, Correspondence Principle

---

## Abstract

In [Working Paper 001](../001-riemannian-formulary-and-reduction-architecture/paper.md), we audited a complete, axiom-minimal Lean `v4.36.0` formalization of the Riemann Hypothesis (RH) and Generalized Riemann Hypothesis (GRH) spanning **149,397 modules**, **15,168,601 source lines**, and **871.37 megabytes**, and proposed a clean-room three-tier compression roadmap before editing a single line of the verified reference proof. This second working paper executes the **clean-room pre-flight qualification phase** (Arcs 4–8 of `SCargo`) and—in **v1.2 (Arc 9)**—crosses the airlock into **live remote Lean `v4.36.0` G4 execution across six parallel flight-article Pull Requests (`#1`–`#6`)** on `Ergentics1/Riemannian` while keeping `main` strictly frozen at baseline `51d9b1a280` (`8/8` Zone A SHA-256 locks verified).

We report five primary engineering and empirical contributions (extended in **v1.1** by [Section 6.4](#64-v11-addendum--arc-8-adaptive-5-zone-synthesis--cluster-atomic-bin-packing) and in **v1.2** by [Section 6.5](#65-v12-addendum--arc-9-live-remote-lean-v4360-g4-wave-1-execution--multi-zone-verification)):

1. **Concrete Multi-Zone AST Patch Synthesis & Pure In-Memory Round-Trip Verification (Section 3 & Section 4)**: Across the opening three mutually disjoint, interface-isolated zones totaling **137 target files** (`56,865` source lines, `4,380,145` bytes)—unreferenced dead leaves (`Z-C0`, `112` files), explicit `@`-application chains in `CapelliIdentities` (`Z-C2`, `24` files), and redundant transitive imports in the `EveryCharacterOfLiteratureOfVWin` merge hub (`Z-C4`, `1` file)—our deterministic AST-aware generator reclaims **32,166 source lines (−56.6%)** and **1,650,480 raw bytes (−37.7%)**. All **137/137** emitted unified-diff patches pass pure in-memory hunk round-trip reconstruction, token-stream or transitive-closure invariance, and read-only `git apply --check` against baseline `51d9b1a280`. In **Arc 8 (hardened for `v1.2`)**, expanding synthesis across all **5 Zone C tracks (`Z-C0`, `Z-C1A`, `Z-C2`, `Z-C3`, `Z-C4`)** with cluster-atomic `Z-C3` bin-packing and same-namespace direct reuse strictly contains all `137/137` Arc 6 files and scales the verified clean-room budget to **1,080 files**, **−55,197 source lines (−51.6%)**, and **−3,956,435 raw bytes (−3.96 MB, −44.2%)**, with **1,080/1,080** passing read-only `git apply --check`.
2. **Layout-Safe Bounded-Width Wrapping & Lean `v4.36.0` `module` Pre-Flight Proofs (Section 3.2 & Section 6.4)**: Introducing a fail-closed layout-keyword/comment/bar scanner (`1,179` spans guarded and skipped in Arc 6) paired with `≤ 160`-character 2-space continuation wrapping across `2,567` balanced `@`-spans preserves exact whitespace-tokenized identity (`tok(before) == tok(after)` on `24/24` Arc 6 files and `28/28` Arc 8 files) and caps every rewritten line at its file baseline bound, while standalone Lean `v4.36.0` `module` fixtures (`CompactCse`, `WrapperAliasStrict`, `PrivateDedupe`) formally prove definitional (`rfl`), binder-plicity, universe, same-namespace/cross-namespace deduplication, and `.eq_1` equation-lemma invariance under hardened `leanchecker`.
3. **Upstream Small-Runner CI Discovery (`scripts/quick-check.py:80`), Cluster-Atomic Bin-Packing & G4–G5 Airlock Rehearsal (Section 5 & Section 6.4)**: Read-only inspection of the upstream CI controller revealed an undocumented deletion-deferral rule (`not (candidate/name).is_file()` forces full-build deferral). Under cluster-atomic **Min-Closure-Union Bin-Packing** (`argmin |S ∪ A(m)|`, `|S| ≤ 8`, `|S ∪ A(m)| ≤ 2,000`, `0/19` split `Z-C3` clusters), small-runner `quick-check` eligibility across the `1,080`-file portfolio rises from **`404` files (`51` shards) to `504` files (`66` shards, `+100` files / `+24.8%`)**. Fail-closed guards enforce **25 adversarial negative controls** (`NEG-R1`..`NEG-R8` + `NEG-S1`..`NEG-S9` + `NEG-W1`..`NEG-W8`) under strict `PRIN-06` anti-spoof governance.
4. **Live Remote Lean `v4.36.0` Wave 1 Execution Across 6 Parallel PRs (`v1.2`, Section 6.5)**: Launching six parallel flight-article PRs (`#1`–`#6`, all kept OPEN off frozen `51d9b1a280`) across three zones—completing **`28/28` `Z-C2` `CapelliIdentities` files** (`PR #1`–`#4`), executing the first live **`Z-C1A` forwarding wrapper shard** (`PR #5`, `7` `A1-alias` + `1` `A2-tight-theorem`), and executing the first live **cluster-atomic `Z-C3` private-lemma deduplication shard** (`PR #6`, `4` complete atomic clusters covering both same-namespace direct reuse and cross-namespace `private abbrev`)—achieved **6/6 first-run PASS** on hosted GitHub `ubuntu-latest` runners (`44` roots, **`−19,150` lines / `−680,141` bytes**, **`646.53s` remote `lake build` + `295.60s` independent `leanchecker`**), plus automated **G2+G4 downstream probes** compiling **`8` real downstream importers (`76.34s`) and `21` `@`-binder-plicity `#check` declarations (`0` errors)** while keeping `full_g5_attested = false`.
5. **Triple-Compartment Standalone Verification & Octuple (`8/8`) Byte-for-Byte Parity (Section 2 & Section 6.5)**: Every invariant is verified strictly independently ("no combo") across **Lean `v4.36.0`** (`128/128` atomic guards across `11` executables, `20/20` `leanchecker`-verified modules), **Rust `1.100.0`** (`14` zero-unsafe crates, `-D warnings`), and **Open-Source Swift `6.4.3`** (`12` Swift Testing suites, strict Swift 6 concurrency), achieving **$\Delta_{\text{parity}} = 0$ byte-for-byte JSON parity** across all **eight** cross-language engines (`ground`, `airlock`, `census`, `emit`, `patch`, `rehearsal`, `synth`, `wave`).

---

## Table of Contents

- [1. Introduction & Relationship to Working Paper 001](#1-introduction--relationship-to-working-paper-001)
- [2. Clean-Room Methodology, Correspondence Governance & Zero-Copy Constraints](#2-clean-room-methodology-correspondence-governance--zero-copy-constraints)
  - [2.1 The Correspondence Principle Across Rung 1–Arc 9](#21-the-correspondence-principle-across-rung-1arc-9)
  - [2.2 Zero-Copy Clean-Room Boundary (`UP-08`) & Anti-Theater Provenance (`PRIN-06`)](#22-zero-copy-clean-room-boundary-up-08--anti-theater-provenance-prin-06)
  - [2.3 Strict Standalone Compartment Architecture ("No Combo")](#23-strict-standalone-compartment-architecture-no-combo)
- [3. Concrete AST Transform Architecture & Lean `v4.36.0` Pre-Flight Proofs](#3-concrete-ast-transform-architecture--lean-v4360-pre-flight-proofs)
  - [3.1 Zone `Z-C0`: Unreferenced Dead-Leaf Module Pruning](#31-zone-z-c0-unreferenced-dead-leaf-module-pruning)
  - [3.2 Zone `Z-C2`: Layout-Free Balanced-AST `@`-Chain Wrapping & Guarded CSE](#32-zone-z-c2-layout-free-balanced-ast--chain-wrapping--guarded-cse)
  - [3.3 Zone `Z-C4`: Closure-Preserving Transitive Import-Hub Pruning](#33-zone-z-c4-closure-preserving-transitive-import-hub-pruning)
  - [3.4 Pure In-Memory Unified-Diff Round-Trip Verification](#34-pure-in-memory-unified-diff-round-trip-verification)
- [4. Empirical Results: Verified 137-File AST Reduction Dataset](#4-empirical-results-verified-137-file-ast-reduction-dataset)
  - [4.1 Cross-Zone Mass Reduction Budget](#41-cross-zone-mass-reduction-budget)
  - [4.2 Per-File `Z-C2` Pareto Concentration & Formatting Envelope](#42-per-file-z-c2-pareto-concentration--formatting-envelope)
  - [4.3 Cross-Language Determinism & Read-Only Apply Audit](#43-cross-language-determinism--read-only-apply-audit)
- [5. Upstream CI Discovery & G4–G5 Airlock Rehearsal Architecture](#5-upstream-ci-discovery--g4g5-airlock-rehearsal-architecture)
  - [5.1 Upstream `quick-check.py:80` Deletion-Deferral Discovery](#51-upstream-quick-checkpy80-deletion-deferral-discovery)
  - [5.2 Exact G4–G5 Receipt Contracts (`RG-1`..`RG-6`)](#52-exact-g4g5-receipt-contracts-rg-1rg-6)
  - [5.3 Eight Adversarial Negative Controls (`NEG-R1`..`NEG-R8`) & Lean Kernel Soundness Theorems](#53-eight-adversarial-negative-controls-neg-r1neg-r8--lean-kernel-soundness-theorems)
- [6. Limitations, Flight-Article Pilot Readiness, Arc 8 Expansion & Live Wave 1 Execution](#6-limitations-flight-article-pilot-readiness-arc-8-expansion--live-wave-1-execution)
  - [6.4 v1.1 Addendum — Arc 8 Adaptive 5-Zone Synthesis & Cluster-Atomic Bin-Packing](#64-v11-addendum--arc-8-adaptive-5-zone-synthesis--cluster-atomic-bin-packing)
  - [6.5 v1.2 Addendum — Arc 9 Live Remote Lean `v4.36.0` G4 Wave 1 Execution & Multi-Zone Verification](#65-v12-addendum--arc-9-live-remote-lean-v4360-g4-wave-1-execution--multi-zone-verification)
- [7. Primary Bibliography & Standards](#7-primary-bibliography--standards)
- [Appendix A. Clean-Room Provenance, Digests & Reproducibility Commands](#appendix-a-clean-room-provenance-digests--reproducibility-commands)

---

## 1. Introduction & Relationship to Working Paper 001

[Working Paper 001](../001-riemannian-formulary-and-reduction-architecture/paper.md) established the historical, lexical, and baseline structural inventory of the November 2026 Lean `v4.36.0` formalization of RH and GRH (Alpöge, 2026; `leanprover-community/riemann-hypothesis`, baseline commit `51d9b1a28026d458aef9c9af3df8b083276e3d2d`). That study quantified a severe maintenance tax—**3,237,012 lines (21.3%) of non-mathematical scaffolding**, **36,255 forwarding wrapper files**, **112 statically unreferenced leaf modules**, a **5,308-import central merge wall**, and dense machine-generated explicit `@`-instantiations—and argued that responsible compression requires controlled, zero-trust qualification inside an isolated laboratory prior to any mutation of the verified reference proof.

Between Paper 001's observational baseline and an actual remote CI build on the target proof repository lies a critical engineering gap:

1. **Structural statistics are not executable patches.** Knowing that a hub imports `5,308` modules or that `24` `CapelliIdentities` files exhibit extreme indentation depth does not prove that deterministic, syntax-safe, diff-readable edits exist without breaking Lean 4's layout rules, `module` visibility boundaries, or `.eq_1` equation lemmas.
2. **Local syntactic validity is not remote CI acceptance.** Because compiling the complete proof from scratch requires roughly `187–240` core-hours and `> 150 GB` RAM for `lean4export`, practical upstream contributions must respect the exact admission predicates of the upstream CI controllers (`scripts/quick-check.py`, `scripts/ci-build.py`, `comparator.json`, `export-targets.txt`, and dual-kernel `leanchecker-paranoid` + `nanoda_bin` replay).
3. **Pre-flight simulation must never impersonate remote attestation.** In large formalization workflows, mixing local rehearsals with real remote CI receipts—or promoting changed-module G4 diagnostics to full G5 release claims—creates an unacceptable audit hazard.

Working Paper 002 documents the resolution of all three challenges across **Arcs 4–9** of `SCargo`, using the harmonized cross-era lexicon (`data/sources/standard_vocabulary_v1.json`, `v1.1.0`) established in Paper 001, enforcing strict code/data separation (`AUD-07`) across every empirical chart and table, and providing a zero-CDN offline interactive companion reader ([`index.html`](index.html)).

---

## 2. Clean-Room Methodology, Correspondence Governance & Zero-Copy Constraints

### 2.1 The Correspondence Principle Across Rung 1–Arc 9

Every stage of `SCargo` is governed by **The Correspondence Principle** (Bohr, 1920): any higher verification arc MUST smoothly contain every lower rung's guarantees without regression ($\Delta_{\text{logic}} = 0$, $\Delta_{\text{parity}} = 0$). Table 1 summarizes the monotonic progression from Rung 1 boundary-seam defense through Arc 9's live remote Lean `v4.36.0` Wave 1 verification ledger.

| Rung / Arc | Release | Verification Objective | Key Verified Artifact |
|---|---|---|---|
| **Rung 1** | `v0.2.0` | Cross-type boundary-seam witnesses (`D ↔ R ↔ P`, `13` live witnesses, `14` defects, `RCT-R1` `7/7`) | `data/trials/rct_r1_config_v1.json` |
| **Rung 2** | `v0.4.0` | Canonical JSON grounding codec & `AUD-07` cross-language parity (`ground`) | `data/trials/rung2_fuzz_corpus_v1.json` |
| **Rung 3** | `v0.5.0` | Zero-trust transfer airlock (`airlock`), Zone A protection & `ICD-SCARGO-RIEM-001` | `transfer/packages/rung3_airlock_manifest_v1.json` |
| **Arc 4** | `v0.6.0` | High-mass structural census (`census`) across `Z-C0`–`Z-C4` + `UP-08` lexicon sync (`v1.1.0`) | `data/trials/arc4_high_mass_census_v1.json` |
| **Arc 5** | `v0.7.0` | Real Lean `v4.36.0` `module` pre-flight fixtures (`Leaf`, `Mid`, `WrapAlias`, `HubPruned`) + dual-route `UP-07` shards (`emit`) | `transfer/bundles/arc5_preflight_bundles_v1.json` |
| **Arc 6** | `v0.8.0` | Concrete AST-aware unified-diff patch generator & pure in-memory round-trip verifier (`patch`) + `CompactCse` proof | `transfer/patches/arc6_patch_plan_v1.json` |
| **Arc 7** | `v0.9.0` | G4–G5 CI receipt ingestor (`stage`/`ingest`/`verify`), `quick-check.py:80` routing refinement & Paper 002 `AUD-07` publication | `transfer/rehearsal/arc7_g4_g5_rehearsal_v1.json` |
| **Arc 8** | `v0.10.0` | Full 5-zone adaptive AST synthesizer (`synth`), Lean `WrapperAliasStrict` + `PrivateDedupe` proofs, cluster-atomic Min-Closure-Union bin-packing & Paper 002 offline reader | `transfer/patches/arc8_adaptive_synth_plan_v1.json` |
| **Arc 9** | `v0.11.0` | Live remote Lean `v4.36.0` G4 Wave 1 execution across 6 parallel PRs (`#1`–`#6`), G2+G4 downstream signature probes, multi-receipt verifier (`wave`), octuple (`8/8`) parity & Paper 002 `v1.2` Figure 5 | `transfer/receipts/pilot_wave1_ledger_v1.json` |

### 2.2 Zero-Copy Clean-Room Boundary (`UP-08`) & Anti-Theater Provenance (`PRIN-06`)

Two non-negotiable operational constraints govern all Arc 4–Arc 9 deliverables:

- **Zero Verbatim Upstream Copy (`UP-08`)**: No upstream Lean proof body or raw `.patch` hunk containing upstream source lines is committed into `SCargo`. Instead, `transfer/patches/arc6_patch_plan_v1.json` and `arc8_adaptive_synth_plan_v1.json` record deterministic SHA-256 digests (`before_sha256`, `after_sha256`, `patch_sha256`), structural operation counts, and round-trip verdicts, while optional `.patch` materialization writes only to scratch space outside git tracking. All Lean `v4.36.0` pre-flight fixtures (`SCargoLean/Preflight/*.lean`) are synthetic clean-room analogs authored from scratch under MIT copyright.
- **Anti-Theater Honesty (`PRIN-06`)**: Clean-room rehearsal artifacts (`transfer/rehearsal/arc7_g4_g5_rehearsal_v1.json`) explicitly encode `"rehearsal_mode": true`, `"remote_ci_attestation": false`, and `"target_repo_mutation_allowed": false`. Live Wave 1 G4 receipts (`transfer/receipts/pilot_01..pilot_06` and `pilot_wave1_ledger_v1.json`) explicitly encode `"rehearsal_mode": false`, `"remote_ci_attestation": true`, `"full_build": false`, and `"full_g5_attested": false`, and are rejected by Lean, Rust, and Swift if offered to attest full G5 `Main` + `nanoda_bin` release equivalence.

### 2.3 Strict Standalone Compartment Architecture ("No Combo")

To eliminate single-language blind spots, `SCargo` forbids FFI bridges or cross-language test orchestration. Three completely independent toolchains verify the identical JSON contracts:

- **Lean `v4.36.0` Formal Kernel**: Pure kernel proofs (`warningAsError = true`, zero `sorry`, zero `native_decide`) checked independently by `leanchecker` across all **20 modules** (`19` through Arc 8 + `PilotWave` in Arc 9), plus **11 standalone guard executables** executing **128 atomic fail-closed assertions**.
- **Rust `1.100.0` Systems Engine**: Zero external crates, `#![forbid(unsafe_code)]`, `clippy -D warnings`, executing high-speed read-only scanning, AST patch generation, unified-diff round-trip verification, G4–G5 CI receipt ingestion, cluster-atomic 5-zone synthesis, and Wave 1 multi-receipt verification across **14 workspace crates**.
- **Open-Source Swift `6.4.3` Contract Engine**: Zero external dependencies, strict Swift 6 concurrency (`Sendable`), `.treatAllWarnings(as: .error)`, zero `try?` / `withUnsafe*`, mirroring all eight cross-language engines to **octuple (`8/8`) byte-for-byte JSON parity ($\Delta_{\text{parity}} = 0$)** against Rust.

---

## 3. Concrete AST Transform Architecture & Lean `v4.36.0` Pre-Flight Proofs

Arc 6 operationalized three disjoint, mathematically conservative AST transforms over the `137` highest-confidence target files identified by Arc 4's high-mass census and Arc 5's sharding plan. Every transform preserves Zone A (`0` edits to `Challenge.lean`, `Main.lean`, `lakefile.toml`, `lake-manifest.json`, `comparator.json`, `export-targets.txt`, `lean-toolchain`) and freezes all high-impact shared interfaces (`> 1,000` direct importers).

### 3.1 Zone `Z-C0`: Unreferenced Dead-Leaf Module Pruning

Static reachability analysis from Paper 001's Cooper–Harvey–Kennedy dependency trace identified **112 modules** inside `Development/AutomorphicArithmetic/FlagMeasures/` with **static in-degree `0`** (never transitively imported by `Main.lean` or `Challenge.lean`). Zone `Z-C0` emits deterministic git file-deletion diffs (`--- a/<path>` / `+++ /dev/null`) removing all `112` files (`8,060` lines, `468,760` bytes) while verifying zero dangling references across the remaining `149,284` active modules.

### 3.2 Zone `Z-C2`: Layout-Free Balanced-AST `@`-Chain Wrapping & Guarded CSE

Arc 4's census revealed that `24` modules under `Development/AutomorphicArithmetic/IntegralCasts/CapelliIdentities/` carry extreme vertical line inflation caused by deeply indented, machine-dumped explicit typeclass applications (`@Finset.sum`, `@HSMul.hSMul`, `@HMul.hMul`, `@AddMonoidHom.coeFn`, etc.). Two failure modes make naive text collapsing hazardous in Lean 4:

1. **Layout-sensitivity breakage**: Collapsing across line comments (`--`), block comments (`/-`), string literals, backticked names, pattern-matching bars (`|`), or Lean 4 layout-bearing keywords (`by`, `let`, `have`, `match`, `fun`, `do`, `where`, `with`, `if`, `then`, `else`, `calc`, `show`) alters parse structure.
2. **Diff-readability catastrophe**: Collapsing an entire balanced expression onto a single unbounded line yields monolithic multi-kilobyte lines that defeat human review and git diff tooling.

Our `Z-C2` transform therefore enforces a strict **four-layer AST guardrail**:

- **Balanced-Delimiter Scanner**: Identifies multi-line parenthesized expressions `(...)` containing either `≥ 2` explicit `@` tokens or a targeted `@`-head application.
- **Fail-Closed Layout Exclusion**: Rejects and leaves verbatim any span containing comments, string literals, backticks, `|`, or any of the `13` Lean 4 layout keywords (`1,179` spans safely skipped across the `24` files).
- **Bounded-Width Wrapping (`≤ 160` characters)**: Collapses safe multi-line spans (`2,567` spans total) onto canonical single-space token runs and wraps cleanly at `≤ 160` characters with deterministic 2-space continuation indentation, strictly preserving the baseline maximum line bound (`max_line_after = 280 ≤ 280`).
- **Token-Stream Identity Post-Condition (`P2`)**: Asserts byte-exact equality of the whitespace-tokenized Lean token stream (`tok(before) == tok(after)`) and balanced delimiter counts on every single rewritten file.

In parallel, our standalone Lean `v4.36.0` `module` pre-flight suite (`SCargoLean/Preflight/CompactCse.lean`) formally verifies both `≤ 160`-char wrapped explicit `@`-chains and **0-free-variable `abbrev` CSE** under real Lean `v4.36.0` `module` compilation (`rfl` definitional equality + `.eq_1` equation-lemma preservation, verified by `leanchecker`). Guarded `abbrev` CSE remains staged as an opt-in second pass once `Z-C2` formatting patches clear remote `quick-check`.

### 3.3 Zone `Z-C4`: Closure-Preserving Transitive Import-Hub Pruning

Paper 001 identified `Development/AutomorphicArithmetic/CharacterBoxes/EveryCharacterOfLiteratureOfVWin.lean` as a central merge wall directly listing **5,308 `public import` lines** (`5,950` lines total, `614,479` bytes). Computing the exact transitive import closure over the `149,284`-module acyclic graph via Kahn's topological order reveals that **5,054 of those 5,308 direct imports are strictly redundant**—already transitively supplied by the remaining **254 minimal direct imports** (`254` `public import`s + `642` proof/header lines = `896` lines retained).

Our `Z-C4` pass proves exact closure invariance (`closure(retained_imports) == closure(original_imports)` = `127,440` modules), while our Lean `v4.36.0` `module` fixture (`SCargoLean/Preflight/HubPruned.lean`) confirms that `public import` re-export semantics preserve transitive visibility for downstream importers.

### 3.4 Pure In-Memory Unified-Diff Round-Trip Verification

Rather than trusting diff emission blindly, `scargo-patch` (Rust) and `SCargoPatch` (Swift) reconstruct the candidate post-patch file **solely by parsing and applying the emitted unified-diff hunks (`@@ -a,b +c,d @@`) to the immutable baseline bytes in memory**, verifying byte-for-byte SHA-256 identity against the AST engine's target output (`roundtrip_verified = true` for `137/137` files).

---

## 4. Empirical Results: Verified 137-File AST Reduction Dataset

All figures in this section are dynamically rendered directly from the immutable JSON verification vaults (`transfer/patches/arc6_patch_plan_v1.json`, `transfer/bundles/arc5_preflight_bundles_v1.json`, `transfer/rehearsal/arc7_g4_g5_rehearsal_v1.json`) via our `AUD-07`-guarded pipeline (`render_figures.py`, `8/8` unit & metamorphic tests passing, zero hardcoded empirical literals).

### 4.1 Cross-Zone Mass Reduction Budget

![Figure 1 — Concrete Clean-Room AST Reduction Budget Across Qualified Zones](figures/fig1_arc6_zone_reduction_waterfall.png)

**Figure 1** and **Table 2** summarize the concrete, verified reduction across all `137` qualified target files.

| Zone | Target Scope & Mechanism | Files | Lines Before | Lines After | Lines Saved | Line Δ | Bytes Before | Bytes After | Bytes Saved | Byte Δ | AST Ops | Round-Trip |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **`Z-C2`** | `CapelliIdentities` (`≤ 160`-char layout-free `@`-collapse) | 24 | 42,855 | 23,803 | **−19,052** | −44.5% | 3,296,906 | 2,623,904 | **−673,002** | −20.4% | 2,567 | 24/24 |
| **`Z-C0`** | `FlagMeasures` unreferenced dead leaves (in-degree `0`) | 112 | 8,060 | 0 | **−8,060** | −100.0% | 468,760 | 0 | **−468,760** | −100.0% | 112 | 112/112 |
| **`Z-C4`** | `EveryCharacterOfLiteratureOfVWin` transitive import drop | 1 | 5,950 | 896 | **−5,054** | −84.9% | 614,479 | 105,761 | **−508,718** | −82.8% | 5,054 | 1/1 |
| **Total** | **Combined Qualified Clean-Room Portfolio** | **137** | **56,865** | **24,699** | **−32,166** | **−56.6%** | **4,380,145** | **2,729,665** | **−1,650,480** | **−37.7%** | **7,733** | **137/137** |

Three structural findings stand out immediately:

- **Balanced three-way byte contribution**: Even though `Z-C2` delivers `59.2%` of total line savings (`−19,052` lines), raw byte savings split remarkably evenly across all three mechanisms—**40.8% (`−673.0 KB`) from `Z-C2`**, **30.8% (`−508.7 KB`) from the single `Z-C4` merge-hub file**, and **28.4% (`−468.8 KB`) from `Z-C0` dead leaves**.
- **Single-file leverage in `Z-C4`**: Dropping `5,054` redundant transitive imports in a single file eliminates **84.9% of its lines** and **82.8% of its raw source bytes (`−508.7 KB`)** while preserving its exact `127,440`-module import closure.
- **Zero collateral edits**: All `137` files belong strictly to non-Zone-A targets (`0` Zone A touches; `0` high-impact shared-interface signature changes).

### 4.2 Per-File `Z-C2` Pareto Concentration & Formatting Envelope

![Figure 2 — Z-C2 CapelliIdentities Per-File Pareto Yield & Layout-Safety Guardrails](figures/fig2_z2_capelli_pareto_and_wrap.png)

**Figure 2** breaks down the top-12 highest-yield modules within `Z-C2` (`SHARD-ZC2-01` and `SHARD-ZC2-02`), which alone account for **88.8% of `Z-C2` line savings** (`−16,914` of `−19,052` lines):

- **`CovariantDegrees.lean`** (`SHARD-ZC2-01`) achieves the single largest file reduction (**`6,102 → 2,912` lines, `−3,190` lines / `−52.3%`**), followed by **`MemOfClosed.lean`** (`4,231 → 1,899`, `−2,332` / `−55.1%`) and **`MulMemIntA.lean`** (`4,936 → 2,677`, `−2,259` / `−45.8%`).
- Every one of the `24` files satisfies **100% whitespace-tokenized stream identity (`tok(before) == tok(after)`)**, with **`1,179` layout-bearing spans conservatively skipped** and **`max_line_after = 280`** matching the untouched baseline's maximum line width (`≤ 280`).
- Grouping the `8` largest `Z-C2` modules into `SHARD-ZC2-01` concentrates **`−12,141` lines (`−443.2 KB`)** into a single `8`-root, `12`-module-closure CI pilot batch.

### 4.3 Cross-Language Determinism & Read-Only Apply Audit

Independent execution verified both deterministic cross-language reproducibility and real git compatibility:

- **Rust ↔ Swift Patch Digest Identity**: Both `scargo-patch` (Rust `1.100.0`) and `SCargoPatch` (Swift `6.4.3`) independently produce the identical canonical verification digest `patch_digest_sha256 = 07bd85c348946a5c2f67aa646cc58a80d9d54eb5cd03b5f2ad4e0305238dfdaa` ($\Delta_{\text{parity}} = 0$).
- **Read-Only `git apply --check`**: Materializing all `137` patches to a temporary out-of-repo scratch directory and executing `git -C Riemannian apply --check` passed **137/137** cleanly with **0 dirty files** in `Riemannian`.

---

## 5. Upstream CI Discovery & G4–G5 Airlock Rehearsal Architecture

### 5.1 Upstream `quick-check.py:80` Deletion-Deferral Discovery

During Arc 5, shard routing relied on the high-level budget documented in `scripts/QUICK-CHECKS.md` (`≤ 8` changed roots and `≤ 2,000` project closure modules). In Arc 7, direct read-only inspection of the upstream controller `scripts/quick-check.py` uncovered a stricter runtime guard on **line 80**:

```python
for name in changed:
    if not name.startswith('src/') or not (candidate/name).is_file():
        raise ValueError('deleted/unsafe source requires full build')
```

Furthermore, `scripts/QUICK-CHECKS.md:7` explicitly stipulates that `quick-check` (`scope = "changed-modules-only"`, `full_build = false`) is solely a fast G4 changed-module diagnostic and **cannot** attest full G5 release readiness.

![Figure 3 — Upstream quick-check.py Routing Envelope & G4–G5 Airlock Rehearsal Gate](figures/fig3_up07_dual_route_and_g4_g5_gate.png)

As **Figure 3 (Panel A)** illustrates on a $\log_{10}$ closure scale, this discovery sharply refines upstream pilot scheduling across all `18` Arc 6 shards:

- **3 Quick-Check Eligible Shards (`SHARD-ZC2-01..03`)**: All `24` `CapelliIdentities` patches are in-place source edits (`is_file() == true`) with `8` roots per shard and tiny closure cones (`12`, `8`, and `10` modules respectively—more than two orders of magnitude below the `2,000`-module cap). Together they reclaim **`−19,052` lines (`−673.0 KB`)** and can enter the fast `quick-check` small-runner queue immediately upon pilot authorization.
- **14 Deletion-Deferred Shards (`SHARD-ZC0-01..14`)**: Although every `Z-C0` shard sits strictly beneath the `2,000`-module cap (`293–1,922` modules), `quick-check.py:80` deterministically defers all file deletions to the full `rh-build` sandbox pool (`ci-build.py`).
- **1 Closure-Cone-Deferred Shard (`SHARD-ZC4-01`)**: `EveryCharacterOfLiteratureOfVWin.lean` sits at `1` changed root but carries a `127,440`-module project closure cone (`63.7×` the `2,000`-module small-runner cap), requiring the full `ci-build.py` runner.

### 5.2 Exact G4–G5 Receipt Contracts (`RG-1`..`RG-6`)

Arc 7's rehearsal harness (`scargo-rehearsal` in Rust, `SCargoRehearsal` in Swift, and `SCargoLean.AirlockRehearsal` in Lean `v4.36.0`) binds exact live cryptographic pins from the untouched baseline (`51d9b1a280`) and enforces **six fail-closed guards**:

| Guard | Enforced Invariant | Exact Upstream Binding |
|---|---|---|
| **`RG-1`** | Zone A SHA-256 locks + `UP-08` zero verbatim proof copy + `target_repo_mutation_allowed == false` | `lakefile.toml`, `lake-manifest.json`, `comparator.json`, `export-targets.txt`, `lean-toolchain` (5 exact SHA-256 pins) |
| **`RG-2`** | `quick-check.py:80` deletion deferral + G4 diagnostic envelope | `scope == "changed-modules-only"`, `full_build == false`, `1 ≤ targets ≤ 8`, `ancestor_modules ≤ 2000`, `has_deleted_files == false`, `status == "changed_roots_pass"` |
| **`RG-3`** | Full `ci-build.py` G4 sandbox `receipt.json` contract | `schema == 1`, `toolchain == "leanprover/lean4:v4.36.0"`, pinned `lakefile_sha256` & `manifest_sha256`, `build_exit_code == 0`, exact `ci-build.py:959` `input_fingerprint` SHA-256 |
| **`RG-4`** | G5 Dual-Kernel Comparator & Classical Axiom Gate | `challenge_module == "Challenge"`, `solution_module == "Main"`, exact `5` headline theorems (`riemannHypothesis`, `riemannZeta_eq_zero_re`, `LFunction_ne_zero_of_half_lt_re`, `LFunction_eq_zero_re`, `LFunction_eq_zero_re_of_isPrimitive`), axioms `⊆ {propext, Quot.sound, Classical.choice}`, `lean_kernel == 0`, `leanchecker_paranoid == 0`, `nanoda_bin == 0`, pinned `challenge_export_sha256` |
| **`RG-5`** | Arc 6 dataset binding + `PRIN-06` anti-theater honesty | Exact binding to `137` files / `−32,166` lines / `−1,650,480` bytes AND `rehearsal_mode == true && remote_ci_attestation == false` |
| **`RG-6`** | Adversarial negative-control suite | All **8/8** poisoned G4–G5 receipt fixtures (`NEG-R1`..`NEG-R8`) must fail closed |

In addition to offline rehearsal (`scargo-rehearsal verify`), the Rust CLI exposes `scargo-rehearsal ingest --root . --quick-check <result.json>` and `--ci-build <receipt.json> --comparator <comp.json>`, allowing direct ingestion and verification of genuine remote CI artifacts the moment a future flight-article PR executes on `Riemannian`.

### 5.3 Eight Adversarial Negative Controls (`NEG-R1`..`NEG-R8`) & Lean Kernel Soundness Theorems

To guarantee that no gate passes by accident, all three compartments execute **eight explicit negative controls**:

1. **`NEG-R1` (Quick-Check Promoted to G5)**: Attempts to satisfy G5 with `full_build = false` → **REJECTED** (Lean theorem `quick_check_cannot_attest_g5`).
2. **`NEG-R2` (Deleted File Routed to Quick-Check)**: Sets `has_deleted_files = true` on a small-runner shard → **REJECTED** (Lean theorem `quick_check_rejects_deleted_files`).
3. **`NEG-R3` (Forbidden Axiom Injection)**: Injects `sorryAx` or `Lean.ofReduceBool` into theorem axioms → **REJECTED** (Lean theorem `forbidden_axiom_rejects_g5`).
4. **`NEG-R4` (External Kernel Failure)**: Sets `nanoda_exit = 1` despite `lean_kernel_exit = 0` → **REJECTED** (Lean theorem `nanoda_failure_rejects_g5`).
5. **`NEG-R5` (Zone A Pin Drift)**: Alters `lake-manifest.json` SHA-256 → **REJECTED** (Lean theorem `zone_a_pin_drift_rejects_g5`).
6. **`NEG-R6` (Missing Headline Theorem)**: Drops 1 of the 5 `Challenge.lean` theorems → **REJECTED**.
7. **`NEG-R7` (Stale `base_head` Re-Qualification Trigger)**: Supplies a mismatched upstream baseline commit SHA → **REJECTED**.
8. **`NEG-R8` (Rehearsal Spoofing Remote Attestation)**: Sets `rehearsal_mode = true` alongside `remote_ci_attestation = true` → **REJECTED** (Lean theorem `rehearsal_cannot_spoof_remote_g5`).

Finally, `SCargoLean.AirlockRehearsal.arc7_smoothly_contains_all_prior_rungs` proves inside the Lean `v4.36.0` kernel that every passing Arc 7 rehearsal receipt strictly implies passing Arc 6, Arc 5, Arc 4, Rung 3, Rung 2, and Rung 1 receipts ($\Delta_{\text{logic}} = 0$).

---

## 6. Limitations, Flight-Article Pilot Readiness, Arc 8 Expansion & Live Wave 1 Execution

1. **G4 Live Execution Achieved; Full G5 Release Remains Distinct (`PRIN-06`)**: While Arcs 4–8 operated strictly offline (`rehearsal_mode = true`), **Arc 9 (`v1.2`, Section 6.5)** executes **six live remote GitHub Actions G4 builds (`PR #1`–`#6`)** on `Ergentics1/Riemannian` off frozen `main` (`51d9b1a280`). Every live receipt remains strictly scoped to `"changed-modules-only"` (`full_build = false`, `full_g5_attested = false`); full-proof G5 release attestation (`Main` + `leanchecker-paranoid` + `nanoda_bin`) still requires full `ci-build.py` sandbox execution upon rollup.
2. **Progression from Opening 137-File Tranche to Hardened 5-Zone Adaptive Portfolio**: The `137` files qualified in Arc 6 (`−32,166` lines / `−1.65 MB`) represent the highest-confidence opening tranche. Section 6.4 below documents **Arc 8's cluster-atomic expansion** across all five disjoint zones (`1,080` files, `−55,197` lines / `−3.96 MB`), demonstrating deterministic clean-room patch synthesis into `Z-C1A`, `Z-C3`, expanded `Z-C2`, and `361` `Z-C4` hubs with strict monotonic containment (`Arc 6 ⊂ Arc 8`).
3. **Wave 1 Flight-Article Execution & Frozen-Main Rollup Protocol**: Section 6.5 records the complete Wave 1 live crossing across **`28/28` `Z-C2` files (`PR #1`–`#4`), `8` `Z-C1A` wrappers (`PR #5`), and `8` atomic `Z-C3` cluster files (`PR #6`)**, all kept **OPEN** off frozen `51d9b1a280` for human rollup decision.

### 6.4 v1.1 Addendum — Arc 8 Adaptive 5-Zone Synthesis & Cluster-Atomic Bin-Packing

Following v1.0 (`SCargo v0.9.0`), **Arc 8 (`SCargo v0.10.0`, hardened in `v0.11.0`)** expanded clean-room AST patch synthesis and Lean `v4.36.0` `module` pre-flight proofs across all five Zone C categories while preserving **100.0% containment** of all `137/137` Arc 6 files (`transfer/patches/arc8_adaptive_synth_plan_v1.json`). Pre-flight diff auditing prior to live `Z-C3` crossing hardened `scargo-synth`, `SCargoSynth`, and `SCargoLean.AdaptiveSynth` with **indivisible cluster-atomic `Z-C3` bin-packing** (`SG-5` + `NEG-S9`, `0/19` split clusters) and **same-namespace direct reuse** (`17` of `19` clusters delete duplicates directly rather than redeclaring colliding `private abbrev` names).

![Figure 4 — Arc 8 Full 5-Zone Adaptive Synthesis Portfolio & Min-Closure-Union Bin-Packing](figures/fig4_arc8_adaptive_sharding_and_5zone_portfolio.png)

**Figure 4** and **Table 3** summarize the hardened Arc 8 portfolio (**1,080 files**, **29,408 AST ops**, **1,080/1,080** pure in-memory hunk round-trip PASS, **1,080/1,080** read-only `git apply --check` PASS):

| Zone | Target Scope & Mechanism | Files | Lines Before | Lines After | Saved Lines | Line Δ | Saved Bytes | Byte Δ | Quick-Check Shards (Files) | Full-Build Shards (Files) |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| **`Z-C4`** | Multi-hub transitive import drop (`Literature` + `ThirdPlaceSeries` + `IntegralStructures`) | 361 | 42,970 | 18,427 | **−24,543** | −57.1% | **−2,439,797** (−2.44 MB) | −59.1% | 0 (0) | 23 (361) |
| **`Z-C2`** | Expanded `CapelliIdentities` `≤160`-char layout-free `@`-collapse | 28 | 43,013 | 23,942 | **−19,071** | −44.3% | **−673,530** (−673.5 KB) | −20.4% | 4 (28) | 0 (0) |
| **`Z-C0`** | `FlagMeasures` unreferenced dead leaves (in-degree `0`) | 112 | 8,060 | 0 | **−8,060** | −100.0% | **−468,760** (−468.8 KB) | −100.0% | 0 (0) | 7 (112) |
| **`Z-C1A`** | Dual-mode wrappers (`239` Mode `A1` strict alias + `299` Mode `A2` tight theorem) | 538 | 7,795 | 4,692 | **−3,103** | −39.8% | **−351,346** (−351.3 KB) | −47.7% | 59 (455) | 6 (83) |
| **`Z-C3`** | Indivisible acyclic private-lemma deduplication (`19` clusters, same-NS reuse + cross-NS `abbrev`) | 41 | 5,098 | 4,678 | **−420** | −8.2% | **−23,002** (−23.0 KB) | −7.2% | 3 (21) | 2 (20) |
| **Total** | **Combined Arc 8 Five-Zone Portfolio (`Arc 6 ⊂ Arc 8`)** | **1,080** | **106,936** | **51,739** | **−55,197** | **−51.6%** | **−3,956,435** (**−3.96 MB**) | **−44.2%** | **66 (504)** | **38 (576)** |

Four technical advances distinguish hardened Arc 8:

1. **Lean `v4.36.0` `module` Wrapper & Dual-Mode `Z-C3` Proofs**: Testing directly on local Lean `v4.36.0` confirmed that `abbrev _root_.X := @_root_.Target` (`WrapperAliasStrict.lean`) preserves implicit `{α}` / instance `[Inst]` / universe `.{u}` binder plicity by `rfl`, while `PrivateDedupe.lean` proves both same-namespace direct reuse (`sameNamespaceDirectReuse`) and cross-namespace `private abbrev := @_root_...` (`crossNsImplicitCall`, `crossNsExplicitAtCall`) agree definitionally (`rfl`) under `leanchecker`.
2. **Cluster-Atomic Min-Closure-Union Bin-Packing (`SG-5` + `SG-6`)**: Under upstream `scripts/quick-check.py:80` (`≤ 8` roots, `≤ 2,000` closure union, `0` deletions) plus cluster-atomicity (`0` split `Z-C3` clusters), naive alphabetical 8-file chunking qualifies only **`404` files (`51` shards)**. Indivisible cluster-atomic Min-Closure-Union bin-packing unlocks **`504` files (`66` shards, `+100` files / `+24.8%` lift)** across `Z-C1A` (`455` files, `≤ 1,979` closure), `Z-C2` (`28` files, `≤ 10` closure), and `Z-C3` (`21` files / `10` complete atomic clusters, `≤ 1,802` closure).
3. **Cross-Language Parity & `9/9` Adversarial Controls (`NEG-S1`..`NEG-S9`)**: Rust `scargo-synth` and Swift `SCargoSynth` independently verify `SG-1`..`SG-7` and all **`9/9`** negative controls (including `NEG-S9` split `Z-C3` cluster rejection), yielding byte-identical digest `synth_digest_sha256 = 9be93085a36bdba775f2afa9a29af9108075dcf18f2e3e6ad5619cd5924cd7ec` ($\Delta_{\text{parity}} = 0$).
4. **Offline Zero-CDN Interactive Reader (`index.html`)**: Paper 002 ships with a single-file, zero-CDN, dark/light-adaptive interactive reader ([`index.html`](index.html)) validated by our expanded **`12`-test** `AUD-07` suite (`test_render_figures.py`).

### 6.5 v1.2 Addendum — Arc 9 Live Remote Lean `v4.36.0` G4 Wave 1 Execution & Multi-Zone Verification

In **Arc 9 (`SCargo v0.11.0`)**, we transitioned from clean-room rehearsal to **live remote Lean `v4.36.0` + independent `leanchecker` execution** on `Ergentics1/Riemannian` via **six parallel flight-article PRs (`#1`–`#6`)** branched strictly off frozen `main` (`51d9b1a28026d458aef9c9af3df8b083276e3d2d`, repository variable `RH_CI_MANUAL_ONLY=true`, read-only hosted workflow `.github/workflows/scargo-quick-check.yml`). Every PR passed **on its very first CI launch (`6/6 PASS`, `0` retries)**, and every verbatim `SCARGO_G4_RECEIPT` was fetched directly via the GitHub Check-Run Annotations API, verified by `scargo-rehearsal ingest --quick-check`, confirmed fail-closed against G5 spoofing (`--comparator --require-remote-attestation` rejected `6/6`), and aggregated into [`transfer/receipts/pilot_wave1_ledger_v1.json`](../../../transfer/receipts/pilot_wave1_ledger_v1.json).

![Figure 5 — Arc 9 Live Remote Lean v4.36.0 G4 Wave 1 Telemetry & Multi-Zone Verification](figures/fig5_arc9_live_remote_lean436_g4_wave1.png)

**Figure 5** and **Table 4** present the exact live remote Lean `v4.36.0` empirical measurements across all three active Wave 1 zones (`44` verified root modules, **`−19,150` lines / `−680,141` bytes (`−680.1 KB`)**):

| Pilot | PR (State) | Shard ID | Zone | Roots | Closure | Verified Delta | Remote `lake build` | Independent `leanchecker` | G2+G4 Downstream Probe | GitHub Run ID |
|---|---|---|---|---:|---:|---|---:|---:|---|---:|
| **PILOT-01** | `#1` (OPEN) | `SHARD-ZC2-01` | `Z-C2` | 8 | 12 | `−12,141` L / `−443,176` B | `38.63s` | `61.77s` | `tok=id` (`Z-C2`) | `45455562131` |
| **PILOT-02** | `#2` (OPEN) | `SHARD-ZC2-02` | `Z-C2` | 8 | 8 | `−5,846` L / `−194,840` B | `18.27s` | `61.67s` | `tok=id` (`Z-C2`) | `46231478348` |
| **PILOT-03** | `#3` (OPEN) | `SHARD-ZC2-03` | `Z-C2` | 8 | 10 | `−1,065` L / `−34,986` B | `20.65s` | `60.50s` | `tok=id` (`Z-C2`) | `46231481024` |
| **PILOT-04** | `#4` (OPEN) | `SHARD-ZC2-04` | `Z-C2` | 4 | 4 | `−19` L / `−528` B | `8.38s` | `15.72s` | `tok=id` (`28/28` `Z-C2` done) | `46231484109` |
| **PILOT-05** | `#5` (OPEN) | `ASHARD-ZC1A-QC-01` | `Z-C1A` | 8 | 16 | `−35` L / `−4,724` B | `17.50s` | `29.16s` | **4 importers (`48.78s`), 8 `@`-sigs PASS** | `46231487071` |
| **PILOT-06** | `#6` (OPEN) | `ASHARD-ZC3-QC-01` | `Z-C3` | 8 | 267 | `−44` L / `−1,887` B | `543.10s` | `66.78s` | **4 importers (`27.56s`), 13 `@`-sigs PASS** | `46231489384` |
| **Total** | **6 OPEN** | **Wave 1 Ledger** | **3 Zones** | **44** | **≤267** | **`−19,150` L / `−680,141` B** | **`646.53s`** | **`295.60s`** | **8 light importers (`76.34s`), 21 `@`-sigs PASS** | **6/6 PASS** |

Three empirical findings emerge directly from live remote execution:

1. **Complete `28/28` `Z-C2` Live Validation in Under `1.5` Minutes of Build Time**: Across PRs `#1`–`#4`, all `28` `CapelliIdentities` balanced-AST rewrites (`−19,071` lines / `−673.5 KB`) compiled in **`85.93s` total `lake build`** and passed **`199.66s` total `leanchecker`** with zero regressions.
2. **Live Proof of Dual-Mode `Z-C1A` (`alias` + `A2`) & Atomic `Z-C3` (Same-NS + Cross-NS) Downstream Compatibility**: PR `#5` compiled `7` Mode `A1-alias` + `1` Mode `A2-tight-theorem` wrappers (`17.50s` build / `29.16s` `leanchecker`) and passed live compilation of `4` downstream `CompanionTheory` consumers (`InfiniteProductRenormalization`, `MapMulVecEqOfTransposeMulMulEq`, `ExistsRealFlowAdelicUnits`, `CartanDecompositionGL` in `48.78s`) plus `8/8` `#check @_root_...` probes. PR `#6` compiled all `4` complete atomic `Z-C3` clusters (`267` closure modules in `543.10s` build / `66.78s` `leanchecker`), validating both same-namespace direct deletion (`CondConj`/`LtRedConj`, `DiagEq`/`TriCanon`) and cross-namespace `private abbrev` delegation (`HasQExpansion`/`HasSumHilbert`, `KummerSplitting`/`KummerReduction`), alongside `4` live downstream consumers (`LtBasis`, `UnivGr`, `ExistsLiftD`, `PrecompleteOfPowLe` in `27.56s`) and `13/13` `#check @_root_...` probes.
3. **Standalone Multi-Receipt Verification & Octuple (`8/8`) Parity ($\Delta_{\text{parity}} = 0$)**: `SCargoLean.PilotWave` (`20/20` `leanchecker`, `128/128` guards, `arc9_smoothly_contains_all_prior_rungs`), Rust `scargo-wave`, and Swift `SCargoWave` independently enforce `WG-1`..`WG-6` and `8/8` Wave 1 negative controls (`NEG-W1`..`NEG-W8`), producing exact byte-for-byte parity digest `wave_digest_sha256 = 45030e2f515a457973a03775be1df393a9d4aec3f9e93149670d3e7f39a6e4b6`.

---

## 7. Primary Bibliography & Standards

1. **Alpöge, L. (2026-11-20)**. *Remark* (`https://alpo.ge/remark.pdf`, sha256 `3fc97784b71ddd44ff8aa0a177e99622a1c61b13cfa843a0989ee4a7a0cfeb8d`) and Lean `v4.36.0` formalization (`leanprover-community/riemann-hypothesis`, baseline `51d9b1a28026d458aef9c9af3df8b083276e3d2d`).
2. **Bohr, N. (1920)**. *Über die Serienspektra der Elemente*. Zeitschrift für Physik 2(5), pp. 423–469. `doi:10.1007/BF01329978`.
3. **Buckheit, J. B., & Donoho, D. L. (1995)**. *WaveLab and Reproducible Research*. In A. Antoniadis & G. Oppenheim (eds.), *Wavelets and Statistics*, Lecture Notes in Statistics 103, Springer, pp. 55–81. `doi:10.1007/978-1-4612-2544-7_5`.
4. **Codd, E. F. (1970)**. *A Relational Model of Data for Large Shared Data Banks*. Communications of the ACM 13(6), pp. 377–387. `doi:10.1145/362384.362685`.
5. **Cooper, K. D., Harvey, T. J., & Kennedy, K. (2001)**. *A Simple, Fast Dominance Algorithm*. Software—Practice and Experience 4, pp. 1–10.
6. **Ergentics (2026)**. *Working Paper 001 (v2.1): Understanding and Compressing a Machine-Verified Proof of the Riemann Hypothesis*. `SCargo/research/papers/001-riemannian-formulary-and-reduction-architecture/paper.md`.
7. **Kahn, A. B. (1962)**. *Topological Sorting of Large Networks*. Communications of the ACM 5(11), pp. 558–562. `doi:10.1145/368996.369025`.
8. **Peng, R. D. (2011)**. *Reproducible Research in Computational Science*. Science 334(6060), pp. 1226–1227. `doi:10.1126/science.1213847`.
9. **Sandve, G. K., Nekrutenko, A., Taylor, J., & Hovig, E. (2013)**. *Ten Simple Rules for Reproducible Computational Research*. PLoS Computational Biology 9(10), e1003285. `doi:10.1371/journal.pcbi.1003285`.
10. **Wilkinson, M. D., et al. (2016)**. *The FAIR Guiding Principles for Scientific Data Management and Stewardship*. Scientific Data 3, 160018. `doi:10.1038/sdata.2016.18`.

---

## Appendix A. Clean-Room Provenance, Digests & Reproducibility Commands

### A.1 Pinned Upstream Baseline & Zone A SHA-256 Locks (`51d9b1a280`)

| File (`Ergentics1/Riemannian`) | SHA-256 Digest |
|---|---|
| `lakefile.toml` | `e12dd96eb155851de5107571dbfc959e5d9b230ead90331b4778b55b048590bb` |
| `lake-manifest.json` | `ee003c5c7a9b2b2a82a142b6633916661c07117199dd143d94d1af63910237df` |
| `comparator.json` | `8ea890e6ccda9cf3983ada343af18a41d12542036875a3936e7925ed5b1582ff` |
| `export-targets.txt` | `9eeb2e5e55be4a78f6e4983fc950dba915b45ad8aeb7a02a32341927a89e05e8` |
| `lean-toolchain` | `582a63f8f9c5128067b688778c1051cf1464c3ca9d57b9325025c051c29b774a` |
| `Challenge.lean` pinned export (`verification/NOTES.md`) | `bd484ac9886a96f26b1d9a7a59ebd45b7a70d102c015d4f31f9302bbdd6ab2b9` |

### A.2 Immutable Clean-Room & Live Wave 1 Artifacts & Cross-Language Digests

- **Arc 4 High-Mass Census**: [`data/trials/arc4_high_mass_census_v1.json`](../../../data/trials/arc4_high_mass_census_v1.json)
- **Arc 5 Pre-Flight Bundles**: [`transfer/bundles/arc5_preflight_bundles_v1.json`](../../../transfer/bundles/arc5_preflight_bundles_v1.json)
- **Arc 6 Concrete Patch Plan**: [`transfer/patches/arc6_patch_plan_v1.json`](../../../transfer/patches/arc6_patch_plan_v1.json) (`patch_digest_sha256 = 07bd85c348946a5c2f67aa646cc58a80d9d54eb5cd03b5f2ad4e0305238dfdaa`)
- **Arc 7 G4–G5 Airlock Rehearsal**: [`transfer/rehearsal/arc7_g4_g5_rehearsal_v1.json`](../../../transfer/rehearsal/arc7_g4_g5_rehearsal_v1.json) (`rehearsal_digest_sha256 = 072428c7194bcf63c8d8ed22aeebb8a4ffee1ac54743ded8c1135b99d17e16ed`)
- **Arc 8 Cluster-Atomic 5-Zone Synth Plan**: [`transfer/patches/arc8_adaptive_synth_plan_v1.json`](../../../transfer/patches/arc8_adaptive_synth_plan_v1.json) (`synth_digest_sha256 = 9be93085a36bdba775f2afa9a29af9108075dcf18f2e3e6ad5619cd5924cd7ec`)
- **Arc 9 Live Remote G4 Wave 1 Ledger**: [`transfer/receipts/pilot_wave1_ledger_v1.json`](../../../transfer/receipts/pilot_wave1_ledger_v1.json) (`wave_digest_sha256 = 45030e2f515a457973a03775be1df393a9d4aec3f9e93149670d3e7f39a6e4b6`)
- **Paper 002 Offline Interactive Reader**: [`index.html`](index.html)
- **Paper 002 Presentation Vault**: [`data/sources/paper_002_presentation_v1.json`](../../../data/sources/paper_002_presentation_v1.json)
- **Paper 002 Dynamic Figure Manifest (`5` PNGs)**: [`figures/figures_manifest.json`](figures/figures_manifest.json)
- **Standardized Cross-Era Lexicon (`v1.1.0`)**: [`data/sources/standard_vocabulary_v1.json`](../../../data/sources/standard_vocabulary_v1.json)

### A.3 Standalone Reproduction Commands

```bash
# 1. Regenerate all 5 Paper 002 figures + SHA-256 manifest (AUD-07 dynamic render)
python3 research/papers/002-clean-room-ast-reduction-and-g4-g5-rehearsal/render_figures.py \
  --patch-plan transfer/patches/arc6_patch_plan_v1.json \
  --bundles transfer/bundles/arc5_preflight_bundles_v1.json \
  --rehearsal transfer/rehearsal/arc7_g4_g5_rehearsal_v1.json \
  --synth-plan transfer/patches/arc8_adaptive_synth_plan_v1.json \
  --wave-ledger transfer/receipts/pilot_wave1_ledger_v1.json \
  --presentation data/sources/paper_002_presentation_v1.json \
  --out-dir research/papers/002-clean-room-ast-reduction-and-g4-g5-rehearsal/figures

# 2. Run all 12 Paper 002 AUD-07 adversarial, metamorphic & Wave 1 sync tests
python3 -m unittest discover -s research/papers/002-clean-room-ast-reduction-and-g4-g5-rehearsal -p "test_*.py" -v

# 3. Verify Lean v4.36.0 Arc 7, Arc 8 & Arc 9 standalone suites (20/20 leanchecker)
LEAN_ABORT_ON_PANIC=1 lake --dir compartments/lean build SCargoLean airlock_rehearsal_test adaptive_synth_test pilot_wave_test
LEAN_ABORT_ON_PANIC=1 compartments/lean/.lake/build/bin/airlock_rehearsal_test .
LEAN_ABORT_ON_PANIC=1 compartments/lean/.lake/build/bin/adaptive_synth_test .
LEAN_ABORT_ON_PANIC=1 compartments/lean/.lake/build/bin/pilot_wave_test .

# 4. Verify Rust 1.100.0 & Open-Source Swift 6.4.3 octuple parity (Delta = 0)
diff -u <(compartments/rust/target/release/scargo-rehearsal verify --root . --json) \
        <(compartments/swift/.build/release/scargo-rehearsal --root . --json)
diff -u <(compartments/rust/target/release/scargo-synth verify --root . --json) \
        <(compartments/swift/.build/release/scargo-synth --root . --json)
diff -u <(compartments/rust/target/release/scargo-wave verify --root . --json) \
        <(compartments/swift/.build/release/scargo-wave --root . --json)
```
