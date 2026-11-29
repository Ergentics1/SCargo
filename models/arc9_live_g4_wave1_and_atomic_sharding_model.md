# Arc 9 Live Remote G4 Wave 1 Multi-Receipt Verification & Cluster-Atomic Sharding Model (`models/arc9_live_g4_wave1_and_atomic_sharding_model.md`)

**Organization**: Ergentics · **Copyright**: © 2026 Ergentics, LLC (MIT License) · **Model Revision**: `v1.0`

> **Separation Rule**: This document defines the **formal engineering model** for Arc 9 (`SCargo v0.11.0`): (1) prerequisite cluster-atomic `Z-C3` bin-packing & same-namespace Lean `v4.36.0` soundness hardening, (2) automated G2+G4 downstream signature-compatibility & light-importer probing on hosted GitHub Actions runners, (3) zero-trust multi-receipt ingestion & aggregation (`WG-1`..`WG-6`, `NEG-W1`..`NEG-W8`), and (4) Correspondence containment ($\Delta_{\text{logic}} = 0$, $\Delta_{\text{parity}} = 0$) across Lean `v4.36.0`, Rust `1.100.0`, and Open-Source Swift `6.4.3`. Immutable remote CI receipts live in [`transfer/receipts/`](../transfer/receipts/).

---

## 1. Prerequisite Pre-Flight Hardening Caught Before Live `Z-C3` Crossing

Inspecting materialized Arc 8 (`v0.10.0`) diffs directly against the frozen `Ergentics1/Riemannian` baseline (`51d9b1a28026d458aef9c9af3df8b083276e3d2d`) and local Lean `v4.36.0` caught **two subtle structural invariants** before opening live `Z-C3` PR #6:

### 1.1 Indivisible Cluster-Atomic `Z-C3` Bin-Packing (`SG-5` + `NEG-S9`)
- **Defect Caught**: File-by-file Min-Closure-Union bin-packing could place a `Z-C3` host module (where `private` is stripped) in shard $A$ and a sibling delegate module (which imports the promoted host declaration) in shard $B$. If shard $B$ were submitted independently, Lean `v4.36.0` would fail with `unknown identifier` because the host declaration remained `private` on `main`.
- **Formal Fix**: Every `Z-C3` cluster $C_k = \{h_k\} \cup S_k$ is wrapped into an indivisible atomic unit `BinPackUnit` before greedy bin-packing (and naive alphabetical baseline evaluation rejects any chunk containing a split cluster).
- **Multi-Language Enforcement**:
  - **Lean `v4.36.0`** (`SCargoLean.AdaptiveSynth`): `Z3ClusterSpec.clusterAtomicInShard : Bool` + pure-kernel theorem `z3_split_cluster_rejected`.
  - **Rust `scargo-synth` & Swift `SCargoSynth`**: `SG-5` constructs a global `path → shard_id` map verifying `host_path` and every `sibling_path` map to the identical `shard_id`, plus **`NEG-S9`** (expanding Arc 8 negative controls from `8/8` to **`9/9`**).
- **Updated Arc 8 Portfolio Numbers**: `1,080` files (`100%` Arc 6 containment, `0/19` split clusters), naive quick-check drops honestly from `413` to **`404`** files (`51` shards), while cluster-atomic adaptive bin-packing achieves **`504`** files (`66` shards, **`+100` files / `+24.8%` lift**).

### 1.2 Same-Namespace Direct Reuse vs. Cross-Namespace `private abbrev` Delegation
- **Defect Caught in Local Lean `v4.36.0` Probe**: When a promoted `Z-C3` host declaration and a sibling duplicate share the **exact same fully-qualified namespace** (`o.ns_fq == host.ns_fq`, occurring in `17` of `19` clusters—e.g., `CondConj.lean` ↔ `LtRedConj.lean` at root namespace and `DiagEq.lean` ↔ `TriCanon.lean` inside `UpperTheory.V.UnitaryThreeInertia`), adding `public import <host>` already brings `host.ns_fq` directly into scope. Re-declaring `private abbrev <name> := @_root_.<host.ns_fq>` in the same namespace is rejected by Lean `v4.36.0` with:
  `error: a non-private declaration <ns_fq> has already been declared`.
- **Formal Fix**:
  - **Case A (`o.ns_fq == host.ns_fq`)**: Delete the duplicate `private` block cleanly (along with any immediately contiguous exclusive `set_option ... in` / `open ... in` / `@[...]` modifiers), relying directly on the imported public host declaration.
  - **Case B (`o.ns_fq != host.ns_fq`)**: Emit `private abbrev <decl_name> := @_root_.<host.ns_fq>`, which preserves `{...}` implicit and `[...]` typeclass instance binder plicity verbatim in Lean `v4.36.0`.
- **Lean Kernel Proof**: `SCargoLean.Preflight.PrivateDedupe` proves both `sameNamespaceDirectReuse` and `CrossNamespaceSibling.crossNsImplicitCall` / `crossNsExplicitAtCall` agree definitionally (`same_and_cross_ns_poly_defeq : rfl`) under `leanchecker`.
- **Updated Arc 8 Mass Yield**: `Z-C3` improves from `−378` lines (`−21,660` B) to **`−420` lines (`−8.2%`) / `−23,002` bytes (`−7.2%`)**, lifting total Arc 8 savings to **`−55,197` lines (`−51.6%`) / `−3,956,435` bytes (`−3.96 MB`, `−44.2%`)** (`1,080/1,080` read-only `git apply --check` PASS, `synth_digest_sha256 = 9be93085a36bdba775f2afa9a29af9108075dcf18f2e3e6ad5619cd5924cd7ec`).

---

## 2. Hosted G4 Quick-Check & Automated G2+G4 Downstream Probe Protocol

Every Wave 1 flight PR (`#1`–`#6`) runs off strictly frozen `Ergentics1/Riemannian/main` (`51d9b1a28026d458aef9c9af3df8b083276e3d2d`) with repository variable `RH_CI_MANUAL_ONLY=true` (cleanly skipping upstream self-hosted runners) and read-only `.github/workflows/scargo-quick-check.yml` (`permissions: contents: read`):

1. **Zone A & `UP-02` Pre-Flight Lock**: Verifies all `8/8` Zone A SHA-256 locks (`lakefile.toml`, `lake-manifest.json`, `comparator.json`, `export-targets.txt`, `lean-toolchain`, `src/Main.lean`, `src/Challenge.lean`, `src/Statements.lean`), enforces `scripts/quick-check.py:80` (`1 ≤ roots ≤ 8`, `0` deletions, `dependency_closure ≤ 2,000`), and scans all changed Lean files for forbidden `UP-02` constructs (`sorry`, `admit`, `native_decide`, `implemented_by`, `skipKernelTC`, `axiom`).
2. **Real Lean `v4.36.0` Compilation & Independent `leanchecker`**: Fetches Mathlib prebuilt cache (`lake exe mathlib/cache get`), compiles all changed targets (`lake build +<M>`), and runs independent kernel verification (`lake env leanchecker <M>`) on every target.
3. **Automated G2+G4 Downstream Signature-Compatibility & Light-Importer Probe (PRs #5 & #6)**:
   - Discovers direct external importers of changed modules via `git grep -l -E`, selects up to `4` lightest distinct importers with `dependency_closure ≤ 200`, and compiles them live (`lake build +<Imp>`).
   - Executes a read-only `lake env lean --stdin` script importing all changed modules and evaluating `#check @_root_.<fq_decl>` across every public top-level declaration (`theorem`, `lemma`, `def`, `abbrev`, `alias`).
4. **Zero-Trust Receipt Publication**: Emits verbatim `::notice title=SCARGO_G4_RECEIPT::<compact_json>` into the GitHub Check-Run Annotations API AND uploads `scargo-quick-check-result` artifact with GitHub-computed SHA-256 digest, enabling headless verification over `api.github.com` without broadening egress permissions.

---

## 3. Arc 9 Multi-Receipt Wave 1 Ledger Guards (`WG-1`..`WG-6`) & Negative Controls (`NEG-W1`..`NEG-W8`)

All three standalone compartments (`SCargoLean.PilotWave`, Rust `scargo-wave`, Swift `SCargoWave`) enforce six fail-closed guards over `transfer/receipts/pilot_wave1_ledger_v1.json` and all six referenced archived receipt files (`pilot_01`..`pilot_06`):

| Guard | Enforced Invariant |
|---|---|
| **`WG-1`** | Exact ledger schema (`ARC9-WAVE1-LIVE-G4-LEDGER-V1`), frozen baseline `51d9b1a280`, `main_branch_frozen = true`, `full_g5_attested = false`, `rehearsal_mode = false`, `remote_ci_attestation = true`, `UP-08` zero verbatim proof bodies across ledger + all 6 receipts |
| **`WG-2`** | Exactly `6` distinct OPEN PRs (`#1`–`#6`), exact file SHA-256 match on all 6 archived receipts, valid 40-hex `candidate_head` / 64-hex `artifact_sha256`, `status == "changed_roots_pass"`, `build_exit_code == 0`, `leanchecker_exit_code == 0`, `zone_a_verified == true`, `1 ≤ roots ≤ 8`, `closure ≤ 2,000`, `remote_workflow_run_id > 0` |
| **`WG-3`** | All 3 Wave 1 zones covered (`Z-C2`, `Z-C1A`, `Z-C3`), disjoint targets per zone, **`Z-C2` completion = `28/28` roots**, exact integer conservation of `total_verified_roots`, `total_saved_lines`, `total_saved_bytes`, `total_build_seconds_centis`, and `total_leanchecker_seconds_centis` |
| **`WG-4`** | `≥ 2` pilots (`Z-C1A` PR #5 & `Z-C3` PR #6) pass automated G2+G4 downstream light-importer build (`exit == 0`, `importers ≥ 1`) AND `@`-binder-plicity `#check` signature probe (`exit == 0`, `decls ≥ 1`) |
| **`WG-5`** | Strict `PRIN-06` anti-spoof: every receipt declares `full_build = false` and `scope = "changed-modules-only"`, ledger declares `full_g5_attested = false`, and `scargo-rehearsal ingest --comparator --require-remote-attestation` rejects all 6 receipts |
| **`WG-6`** | All **`8/8` Wave 1 adversarial negative controls (`NEG-W1`..`NEG-W8`)** fail closed: stale `base_head`, spoofed `full_build`/`full_g5_attested`, zero `run_id`, deletion in quick-check, `>2,000` closure / `>8` roots, failed `leanchecker` / downstream build, unfrozen `main` / merged PR, and receipt SHA-256 tamper |

---

## 4. Correspondence Principle Containment (`Delta_logic = 0`, `Delta_parity = 0`)

- **Lean `v4.36.0` Formal Containment**: `SCargoLean.PilotWave.arc9_smoothly_contains_all_prior_rungs` proves inside the Lean kernel (`20/20` `leanchecker` modules, `128/128` guards across `11` standalone executables) that `arc9AllPass r = true` strictly implies `arc8AllPass` through `suiteAllPass` (Rung 1) with $\Delta_{\text{logic}} = 0$.
- **Octuple (`8/8`) Rust ↔ Swift Byte-for-Byte Parity**: `scargo-wave` joins `ground`, `airlock`, `census`, `emit`, `patch`, `rehearsal`, and `synth` with exact canonical JSON output ($\Delta_{\text{parity}} = 0$), using integer centiseconds (`build_seconds_centis`, `leanchecker_seconds_centis`) to guarantee zero floating-point formatting drift across toolchains.

---

## 5. Live Empirical Wave 1 Telemetry (`Ergentics1/Riemannian` PRs #1–#6 Off Frozen `51d9b1a280`)

All six parallel flight-article PRs compiled and passed independent `leanchecker` verification on the **first run** (`6/6 PASS`, `0` retries) while keeping `Ergentics1/Riemannian/main` strictly frozen at `51d9b1a28026d458aef9c9af3df8b083276e3d2d` (`8/8` Zone A SHA-256 locks verified):

| Pilot | PR | Shard ID | Zone | Roots | Closure | Delta (Lines / Bytes) | `lake build` | `leanchecker` | G2+G4 Downstream Probe | GitHub Run ID |
|---|---:|---|---|---:|---:|---|---:|---:|---|---:|
| **PILOT-01** | `#1` | `SHARD-ZC2-01` | `Z-C2` | 8 | 12 | `−12,141` L / `−443,176` B | `38.63s` | `61.77s` | `tok=id` (`Z-C2`) | `45455562131` |
| **PILOT-02** | `#2` | `SHARD-ZC2-02` | `Z-C2` | 8 | 8 | `−5,846` L / `−194,840` B | `18.27s` | `61.67s` | `tok=id` (`Z-C2`) | `46231478348` |
| **PILOT-03** | `#3` | `SHARD-ZC2-03` | `Z-C2` | 8 | 10 | `−1,065` L / `−34,986` B | `20.65s` | `60.50s` | `tok=id` (`Z-C2`) | `46231481024` |
| **PILOT-04** | `#4` | `SHARD-ZC2-04` | `Z-C2` | 4 | 4 | `−19` L / `−528` B | `8.38s` | `15.72s` | `tok=id` (`28/28` `Z-C2` done) | `46231484109` |
| **PILOT-05** | `#5` | `ASHARD-ZC1A-QC-01` | `Z-C1A` | 8 | 16 | `−35` L / `−4,724` B | `17.50s` | `29.16s` | **4 importers (`48.78s`), 8 `@`-sigs PASS** | `46231487071` |
| **PILOT-06** | `#6` | `ASHARD-ZC3-QC-01` | `Z-C3` | 8 | 267 | `−44` L / `−1,887` B | `543.10s` | `66.78s` | **4 importers (`27.56s`), 13 `@`-sigs PASS** | `46231489384` |
| **Total** | **6 OPEN** | **Wave 1 Ledger** | **3 Zones** | **44** | **≤267** | **`−19,150` L / `−680,141` B** | **`646.53s`** | **`295.60s`** | **8 light importers (`76.34s`), 21 `@`-sigs PASS** | **6/6 PASS** |

- **Aggregated Ledger**: [`transfer/receipts/pilot_wave1_ledger_v1.json`](../transfer/receipts/pilot_wave1_ledger_v1.json) (`input_digests_sha256 = faf203e5011a5526e4957edf9cb52eecef55238f67bee46507b8aed41c48d013`)
- **Cross-Language Parity Receipt (`scargo-wave`, Rust ↔ Swift $\Delta = 0$)**: `wave_digest_sha256 = 45030e2f515a457973a03775be1df393a9d4aec3f9e93149670d3e7f39a6e4b6`
- **`PRIN-06` Anti-Spoof Verification**: All 6 archived receipts passed `scargo-rehearsal ingest --quick-check` (exit `0`) and were strictly rejected by `scargo-rehearsal ingest --comparator --require-remote-attestation` (exit `1`), proving that live G4 changed-module diagnostics cannot falsely attest full G5 `Main` + `nanoda_bin` release equivalence.
