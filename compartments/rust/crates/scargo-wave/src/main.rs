// Copyright (c) 2026 Ergentics, LLC
// Licensed under the MIT License. See LICENSE in the project root.

#![forbid(unsafe_code)]

use scargo_wave::verify_arc9_wave;
use std::path::PathBuf;
use std::process::ExitCode;

fn print_usage() {
    eprintln!("Usage:\n  scargo-wave verify --root <scargo> [--json]");
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 || args[1] != "verify" {
        print_usage();
        return ExitCode::from(2);
    }
    let mut root = PathBuf::from(".");
    let mut as_json = false;
    let mut i = 2usize;
    while i < args.len() {
        match args[i].as_str() {
            "--root" if i + 1 < args.len() => {
                root = PathBuf::from(&args[i + 1]);
                i += 2;
            }
            "--json" => {
                as_json = true;
                i += 1;
            }
            other => {
                eprintln!("unknown argument: {}", other);
                print_usage();
                return ExitCode::from(2);
            }
        }
    }
    match verify_arc9_wave(&root) {
        Ok(r) => {
            if as_json {
                print!("{}", r.to_canonical_json());
            } else {
                println!(
                    "ARC 9 LIVE REMOTE G4 WAVE 1 MULTI-RECEIPT VERIFICATION ({}, baseline={})",
                    r.ledger_id, r.baseline_commit
                );
                println!("  WG-1 Baseline, Zone A & PRIN-06:   {}", r.wg1_ledger_baseline_zone_a_prin06);
                println!(
                    "  WG-2 All 6 Receipts Integrity:     {} (pilots={}, roots={})",
                    r.wg2_all_six_receipts_integrity_and_pass, r.total_pilots, r.total_verified_roots
                );
                println!(
                    "  WG-3 Multi-Zone & Conservation:    {} (zc2_roots={}, saved_lines={}, saved_bytes={})",
                    r.wg3_multi_zone_coverage_and_conservation,
                    r.zc2_verified_roots,
                    r.total_saved_lines,
                    r.total_saved_bytes
                );
                println!(
                    "  WG-4 Downstream G2+G4 Probes:      {} (probed_pilots={})",
                    r.wg4_downstream_signature_probes_passed, r.downstream_probed_pilots
                );
                println!("  WG-5 Anti-Spoof (No G5 Claim):     {}", r.wg5_anti_spoof_prin06_no_g5_promotion);
                println!(
                    "  WG-6 Negative Controls Rejected:   {} ({}/8)",
                    r.wg6_all_negatives_pass, r.wg6_negatives_rejected
                );
                println!(
                    "  LIVE LEAN v4.36.0 TELEMETRY:       build={:.2}s, leanchecker={:.2}s",
                    r.total_build_seconds_centis as f64 / 100.0,
                    r.total_leanchecker_seconds_centis as f64 / 100.0
                );
                println!("  INPUT DIGESTS SHA-256:             {}", r.input_digests_sha256);
                println!("  WAVE DIGEST SHA-256:               {}", r.wave_digest_sha256);
                println!("  ALL PASSED:                        {}", r.all_passed);
            }
            if r.all_passed {
                ExitCode::SUCCESS
            } else {
                ExitCode::from(1)
            }
        }
        Err(err) => {
            eprintln!("[FAIL] verify: {}", err);
            ExitCode::from(1)
        }
    }
}

#[cfg(test)]
mod tests {
    use scargo_wave::{
        PINNED_BASELINE_COMMIT, PilotAdmissibilityInput, check_pilot_admissible,
        run_8_wave_negative_controls, sha256_hex, verify_arc9_wave,
    };
    use std::path::Path;

    #[test]
    fn fips_sha256_and_8_wave_negatives_fail_closed() {
        assert_eq!(
            sha256_hex(b"abc"),
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert_eq!(run_8_wave_negative_controls(), 8);
    }

    #[test]
    fn clean_pilot_admissibility_passes_and_spoof_fails() {
        let ok = PilotAdmissibilityInput {
            base_head: PINNED_BASELINE_COMMIT,
            full_build: false,
            full_g5_attested: false,
            remote_run_id: 45455562131,
            has_deleted_files: false,
            changed_roots: 8,
            ancestor_modules: 267,
            leanchecker_exit_code: 0,
            downstream_probe_enabled: true,
            downstream_build_exit_code: 0,
            main_branch_frozen: true,
            pr_state: "OPEN",
            receipt_sha_matches: true,
        };
        assert!(check_pilot_admissible(&ok));
        let mut bad = ok;
        bad.full_build = true;
        assert!(!check_pilot_admissible(&bad));
    }

    #[test]
    fn arc9_wave1_ledger_verifies_all_6_guards_and_8_negatives() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
        let r = verify_arc9_wave(&root).expect("arc9 wave1 ledger verify must succeed");
        assert!(r.all_passed, "expected all Arc 9 guards PASS: {:?}", r);
        assert_eq!(r.total_pilots, 6);
        assert_eq!(r.zc2_verified_roots, 28);
        assert_eq!(r.downstream_probed_pilots, 2);
        assert_eq!(r.wg6_negatives_rejected, 8);
    }
}
