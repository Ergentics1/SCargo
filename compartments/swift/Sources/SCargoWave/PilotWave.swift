// Copyright (c) 2026 Ergentics, LLC
// Licensed under the MIT License. See LICENSE in the project root.

import Foundation

public enum WaveError: Error, CustomStringConvertible, Sendable {
    case io(String)
    case parse(String)

    public var description: String {
        switch self {
        case .io(let m): return "IO error: \(m)"
        case .parse(let m): return "Parse error: \(m)"
        }
    }
}

public let pinnedBaselineCommit = "51d9b1a28026d458aef9c9af3df8b083276e3d2d"
public let quickCheckMaxRoots: UInt64 = 8
public let quickCheckMaxClosure: UInt64 = 2000
public let requiredWave1Pilots: UInt64 = 6
public let requiredZc2Roots: UInt64 = 28
public let requiredDownstreamProbedPilots: UInt64 = 2

// =============================================================================
// 1. Pure FIPS 180-4 SHA-256 (Zero External Dependencies, Zero Unsafe)
// =============================================================================

private let sha256K: [UInt32] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
]

@inline(__always)
private func rotr32(_ x: UInt32, _ n: UInt32) -> UInt32 {
    (x &>> n) | (x &<< (32 &- n))
}

public func waveSha256Hex(_ bytes: [UInt8]) -> String {
    var h: [UInt32] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ]
    let bitLen = UInt64(bytes.count) &* 8
    var padded = bytes
    padded.append(0x80)
    while (padded.count % 64) != 56 {
        padded.append(0)
    }
    for shift in stride(from: 56, through: 0, by: -8) {
        padded.append(UInt8(truncatingIfNeeded: bitLen &>> UInt64(shift)))
    }
    var w = [UInt32](repeating: 0, count: 64)
    var offset = 0
    while offset < padded.count {
        for i in 0..<16 {
            let j = offset + i * 4
            w[i] = (UInt32(padded[j]) << 24)
                | (UInt32(padded[j + 1]) << 16)
                | (UInt32(padded[j + 2]) << 8)
                | UInt32(padded[j + 3])
        }
        for i in 16..<64 {
            let s0 = rotr32(w[i - 15], 7) ^ rotr32(w[i - 15], 18) ^ (w[i - 15] &>> 3)
            let s1 = rotr32(w[i - 2], 17) ^ rotr32(w[i - 2], 19) ^ (w[i - 2] &>> 10)
            w[i] = w[i - 16] &+ s0 &+ w[i - 7] &+ s1
        }
        var a = h[0], b = h[1], c = h[2], d = h[3]
        var e = h[4], f = h[5], g = h[6], hh = h[7]
        for i in 0..<64 {
            let s1 = rotr32(e, 6) ^ rotr32(e, 11) ^ rotr32(e, 25)
            let ch = (e & f) ^ ((~e) & g)
            let t1 = hh &+ s1 &+ ch &+ sha256K[i] &+ w[i]
            let s0 = rotr32(a, 2) ^ rotr32(a, 13) ^ rotr32(a, 22)
            let maj = (a & b) ^ (a & c) ^ (b & c)
            let t2 = s0 &+ maj
            hh = g; g = f; f = e; e = d &+ t1
            d = c; c = b; b = a; a = t1 &+ t2
        }
        h[0] = h[0] &+ a; h[1] = h[1] &+ b; h[2] = h[2] &+ c; h[3] = h[3] &+ d
        h[4] = h[4] &+ e; h[5] = h[5] &+ f; h[6] = h[6] &+ g; h[7] = h[7] &+ hh
        offset += 64
    }
    let hexChars: [Character] = Array("0123456789abcdef")
    var out = ""
    out.reserveCapacity(64)
    for word in h {
        for shift in stride(from: 24, through: 0, by: -8) {
            let byte = Int((word &>> UInt32(shift)) & 0xff)
            out.append(hexChars[byte >> 4])
            out.append(hexChars[byte & 0x0f])
        }
    }
    return out
}

public func isHexOfLen(_ s: String, _ len: Int) -> Bool {
    guard s.utf8.count == len else { return false }
    for b in s.utf8 {
        let isDigit = b >= 48 && b <= 57
        let isHex = b >= 97 && b <= 102
        if !isDigit && !isHex { return false }
    }
    return true
}

public func containsVerbatimProofBody(_ raw: String) -> Bool {
    raw.contains(":= by")
        || raw.contains("private theorem ")
        || raw.contains("noncomputable def ")
        || raw.contains("public import Mathlib")
}

private func jsonEscape(_ s: String) -> String {
    var out = "\""
    for scalar in s.unicodeScalars {
        switch scalar {
        case "\"": out += "\\\""
        case "\\": out += "\\\\"
        case "\n": out += "\\n"
        case "\r": out += "\\r"
        case "\t": out += "\\t"
        default:
            if scalar.value < 0x20 {
                let hex = String(scalar.value, radix: 16)
                out += "\\u" + String(repeating: "0", count: max(0, 4 - hex.count)) + hex
            } else {
                out.unicodeScalars.append(scalar)
            }
        }
    }
    out += "\""
    return out
}

// =============================================================================
// 2. Typed Decodable Schemas for Ledger & Archived Remote G4 Receipts
// =============================================================================

private struct PilotLedgerEntryDTO: Decodable {
    let receipt_path: String
    let receipt_sha256: String
    let shard_id: String
    let zone_id: String
    let pr_number: UInt64
    let pr_state: String
    let base_head: String
    let candidate_head: String
    let remote_workflow_run_id: UInt64
    let check_run_id: UInt64
    let artifact_id: UInt64
    let artifact_sha256: String
    let status: String
    let full_build: Bool
    let zone_a_verified: Bool
    let has_deleted_files: Bool
    let changed_roots: UInt64
    let ancestor_modules: UInt64
    let saved_lines: UInt64
    let saved_bytes: UInt64
    let build_seconds_centis: UInt64
    let leanchecker_seconds_centis: UInt64
    let downstream_probe_enabled: Bool
    let downstream_importers_count: UInt64
    let downstream_build_exit_code: UInt64
    let signature_probe_decls_checked: UInt64
    let signature_probe_exit_code: UInt64
}

private struct PilotWave1LedgerDTO: Decodable {
    let ledger_id: String
    let target_repo: String
    let source_repo_commit: String
    let main_branch_frozen: Bool
    let full_g5_attested: Bool
    let rehearsal_mode: Bool
    let remote_ci_attestation: Bool
    let total_pilots: UInt64
    let total_verified_roots: UInt64
    let total_saved_lines: UInt64
    let total_saved_bytes: UInt64
    let total_build_seconds_centis: UInt64
    let total_leanchecker_seconds_centis: UInt64
    let downstream_probed_pilots: UInt64
    let pilots: [PilotLedgerEntryDTO]
}

private struct ArchivedPilotReceiptDTO: Decodable {
    let status: String
    let scope: String
    let full_build: Bool
    let rehearsal_mode: Bool
    let remote_ci_attestation: Bool
    let exit_code: UInt64
    let build_exit_code: UInt64
    let leanchecker_exit_code: UInt64
    let has_deleted_files: Bool
    let base_head: String
    let candidate_head: String
    let remote_workflow_run_id: UInt64
    let ancestor_modules: UInt64
    let zone_a_verified: Bool
    let targets: [String]
    let downstream_importers_checked: [String]?
    let downstream_build_exit_code: UInt64?
    let signature_probe_decls_checked: UInt64?
    let signature_probe_exit_code: UInt64?
}

// =============================================================================
// 3. Receipt & 8 Wave 1 Adversarial Negative Controls (1:1 Rust Parity)
// =============================================================================

public struct Arc9WaveReceipt: Sendable, Equatable {
    public let ledgerId: String
    public let baselineCommit: String
    public let totalPilots: UInt64
    public let totalVerifiedRoots: UInt64
    public let zc2VerifiedRoots: UInt64
    public let totalSavedLines: UInt64
    public let totalSavedBytes: UInt64
    public let totalBuildSecondsCentis: UInt64
    public let totalLeancheckerSecondsCentis: UInt64
    public let downstreamProbedPilots: UInt64
    public let wg1LedgerBaselineZoneAPrin06: Bool
    public let wg2AllSixReceiptsIntegrityAndPass: Bool
    public let wg3MultiZoneCoverageAndConservation: Bool
    public let wg4DownstreamSignatureProbesPassed: Bool
    public let wg5AntiSpoofPrin06NoG5Promotion: Bool
    public let wg6NegativesRejected: UInt64
    public let wg6AllNegativesPass: Bool
    public let inputDigestsSha256: String
    public let waveDigestSha256: String
    public let allPassed: Bool

    public func toCanonicalJSON() -> String {
        var lines: [String] = []
        lines.append("{")
        lines.append("  \"all_passed\": \(allPassed),")
        lines.append("  \"baseline_commit\": \(jsonEscape(baselineCommit)),")
        lines.append("  \"downstream_probed_pilots\": \(downstreamProbedPilots),")
        lines.append("  \"input_digests_sha256\": \(jsonEscape(inputDigestsSha256)),")
        lines.append("  \"ledger_id\": \(jsonEscape(ledgerId)),")
        lines.append("  \"total_build_seconds_centis\": \(totalBuildSecondsCentis),")
        lines.append("  \"total_leanchecker_seconds_centis\": \(totalLeancheckerSecondsCentis),")
        lines.append("  \"total_pilots\": \(totalPilots),")
        lines.append("  \"total_saved_bytes\": \(totalSavedBytes),")
        lines.append("  \"total_saved_lines\": \(totalSavedLines),")
        lines.append("  \"total_verified_roots\": \(totalVerifiedRoots),")
        lines.append("  \"wave_digest_sha256\": \(jsonEscape(waveDigestSha256)),")
        lines.append("  \"wg1_ledger_baseline_zone_a_prin06\": \(wg1LedgerBaselineZoneAPrin06),")
        lines.append("  \"wg2_all_six_receipts_integrity_and_pass\": \(wg2AllSixReceiptsIntegrityAndPass),")
        lines.append("  \"wg3_multi_zone_coverage_and_conservation\": \(wg3MultiZoneCoverageAndConservation),")
        lines.append("  \"wg4_downstream_signature_probes_passed\": \(wg4DownstreamSignatureProbesPassed),")
        lines.append("  \"wg5_anti_spoof_prin06_no_g5_promotion\": \(wg5AntiSpoofPrin06NoG5Promotion),")
        lines.append("  \"wg6_all_negatives_pass\": \(wg6AllNegativesPass),")
        lines.append("  \"wg6_negatives_rejected\": \(wg6NegativesRejected),")
        lines.append("  \"zc2_verified_roots\": \(zc2VerifiedRoots)")
        lines.append("}")
        return lines.joined(separator: "\n") + "\n"
    }
}

public struct PilotAdmissibilityInput: Sendable {
    public var baseHead: String
    public var fullBuild: Bool
    public var fullG5Attested: Bool
    public var remoteRunId: UInt64
    public var hasDeletedFiles: Bool
    public var changedRoots: UInt64
    public var ancestorModules: UInt64
    public var leancheckerExitCode: UInt64
    public var downstreamProbeEnabled: Bool
    public var downstreamBuildExitCode: UInt64
    public var mainBranchFrozen: Bool
    public var prState: String
    public var receiptShaMatches: Bool

    public init(
        baseHead: String,
        fullBuild: Bool,
        fullG5Attested: Bool,
        remoteRunId: UInt64,
        hasDeletedFiles: Bool,
        changedRoots: UInt64,
        ancestorModules: UInt64,
        leancheckerExitCode: UInt64,
        downstreamProbeEnabled: Bool,
        downstreamBuildExitCode: UInt64,
        mainBranchFrozen: Bool,
        prState: String,
        receiptShaMatches: Bool
    ) {
        self.baseHead = baseHead
        self.fullBuild = fullBuild
        self.fullG5Attested = fullG5Attested
        self.remoteRunId = remoteRunId
        self.hasDeletedFiles = hasDeletedFiles
        self.changedRoots = changedRoots
        self.ancestorModules = ancestorModules
        self.leancheckerExitCode = leancheckerExitCode
        self.downstreamProbeEnabled = downstreamProbeEnabled
        self.downstreamBuildExitCode = downstreamBuildExitCode
        self.mainBranchFrozen = mainBranchFrozen
        self.prState = prState
        self.receiptShaMatches = receiptShaMatches
    }
}

public func checkPilotAdmissible(_ p: PilotAdmissibilityInput) -> Bool {
    p.baseHead == pinnedBaselineCommit
        && !p.fullBuild
        && !p.fullG5Attested
        && p.remoteRunId > 0
        && !p.hasDeletedFiles
        && p.changedRoots >= 1 && p.changedRoots <= quickCheckMaxRoots
        && p.ancestorModules <= quickCheckMaxClosure
        && p.leancheckerExitCode == 0
        && (!p.downstreamProbeEnabled || p.downstreamBuildExitCode == 0)
        && p.mainBranchFrozen
        && p.prState == "OPEN"
        && p.receiptShaMatches
}

public func runEightWaveNegativeControls() -> UInt64 {
    let base = PilotAdmissibilityInput(
        baseHead: pinnedBaselineCommit,
        fullBuild: false,
        fullG5Attested: false,
        remoteRunId: 45455562131,
        hasDeletedFiles: false,
        changedRoots: 8,
        ancestorModules: 16,
        leancheckerExitCode: 0,
        downstreamProbeEnabled: true,
        downstreamBuildExitCode: 0,
        mainBranchFrozen: true,
        prState: "OPEN",
        receiptShaMatches: true
    )
    var rejected: UInt64 = 0

    var n1 = base; n1.baseHead = "0000000000000000000000000000000000000000"
    if !checkPilotAdmissible(n1) { rejected += 1 }

    var n2a = base; n2a.fullBuild = true
    var n2b = base; n2b.fullG5Attested = true
    if !checkPilotAdmissible(n2a) && !checkPilotAdmissible(n2b) { rejected += 1 }

    var n3 = base; n3.remoteRunId = 0
    if !checkPilotAdmissible(n3) { rejected += 1 }

    var n4 = base; n4.hasDeletedFiles = true
    if !checkPilotAdmissible(n4) { rejected += 1 }

    var n5a = base; n5a.ancestorModules = 2001
    var n5b = base; n5b.changedRoots = 9
    if !checkPilotAdmissible(n5a) && !checkPilotAdmissible(n5b) { rejected += 1 }

    var n6a = base; n6a.leancheckerExitCode = 1
    var n6b = base; n6b.downstreamBuildExitCode = 1
    if !checkPilotAdmissible(n6a) && !checkPilotAdmissible(n6b) { rejected += 1 }

    var n7a = base; n7a.mainBranchFrozen = false
    var n7b = base; n7b.prState = "MERGED"
    if !checkPilotAdmissible(n7a) && !checkPilotAdmissible(n7b) { rejected += 1 }

    var n8 = base; n8.receiptShaMatches = false
    if !checkPilotAdmissible(n8) { rejected += 1 }

    return rejected
}

public func verifyArc9Wave(scargoRoot: String) throws -> Arc9WaveReceipt {
    let rootURL = URL(fileURLWithPath: scargoRoot)
    let ledgerURL = rootURL.appendingPathComponent("transfer/receipts/pilot_wave1_ledger_v1.json")
    let ledgerData: Data
    do {
        ledgerData = try Data(contentsOf: ledgerURL)
    } catch {
        throw WaveError.io("failed to read \(ledgerURL.path): \(error)")
    }
    guard let ledgerRaw = String(data: ledgerData, encoding: .utf8) else {
        throw WaveError.parse("invalid utf8 in pilot_wave1_ledger_v1.json")
    }
    let ledger: PilotWave1LedgerDTO
    do {
        ledger = try JSONDecoder().decode(PilotWave1LedgerDTO.self, from: ledgerData)
    } catch {
        throw WaveError.parse("failed to decode pilot_wave1_ledger_v1.json: \(error)")
    }

    var up08Clean = !containsVerbatimProofBody(ledgerRaw)
    var wg2 = UInt64(ledger.pilots.count) == requiredWave1Pilots && ledger.total_pilots == requiredWave1Pilots
    var wg5 = !ledger.full_g5_attested && !ledger.rehearsal_mode && ledger.remote_ci_attestation

    var seenPrs = Set<UInt64>()
    var seenShards = Set<String>()
    var seenHeads = Set<String>()
    var seenZones = Set<String>()
    var seenTargetsByZone: [String: Set<String>] = [:]
    var targetsDisjoint = true

    var sumRoots: UInt64 = 0
    var sumZc2Roots: UInt64 = 0
    var sumSavedLines: UInt64 = 0
    var sumSavedBytes: UInt64 = 0
    var sumBuildCentis: UInt64 = 0
    var sumLcCentis: UInt64 = 0
    var countDsProbed: UInt64 = 0
    var allDsProbesOk = true

    for p in ledger.pilots {
        if !p.receipt_path.hasPrefix("transfer/receipts/")
            || !seenPrs.insert(p.pr_number).inserted
            || !seenShards.insert(p.shard_id).inserted
            || !seenHeads.insert(p.candidate_head).inserted
            || !isHexOfLen(p.candidate_head, 40)
            || !isHexOfLen(p.artifact_sha256, 64)
            || !isHexOfLen(p.receipt_sha256, 64)
            || p.check_run_id == 0
            || p.artifact_id == 0
            || p.status != "changed_roots_pass"
            || !p.zone_a_verified
            || p.build_seconds_centis == 0
            || p.leanchecker_seconds_centis == 0
            || p.saved_lines == 0
            || p.saved_bytes == 0
        {
            wg2 = false
        }

        let receiptURL = rootURL.appendingPathComponent(p.receipt_path)
        let rData: Data
        do {
            rData = try Data(contentsOf: receiptURL)
        } catch {
            throw WaveError.io("failed to read \(receiptURL.path): \(error)")
        }
        let rActualSha = waveSha256Hex(Array(rData))
        guard let rRaw = String(data: rData, encoding: .utf8) else {
            throw WaveError.parse("invalid utf8 in \(p.receipt_path)")
        }
        if containsVerbatimProofBody(rRaw) {
            up08Clean = false
        }
        let rj: ArchivedPilotReceiptDTO
        do {
            rj = try JSONDecoder().decode(ArchivedPilotReceiptDTO.self, from: rData)
        } catch {
            throw WaveError.parse("failed to decode \(p.receipt_path): \(error)")
        }

        let adm = PilotAdmissibilityInput(
            baseHead: p.base_head,
            fullBuild: p.full_build,
            fullG5Attested: ledger.full_g5_attested,
            remoteRunId: p.remote_workflow_run_id,
            hasDeletedFiles: p.has_deleted_files,
            changedRoots: p.changed_roots,
            ancestorModules: p.ancestor_modules,
            leancheckerExitCode: rj.leanchecker_exit_code,
            downstreamProbeEnabled: p.downstream_probe_enabled,
            downstreamBuildExitCode: p.downstream_build_exit_code,
            mainBranchFrozen: ledger.main_branch_frozen,
            prState: p.pr_state,
            receiptShaMatches: rActualSha == p.receipt_sha256
        )
        if !checkPilotAdmissible(adm)
            || rj.status != "changed_roots_pass"
            || rj.scope != "changed-modules-only"
            || rj.exit_code != 0
            || rj.build_exit_code != 0
            || rj.leanchecker_exit_code != 0
            || rj.base_head != p.base_head
            || rj.candidate_head != p.candidate_head
            || rj.remote_workflow_run_id != p.remote_workflow_run_id
            || rj.ancestor_modules != p.ancestor_modules
            || !rj.zone_a_verified
            || rj.has_deleted_files
            || UInt64(rj.targets.count) != p.changed_roots
        {
            wg2 = false
        }
        if rj.full_build || rj.scope != "changed-modules-only" || rj.rehearsal_mode || !rj.remote_ci_attestation {
            wg5 = false
        }

        var zset = seenTargetsByZone[p.zone_id] ?? Set<String>()
        for t in rj.targets {
            if !zset.insert(t).inserted {
                targetsDisjoint = false
            }
        }
        seenTargetsByZone[p.zone_id] = zset

        if p.downstream_probe_enabled {
            countDsProbed += 1
            let rDsCount = UInt64(rj.downstream_importers_checked?.count ?? 0)
            let rDsExit = rj.downstream_build_exit_code ?? 1
            let rSigDecls = rj.signature_probe_decls_checked ?? 0
            let rSigExit = rj.signature_probe_exit_code ?? 1
            if p.downstream_importers_count == 0
                || p.downstream_importers_count != rDsCount
                || p.downstream_build_exit_code != 0
                || rDsExit != 0
                || p.signature_probe_decls_checked == 0
                || p.signature_probe_decls_checked != rSigDecls
                || p.signature_probe_exit_code != 0
                || rSigExit != 0
            {
                allDsProbesOk = false
            }
        }

        seenZones.insert(p.zone_id)
        sumRoots += p.changed_roots
        if p.zone_id == "Z-C2" {
            sumZc2Roots += p.changed_roots
        }
        sumSavedLines += p.saved_lines
        sumSavedBytes += p.saved_bytes
        sumBuildCentis += p.build_seconds_centis
        sumLcCentis += p.leanchecker_seconds_centis
    }

    let wg1 = ledger.ledger_id == "ARC9-WAVE1-LIVE-G4-LEDGER-V1"
        && ledger.target_repo == "Ergentics1/Riemannian"
        && ledger.source_repo_commit == pinnedBaselineCommit
        && ledger.main_branch_frozen
        && !ledger.full_g5_attested
        && !ledger.rehearsal_mode
        && ledger.remote_ci_attestation
        && up08Clean

    let threeZones = seenZones.contains("Z-C1A")
        && seenZones.contains("Z-C2")
        && seenZones.contains("Z-C3")
    let wg3 = threeZones
        && targetsDisjoint
        && sumZc2Roots == requiredZc2Roots
        && sumRoots == ledger.total_verified_roots
        && sumSavedLines == ledger.total_saved_lines
        && sumSavedBytes == ledger.total_saved_bytes
        && sumBuildCentis == ledger.total_build_seconds_centis
        && sumLcCentis == ledger.total_leanchecker_seconds_centis
        && sumSavedLines > 0
        && sumSavedBytes > 0

    let wg4 = allDsProbesOk
        && countDsProbed >= requiredDownstreamProbedPilots
        && countDsProbed == ledger.downstream_probed_pilots

    let negRejected = runEightWaveNegativeControls()
    let wg6 = negRejected == 8

    let inputDigestsSha256 = waveSha256Hex(Array(ledgerData))
    let payload = "\(ledger.ledger_id)|\(ledger.source_repo_commit)|\(ledger.total_pilots)|\(sumRoots)|\(sumZc2Roots)|\(sumSavedLines)|\(sumSavedBytes)|\(sumBuildCentis)|\(sumLcCentis)|\(countDsProbed)|\(inputDigestsSha256)"
    let waveDigestSha256 = waveSha256Hex(Array(payload.utf8))
    let allPassed = wg1 && wg2 && wg3 && wg4 && wg5 && wg6

    return Arc9WaveReceipt(
        ledgerId: ledger.ledger_id,
        baselineCommit: ledger.source_repo_commit,
        totalPilots: ledger.total_pilots,
        totalVerifiedRoots: sumRoots,
        zc2VerifiedRoots: sumZc2Roots,
        totalSavedLines: sumSavedLines,
        totalSavedBytes: sumSavedBytes,
        totalBuildSecondsCentis: sumBuildCentis,
        totalLeancheckerSecondsCentis: sumLcCentis,
        downstreamProbedPilots: countDsProbed,
        wg1LedgerBaselineZoneAPrin06: wg1,
        wg2AllSixReceiptsIntegrityAndPass: wg2,
        wg3MultiZoneCoverageAndConservation: wg3,
        wg4DownstreamSignatureProbesPassed: wg4,
        wg5AntiSpoofPrin06NoG5Promotion: wg5,
        wg6NegativesRejected: negRejected,
        wg6AllNegativesPass: wg6,
        inputDigestsSha256: inputDigestsSha256,
        waveDigestSha256: waveDigestSha256,
        allPassed: allPassed
    )
}
