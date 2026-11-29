// Copyright (c) 2026 Ergentics, LLC
// Licensed under the MIT License. See LICENSE in the project root.

import Foundation
import Testing
@testable import SCargoWave

@Suite("SCargo Swift 6.4 Arc 9 Live Remote G4 Wave 1 Multi-Receipt Ledger")
struct SCargoWavePressureTests {
    private static func scargoRoot() -> String {
        URL(fileURLWithPath: #filePath)
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .deletingLastPathComponent()
            .path
    }

    @Test("Pure-Swift wave SHA-256 matches FIPS 180-4 test vector")
    func sha256VectorMatches() {
        #expect(
            waveSha256Hex(Array("abc".utf8))
                == "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        )
    }

    @Test("All 8 Arc 9 adversarial Wave 1 negative controls fail closed")
    func negativeControlsFailClosed() {
        #expect(runEightWaveNegativeControls() == 8)
    }

    @Test("Arc 9 Wave 1 multi-receipt ledger passes WG-1..WG-6 and PRIN-06 anti-spoof")
    func arc9Wave1LedgerVerifiesCleanly() throws {
        let r = try verifyArc9Wave(scargoRoot: Self.scargoRoot())
        #expect(r.allPassed)
        #expect(r.wg1LedgerBaselineZoneAPrin06)
        #expect(r.wg2AllSixReceiptsIntegrityAndPass)
        #expect(r.wg3MultiZoneCoverageAndConservation)
        #expect(r.wg4DownstreamSignatureProbesPassed)
        #expect(r.wg5AntiSpoofPrin06NoG5Promotion)
        #expect(r.wg6NegativesRejected == 8)
        #expect(r.totalPilots == 6)
        #expect(r.zc2VerifiedRoots == 28)
        #expect(r.downstreamProbedPilots == 2)
        #expect(isHexOfLen(r.waveDigestSha256, 64))
    }
}
