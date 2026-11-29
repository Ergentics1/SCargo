-- Copyright (c) 2026 Ergentics, LLC
-- Licensed under the MIT License. See LICENSE in the project root.

import SCargoLean.AdaptiveSynth

/-!
# SCargoLean.PilotWave (Arc 9 Live Remote G4 Wave 1 Ledger & Correspondence Proofs)

Pure-kernel Lean `v4.36.0` formalization of Arc 9 multi-receipt live remote G4
verification (`WG-1`..`WG-6`, `NEG-W1`..`NEG-W8`) across Wave 1 PRs (`Z-C2`, `Z-C1A`,
`Z-C3`) off frozen baseline `51d9b1a280`, enforcing `PRIN-06` anti-spoof
(`full_build = false`, `full_g5_attested = false`), downstream G2+G4 signature
probes, and smooth Correspondence containment over Arc 8..Rung 1 (`delta_logic = 0`).
Zero `sorry`, zero `native_decide`, zero external dependencies.
-/

namespace SCargoLean.PilotWave

open SCargoLean
open SCargoLean.SweepWitness
open SCargoLean.GroundCodec
open SCargoLean.TransferAirlock
open SCargoLean.HighMassCensus
open SCargoLean.PreflightHarness
open SCargoLean.PatchVerifier
open SCargoLean.AirlockRehearsal
open SCargoLean.AdaptiveSynth

/-- Individual live remote G4 changed-module pilot receipt contract. -/
structure PilotG4Receipt where
  roots : Nat
  closureSize : Nat
  hasDeletions : Bool
  zoneAVerified : Bool
  basePinned : Bool
  buildExit : Nat
  leancheckerExit : Nat
  fullBuild : Bool
  remoteRunId : Nat
  prOpen : Bool
  downstreamProbeEnabled : Bool
  downstreamExit : Nat
  signatureProbeExit : Nat
  savedLines : Nat
  deriving Repr, DecidableEq

/-- Fail-closed admission predicate for a single genuine remote G4 quick-check receipt. -/
def pilotG4Pass (p : PilotG4Receipt) : Bool :=
  binQuickCheckAdmissible p.roots p.closureSize p.hasDeletions &&
  p.zoneAVerified &&
  p.basePinned &&
  decide (p.buildExit = 0) &&
  decide (p.leancheckerExit = 0) &&
  !p.fullBuild &&
  decide (0 < p.remoteRunId) &&
  p.prOpen &&
  (!p.downstreamProbeEnabled || (decide (p.downstreamExit = 0) && decide (p.signatureProbeExit = 0))) &&
  decide (0 < p.savedLines)

theorem pilot_rejects_stale_base (p : PilotG4Receipt) (h : p.basePinned = false) :
    pilotG4Pass p = false := by
  simp [pilotG4Pass, h]

theorem pilot_rejects_spoofed_full_build (p : PilotG4Receipt) (h : p.fullBuild = true) :
    pilotG4Pass p = false := by
  simp [pilotG4Pass, h]

theorem pilot_rejects_zero_run_id (p : PilotG4Receipt) (h : p.remoteRunId = 0) :
    pilotG4Pass p = false := by
  simp [pilotG4Pass, h]

theorem pilot_rejects_deletions (p : PilotG4Receipt) (h : p.hasDeletions = true) :
    pilotG4Pass p = false := by
  simp [pilotG4Pass, h, bin_rejects_deletions]

theorem pilot_rejects_over_budget_closure (p : PilotG4Receipt) (h : 2000 < p.closureSize) :
    pilotG4Pass p = false := by
  simp [pilotG4Pass, bin_rejects_over_2000_closure p.roots p.closureSize p.hasDeletions h]

theorem pilot_rejects_failed_leanchecker (p : PilotG4Receipt) (h : p.leancheckerExit ≠ 0) :
    pilotG4Pass p = false := by
  simp [pilotG4Pass, h]

theorem pilot_rejects_failed_downstream_probe (p : PilotG4Receipt)
    (he : p.downstreamProbeEnabled = true) (hd : p.downstreamExit ≠ 0) :
    pilotG4Pass p = false := by
  simp [pilotG4Pass, he, hd]

theorem pilot_rejects_merged_pr (p : PilotG4Receipt) (h : p.prOpen = false) :
    pilotG4Pass p = false := by
  simp [pilotG4Pass, h]

/-- Arc 9 Multi-Receipt Wave 1 Ledger Receipt embedding Arc 8 (and transitively Arc 7..Rung 1). -/
structure Arc9WaveReceipt where
  arc8 : Arc8SynthReceipt
  mainBranchFrozen : Bool
  fullG5NotClaimed : Bool
  allSixPilotsPass : Bool
  allThreeZonesCovered : Bool
  zc2Completed28 : Bool
  downstreamProbesPassed : Bool
  ledgerConserved : Bool
  negativeControlsRejected : Nat
  requiredNegativeControls : Nat
  deriving Repr, DecidableEq

def arc9AllPass (r : Arc9WaveReceipt) : Bool :=
  arc8AllPass r.arc8 &&
  r.mainBranchFrozen &&
  r.fullG5NotClaimed &&
  r.allSixPilotsPass &&
  r.allThreeZonesCovered &&
  r.zc2Completed28 &&
  r.downstreamProbesPassed &&
  r.ledgerConserved &&
  decide (r.negativeControlsRejected ≥ r.requiredNegativeControls)

/-- Correspondence Principle (Rung 1 -> ... -> Arc 8 -> Arc 9): smooth containment (`delta_logic = 0`). -/
theorem arc9_smoothly_contains_all_prior_rungs (r : Arc9WaveReceipt)
    (h : arc9AllPass r = true) :
    arc8AllPass r.arc8 = true ∧
    arc7AllPass r.arc8.arc7 = true ∧
    arc6AllPass r.arc8.arc7.arc6 = true ∧
    arc5AllPass r.arc8.arc7.arc6.arc5 = true ∧
    arc4AllPass r.arc8.arc7.arc6.arc5.arc4 = true ∧
    rung3AllPass r.arc8.arc7.arc6.arc5.arc4.rung3 = true ∧
    rung2AllPass r.arc8.arc7.arc6.arc5.arc4.rung3.rung2 = true ∧
    suiteAllPass r.arc8.arc7.arc6.arc5.arc4.rung3.rung2.rung1Witnesses = true := by
  simp [arc9AllPass, Bool.and_eq_true] at h
  have ha8 : arc8AllPass r.arc8 = true := h.1.1.1.1.1.1.1.1
  have hprior := arc8_smoothly_contains_all_prior_rungs r.arc8 ha8
  exact ⟨ha8, hprior.1, hprior.2.1, hprior.2.2.1, hprior.2.2.2.1,
    hprior.2.2.2.2.1, hprior.2.2.2.2.2.1, hprior.2.2.2.2.2.2⟩

end SCargoLean.PilotWave
