// Copyright (c) 2026 Ergentics, LLC
// Licensed under the MIT License. See LICENSE in the project root.

import Foundation
import SCargoWave

private func printUsage() {
    FileHandle.standardError.write(Data("Usage: scargo-wave [--root <scargo>] [--json]\n".utf8))
}

private func runMain() -> Int32 {
    let args = CommandLine.arguments
    var root = "."
    var asJSON = false
    var i = 1
    while i < args.count {
        switch args[i] {
        case "--root":
            if i + 1 < args.count {
                root = args[i + 1]
                i += 2
            } else {
                printUsage()
                return 2
            }
        case "--json":
            asJSON = true
            i += 1
        default:
            printUsage()
            return 2
        }
    }

    do {
        let r = try verifyArc9Wave(scargoRoot: root)
        if asJSON {
            FileHandle.standardOutput.write(Data(r.toCanonicalJSON().utf8))
        } else {
            print("ARC 9 LIVE REMOTE G4 WAVE 1 MULTI-RECEIPT VERIFICATION (\(r.ledgerId), baseline=\(r.baselineCommit))")
            print("  WG-1 Baseline, Zone A & PRIN-06:   \(r.wg1LedgerBaselineZoneAPrin06)")
            print("  WG-2 All 6 Receipts Integrity:     \(r.wg2AllSixReceiptsIntegrityAndPass) (pilots=\(r.totalPilots), roots=\(r.totalVerifiedRoots))")
            print("  WG-3 Multi-Zone & Conservation:    \(r.wg3MultiZoneCoverageAndConservation) (zc2_roots=\(r.zc2VerifiedRoots), saved_lines=\(r.totalSavedLines), saved_bytes=\(r.totalSavedBytes))")
            print("  WG-4 Downstream G2+G4 Probes:      \(r.wg4DownstreamSignatureProbesPassed) (probed_pilots=\(r.downstreamProbedPilots))")
            print("  WG-5 Anti-Spoof (No G5 Claim):     \(r.wg5AntiSpoofPrin06NoG5Promotion)")
            print("  WG-6 Negative Controls Rejected:   \(r.wg6AllNegativesPass) (\(r.wg6NegativesRejected)/8)")
            print("  INPUT DIGESTS SHA-256:             \(r.inputDigestsSha256)")
            print("  WAVE DIGEST SHA-256:               \(r.waveDigestSha256)")
            print("  ALL PASSED:                        \(r.allPassed)")
        }
        return r.allPassed ? 0 : 1
    } catch {
        FileHandle.standardError.write(Data("[FAIL] \(error)\n".utf8))
        return 1
    }
}

exit(runMain())
