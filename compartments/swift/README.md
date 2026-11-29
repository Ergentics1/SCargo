# Swift 6.4 / Open-Source Swift Compartment (`compartments/swift`)

**Organization**: Ergentics · **Copyright**: © 2026 Ergentics, LLC (MIT License)

This compartment targets **Open-Source Swift `6.4.3`** (`swift-tools-version: 6.4`, Swift 6 strict concurrency / `Sendable` language mode, `.treatAllWarnings(as: .error)`) and maintains:
- **`SCargoModel`** & **`scargo-audit`**: Strongly-typed `Codable`/`Sendable` schemas, `ClockMonotonicityGuard` (`OBS-01`), and ICD/baseline/trace auditing (`SCargoModelTests`).
- **`RiemLattice`** & **`scargo-riem-lattice`**: Standalone Import-Style Riemann Lattice machine layer with exact $\mathbb{Z}/\mathbb{Q}$ (`ExactInt`/`ExactRat`) Faddeev–LeVerrier, 24×24 Bass–Ihara determinant & functional equation, Möbius prime-cycle enumerator, $N$-TET Correspondence-Principle sweep, and 8 atomic fail-closed `CompartmentGuardVerdict`s verified against `data/sources/riemann_lattice_graph_rh_v1.json` (`RiemLatticeTests`).
- **`SchwartzZippel`** & **`scargo-schwartz-zippel`**: Standalone coupled `PIT-SZ × PLR` cyclotomic torus engine (`F_p` for $p \equiv 1 \pmod{12}$), bilinear `P, L, R` involutions, dihedral holonomy (`rho_k`), 72-edge Hashimoto non-backtracking vs. SRW mixing, length-6 homology cycle sieving, low-entropy Ramanujan walk PIT, `G_PLR` Edmonds & Bass–Ihara PIT bridge, and 9 atomic fail-closed guards (`SchwartzZippelTests`).
- **`SCargoSweep`** & **`scargo-sweep`**: Standalone Rung 1 13-witness Proof-Carrying SWE-sweep (pure-Swift SHA-256), D/R/P/Seam blind-spot guards (Neumaier/Higham FP, Cholesky SPD, positive `isFinite`, conservation caps, Massart–DKW Calibration-PIT, Clopper–Pearson coverage, CRPS/Brier, OOD, typed `P -> D` admission, bit-exact `D -> P` replay), 21-poison + 5-clean out-of-tree fixture qualifier (`PRIN-06`), and Stratified `RCT-R1` engine (`SCargoSweepTests`).
- **`SCargoGround`** & **`scargo-ground`**: Standalone Rung 2 shared ground codec (canonical JSON encode/decode, Kahn cycle check, exact fixed-point dominators + cut oracle, AST wrapper classifier), deterministic 1-edge-minimal QuickCheck shrinker, `MR-1`..`MR-3` metamorphic invariance suite, and seeded 384-case differential parity harness matching Rust SHA-256 byte-for-byte (`SCargoGroundTests`).
- **`SCargoAirlock`** & **`scargo-airlock`**: Standalone Rung 3 reconciled proof-reduction & clean-room ICD airlock verifier (`AG-1`..`AG-5`, exact baseline/trace conservation, Pareto mass ratios $\rho_i$, deterministic `UP-07` $\le 8$-root batch schedules, RCT-001 Vargha–Delaney $\hat{A}_{12}$, synthetic clean-room transforms, and 7 adversarial airlock controls matching Rust SHA-256 byte-for-byte; `SCargoAirlockTests`).
- **`SCargoCensus`** & **`scargo-census`**: Standalone Arc 4 high-mass zone census (`Z-C2`/`Z-C3`/`Z-C4`) & `UP-08` lexical provenance verifier (`HG-1`..`HG-5`, deterministic Pareto yield ranking, and 6 adversarial negative controls matching Rust SHA-256 byte-for-byte; `SCargoCensusTests`).
- **`SCargoEmit`** & **`scargo-emit`**: Standalone Arc 5 clean-room dual-route `UP-07` pre-flight bundle verifier & synthetic deterministic diff emitter (`EG-1`..`EG-6`, 24 shards + 4 full bundles across `Z-C0`/`Z-C1A`/`Z-C2`/`Z-C4`, 4 synthetic transform rewriters, Lean 4.36 `module` pre-flight check, and 6 adversarial negative controls matching Rust SHA-256 byte-for-byte; `SCargoEmitTests`).
- **`SCargoPatch`** & **`scargo-patch`**: Standalone Arc 6 AST-aware patch plan verifier & pure in-memory unified-diff round-trip engine (`PG-1`..`PG-6`, exact `137`-file bijection across `Z-C0`/`Z-C2`/`Z-C4`, `<= 160`-char layout-free `Z-C2` balanced-AST collapse, `0`-free-variable closed-subtree `abbrev` CSE, `Z-C4` transitive import-closure pruning, and 7 adversarial negative controls matching Rust SHA-256 byte-for-byte; `SCargoPatchTests`).
- **`SCargoRehearsal`** & **`scargo-rehearsal`**: Standalone Arc 7 G4–G5 CI receipt ingestor & airlock rehearsal verifier (`RG-1`..`RG-6`, 5 live Zone A SHA-256 pins, upstream `quick-check.py:80` deletion deferral across 18 Arc 6 shards, `ci-build.py` `input_fingerprint` check, 5-theorem G5 comparator & 3-axiom gate, `PRIN-06` anti-theater honesty, and 8 adversarial negative controls matching Rust SHA-256 byte-for-byte; `SCargoRehearsalTests`).
- **`SCargoSynth`** & **`scargo-synth`**: Standalone Arc 8 adaptive 5-zone AST synthesis & cluster-atomic Min-Closure-Union bin-packing verifier (`SG-1`..`SG-7`, exact `1,080`-file / `−55,197`-line / `−3,956,435`-byte verification across `Z-C0`/`Z-C1A`/`Z-C2`/`Z-C3`/`Z-C4`, `19` indivisible acyclic `Z-C3` clusters, adaptive `quick-check` lift `404 → 504` files (`+100`), and `9/9` adversarial negative controls including `NEG-S9` split-cluster rejection matching Rust SHA-256 byte-for-byte; `SCargoSynthTests`).
- **`SCargoWave`** & **`scargo-wave`**: Standalone Arc 9 live remote G4 Wave 1 multi-receipt ledger verifier (`WG-1`..`WG-6`, cryptographic verification of all 6 archived remote GitHub Actions receipts across `Z-C2`/`Z-C1A`/`Z-C3`, `28/28` `Z-C2` live completion, G2+G4 downstream signature & light-importer probe verification, `PRIN-06` anti-spoof locking `full_g5_attested = false`, and `8/8` Wave 1 negative controls matching Rust SHA-256 byte-for-byte — octuple `8/8` parity; `SCargoWaveTests`).

## Standalone Verification Commands (Guarded Default `swiftbuild`, 0 Warnings)

```bash
python3 compartments/swift/scripts/swift_guarded_build.py --check-zero-warnings -- test --package-path compartments/swift
python3 compartments/swift/scripts/swift_guarded_build.py --check-zero-warnings -- build -c release --package-path compartments/swift
compartments/swift/.build/release/scargo-riem-lattice \
  --vault data/sources/riemann_lattice_graph_rh_v1.json
compartments/swift/.build/release/scargo-schwartz-zippel \
  --sz-vault data/sources/schwartz_zippel_research_v1.json \
  --rl-vault data/sources/riemann_lattice_graph_rh_v1.json
compartments/swift/.build/release/scargo-sweep all --root .
compartments/swift/.build/release/scargo-ground --root .
compartments/swift/.build/release/scargo-airlock --root .
compartments/swift/.build/release/scargo-census --root .
compartments/swift/.build/release/scargo-emit --root .
compartments/swift/.build/release/scargo-patch --root .
compartments/swift/.build/release/scargo-rehearsal --root .
compartments/swift/.build/release/scargo-synth --root .
compartments/swift/.build/release/scargo-wave --root .
```
