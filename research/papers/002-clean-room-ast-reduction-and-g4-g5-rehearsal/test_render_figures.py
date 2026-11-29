#!/usr/bin/env python3
# Copyright (c) 2026 Ergentics, LLC
# Licensed under the MIT License. See LICENSE in the project root.
"""
Adversarial & metamorphic pressure-test suite for Paper 002 figure renderer (AUD-07).
"""

from __future__ import annotations

import copy
import hashlib
import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

PAPER_DIR = Path(__file__).resolve().parent
SCARGO_ROOT = PAPER_DIR.parents[2]
RENDERER = PAPER_DIR / "render_figures.py"
INDEX_HTML = PAPER_DIR / "index.html"
PATCH_PLAN = SCARGO_ROOT / "transfer" / "patches" / "arc6_patch_plan_v1.json"
SYNTH_PLAN = SCARGO_ROOT / "transfer" / "patches" / "arc8_adaptive_synth_plan_v1.json"
WAVE_LEDGER = SCARGO_ROOT / "transfer" / "receipts" / "pilot_wave1_ledger_v1.json"
BUNDLES = SCARGO_ROOT / "transfer" / "bundles" / "arc5_preflight_bundles_v1.json"
REHEARSAL = SCARGO_ROOT / "transfer" / "rehearsal" / "arc7_g4_g5_rehearsal_v1.json"
PRESENTATION = SCARGO_ROOT / "data" / "sources" / "paper_002_presentation_v1.json"


def sha256(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def invoke(args: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(
        [sys.executable, str(RENDERER), *args],
        capture_output=True,
        text=True,
        check=False,
    )


class TestPaper002RenderFigures(unittest.TestCase):
    def test_01_static_source_zero_hardcoded_corpus_literals(self) -> None:
        src = RENDERER.read_text(encoding="utf-8")
        forbidden = [
            "51d9b1a280", "32,166", "19,052", "1,650,480", "127,440", "5,054", "8,060",
            "55,155", "55,197", "3,955,093", "3,956,435", "24,543", "1,080", "19,071", "3,103",
            "19,150", "680,141", "45455562131", "46231478348", "46231487071",
        ]
        found = [lit for lit in forbidden if lit in src]
        self.assertEqual(found, [], f"Hardcoded literals leaked into Paper 002 renderer: {found}")

    def test_02_canonical_render_and_sha256_manifest_integrity(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out_dir = Path(tmp) / "figs"
            proc = invoke([
                "--patch-plan", str(PATCH_PLAN),
                "--bundles", str(BUNDLES),
                "--rehearsal", str(REHEARSAL),
                "--presentation", str(PRESENTATION),
                "--out-dir", str(out_dir),
            ])
            self.assertEqual(proc.returncode, 0, msg=f"stderr:\n{proc.stderr}\nstdout:\n{proc.stdout}")
            mpath = out_dir / "figures_manifest.json"
            self.assertTrue(mpath.is_file())
            m = json.loads(mpath.read_text(encoding="utf-8"))
            self.assertEqual(len(m["guards"]), 5)
            self.assertTrue(all(g["passed"] for g in m["guards"]))
            self.assertEqual(len(m["outputs"]), 3)
            for fn, info in m["outputs"].items():
                p = out_dir / fn
                self.assertTrue(p.is_file())
                self.assertEqual(sha256(p), info["sha256"])
                self.assertEqual(p.stat().st_size, info["bytes"])

    def test_03_metamorphic_scaled_dataset_zero_stale_leak(self) -> None:
        new_sha = "cafebabe" * 5
        pp = copy.deepcopy(json.loads(PATCH_PLAN.read_text(encoding="utf-8")))
        bd = copy.deepcopy(json.loads(BUNDLES.read_text(encoding="utf-8")))
        rh = copy.deepcopy(json.loads(REHEARSAL.read_text(encoding="utf-8")))

        pp["source_repo_commit"] = new_sha
        bd["source_repo_commit"] = new_sha
        rh["source_repo_commit"] = new_sha
        pp["zone_summaries"]["Z-C2"]["saved_lines"] = 9999
        pp["zone_summaries"]["Z-C2"]["lines_after"] = pp["zone_summaries"]["Z-C2"]["lines_before"] - 9999

        with tempfile.TemporaryDirectory() as tmp:
            t = Path(tmp)
            p1, p2, p3 = t / "pp.json", t / "bd.json", t / "rh.json"
            p1.write_text(json.dumps(pp), encoding="utf-8")
            p2.write_text(json.dumps(bd), encoding="utf-8")
            p3.write_text(json.dumps(rh), encoding="utf-8")
            out_dir = t / "figs"
            proc = invoke([
                "--patch-plan", str(p1),
                "--bundles", str(p2),
                "--rehearsal", str(p3),
                "--presentation", str(PRESENTATION),
                "--out-dir", str(out_dir),
            ])
            self.assertEqual(proc.returncode, 0, msg=proc.stderr)
            claims = json.dumps(json.loads((out_dir / "figures_manifest.json").read_text())["rendered_claims"])
            self.assertIn("cafebabeca", claims)
            self.assertNotIn("51d9b1a280", claims)
            self.assertNotIn("32,166", claims)

    def test_04_poison_zero_cli_args_fails_closed(self) -> None:
        proc = invoke([])
        self.assertNotEqual(proc.returncode, 0)
        self.assertIn("--patch-plan", proc.stderr)

    def test_05_poison_commit_sha_mismatch_fails_closed(self) -> None:
        rh = copy.deepcopy(json.loads(REHEARSAL.read_text(encoding="utf-8")))
        rh["source_repo_commit"] = "0" * 40
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "bad_rh.json"
            bad.write_text(json.dumps(rh), encoding="utf-8")
            proc = invoke([
                "--patch-plan", str(PATCH_PLAN),
                "--bundles", str(BUNDLES),
                "--rehearsal", str(bad),
                "--presentation", str(PRESENTATION),
                "--out-dir", str(Path(tmp) / "figs"),
            ])
            self.assertEqual(proc.returncode, 2)
            self.assertIn("commit_sha_correspondence", proc.stderr)
            self.assertIn("Heal:", proc.stderr)

    def test_06_poison_baked_metric_in_presentation_fails_closed(self) -> None:
        pres = copy.deepcopy(json.loads(PRESENTATION.read_text(encoding="utf-8")))
        pres["zone_labels"]["Z-C2"]["title"] = "Capelli Collapse (19,052 lines)"
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "bad_pres.json"
            bad.write_text(json.dumps(pres), encoding="utf-8")
            proc = invoke([
                "--patch-plan", str(PATCH_PLAN),
                "--bundles", str(BUNDLES),
                "--rehearsal", str(REHEARSAL),
                "--presentation", str(bad),
                "--out-dir", str(Path(tmp) / "figs"),
            ])
            self.assertEqual(proc.returncode, 2)
            self.assertIn("presentation_anti_baked_metrics", proc.stderr)
            self.assertIn("Heal:", proc.stderr)

    def test_07_poison_missing_font_dir_fails_closed(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            proc = invoke([
                "--patch-plan", str(PATCH_PLAN),
                "--bundles", str(BUNDLES),
                "--rehearsal", str(REHEARSAL),
                "--presentation", str(PRESENTATION),
                "--out-dir", str(Path(tmp) / "figs"),
                "--font-dir", str(Path(tmp) / "missing_fonts"),
            ])
            self.assertEqual(proc.returncode, 2)
            self.assertIn("portable_font_resolution", proc.stderr)

    def test_08_manifest_zero_absolute_host_paths(self) -> None:
        with tempfile.TemporaryDirectory() as tmp:
            out_dir = Path(tmp) / "figs"
            proc = invoke([
                "--patch-plan", str(PATCH_PLAN),
                "--bundles", str(BUNDLES),
                "--rehearsal", str(REHEARSAL),
                "--synth-plan", str(SYNTH_PLAN),
                "--wave-ledger", str(WAVE_LEDGER),
                "--presentation", str(PRESENTATION),
                "--out-dir", str(out_dir),
            ])
            self.assertEqual(proc.returncode, 0, msg=proc.stderr)
            m = json.loads((out_dir / "figures_manifest.json").read_text(encoding="utf-8"))
            for name, info in m["inputs"].items():
                self.assertFalse(info["path"].startswith("/"), f"Absolute path leaked in {name}: {info['path']}")

    def test_09_arc8_fig4_dynamic_render_and_metamorphic_integrity(self) -> None:
        # 1. Canonical 4-figure render with Arc 8 synth plan
        with tempfile.TemporaryDirectory() as tmp:
            out_dir = Path(tmp) / "figs4"
            proc = invoke([
                "--patch-plan", str(PATCH_PLAN),
                "--bundles", str(BUNDLES),
                "--rehearsal", str(REHEARSAL),
                "--synth-plan", str(SYNTH_PLAN),
                "--presentation", str(PRESENTATION),
                "--out-dir", str(out_dir),
            ])
            self.assertEqual(proc.returncode, 0, msg=proc.stderr)
            m = json.loads((out_dir / "figures_manifest.json").read_text(encoding="utf-8"))
            self.assertEqual(len(m["outputs"]), 4)
            self.assertIn("fig4_arc8_adaptive_sharding_and_5zone_portfolio.png", m["outputs"])
            self.assertIn("synth_plan", m["inputs"])
            for fn, info in m["outputs"].items():
                p = out_dir / fn
                self.assertEqual(sha256(p), info["sha256"])

        # 2. Metamorphic mutation on synth plan: verify zero stale Arc 8 metric leakage
        new_sha = "deadbeef" * 5
        pp = copy.deepcopy(json.loads(PATCH_PLAN.read_text(encoding="utf-8")))
        bd = copy.deepcopy(json.loads(BUNDLES.read_text(encoding="utf-8")))
        rh = copy.deepcopy(json.loads(REHEARSAL.read_text(encoding="utf-8")))
        sp = copy.deepcopy(json.loads(SYNTH_PLAN.read_text(encoding="utf-8")))
        for obj in (pp, bd, rh, sp):
            obj["source_repo_commit"] = new_sha
        sp["zone_summaries"]["Z-C1A"]["saved_lines"] = 7777
        sp["zone_summaries"]["Z-C1A"]["lines_after"] = sp["zone_summaries"]["Z-C1A"]["lines_before"] - 7777
        sp["bin_packing_summary"]["adaptive_quick_check_files"] = 612
        sp["bin_packing_summary"]["quick_check_file_gain"] = 199

        with tempfile.TemporaryDirectory() as tmp:
            t = Path(tmp)
            p1, p2, p3, p4 = t / "pp.json", t / "bd.json", t / "rh.json", t / "sp.json"
            p1.write_text(json.dumps(pp), encoding="utf-8")
            p2.write_text(json.dumps(bd), encoding="utf-8")
            p3.write_text(json.dumps(rh), encoding="utf-8")
            p4.write_text(json.dumps(sp), encoding="utf-8")
            out_dir = t / "figs_meta"
            proc = invoke([
                "--patch-plan", str(p1),
                "--bundles", str(p2),
                "--rehearsal", str(p3),
                "--synth-plan", str(p4),
                "--presentation", str(PRESENTATION),
                "--out-dir", str(out_dir),
            ])
            self.assertEqual(proc.returncode, 0, msg=proc.stderr)
            f4_claims = json.dumps(
                json.loads((out_dir / "figures_manifest.json").read_text(encoding="utf-8"))["rendered_claims"][
                    "fig4_arc8_adaptive_sharding_and_5zone_portfolio.png"
                ]
            )
            self.assertIn("deadbeefde", f4_claims)
            self.assertIn("612", f4_claims)
            self.assertNotIn("55,197", f4_claims)
            self.assertNotIn("51d9b1a280", f4_claims)

    def test_10_offline_html_reader_hygiene_and_numeric_consistency(self) -> None:
        self.assertTrue(INDEX_HTML.is_file(), "Paper 002 offline index.html reader missing")
        html = INDEX_HTML.read_text(encoding="utf-8")
        # Zero external CDNs, network URLs, or local host paths
        for banned in ("http" + "://", "https" + "://", "file" + "://", "/ho" + "me/", "/Us" + "ers/", "wikipedia"):
            self.assertNotIn(banned, html, f"Forbidden offline-reader token found in index.html: {banned}")
        # All 5 dynamic figures referenced in index.html must exist on disk
        for fig_name in (
            "figures/fig1_arc6_zone_reduction_waterfall.png",
            "figures/fig2_z2_capelli_pareto_and_wrap.png",
            "figures/fig3_up07_dual_route_and_g4_g5_gate.png",
            "figures/fig4_arc8_adaptive_sharding_and_5zone_portfolio.png",
            "figures/fig5_arc9_live_remote_lean436_g4_wave1.png",
        ):
            self.assertIn(fig_name, html)
            self.assertTrue((PAPER_DIR / fig_name).is_file(), f"Missing figure referenced by index.html: {fig_name}")
        # Exact numeric synchronization with immutable Arc 8 synth plan JSON
        sp = json.loads(SYNTH_PLAN.read_text(encoding="utf-8"))
        tot_sl = sum(int(v["saved_lines"]) for v in sp["zone_summaries"].values())
        tot_sb = sum(int(v["saved_bytes"]) for v in sp["zone_summaries"].values())
        bp = sp["bin_packing_summary"]
        for expected in (
            f"{int(sp['total_files']):,}",
            f"{tot_sl:,}",
            f"{tot_sb / 1_000_000:.2f} MB",
            str(int(bp["naive_quick_check_files"])),
            str(int(bp["adaptive_quick_check_files"])),
            str(int(bp["quick_check_file_gain"])),
        ):
            self.assertIn(expected, html, f"Expected verified Arc 8 metric {expected!r} missing from index.html")

    def test_11_arc9_fig5_dynamic_render_metamorphic_and_prin06_poison(self) -> None:
        # 1. Canonical 5-figure render with Arc 9 Wave 1 ledger
        with tempfile.TemporaryDirectory() as tmp:
            out_dir = Path(tmp) / "figs5"
            proc = invoke([
                "--patch-plan", str(PATCH_PLAN),
                "--bundles", str(BUNDLES),
                "--rehearsal", str(REHEARSAL),
                "--synth-plan", str(SYNTH_PLAN),
                "--wave-ledger", str(WAVE_LEDGER),
                "--presentation", str(PRESENTATION),
                "--out-dir", str(out_dir),
            ])
            self.assertEqual(proc.returncode, 0, msg=proc.stderr)
            m = json.loads((out_dir / "figures_manifest.json").read_text(encoding="utf-8"))
            self.assertEqual(m["schema_version"], "1.2.0")
            self.assertEqual(len(m["outputs"]), 5)
            self.assertIn("fig5_arc9_live_remote_lean436_g4_wave1.png", m["outputs"])
            self.assertIn("wave_ledger", m["inputs"])
            for fn, info in m["outputs"].items():
                self.assertEqual(sha256(out_dir / fn), info["sha256"])

        # 2. Metamorphic mutation on Wave 1 ledger: zero stale Wave 1 leakage
        new_sha = "faceb00c" * 5
        pp = copy.deepcopy(json.loads(PATCH_PLAN.read_text(encoding="utf-8")))
        bd = copy.deepcopy(json.loads(BUNDLES.read_text(encoding="utf-8")))
        rh = copy.deepcopy(json.loads(REHEARSAL.read_text(encoding="utf-8")))
        sp = copy.deepcopy(json.loads(SYNTH_PLAN.read_text(encoding="utf-8")))
        wl = copy.deepcopy(json.loads(WAVE_LEDGER.read_text(encoding="utf-8")))
        for obj in (pp, bd, rh, sp, wl):
            obj["source_repo_commit"] = new_sha
        wl["total_saved_lines"] = 88888
        wl["total_build_seconds_centis"] = 99999
        with tempfile.TemporaryDirectory() as tmp:
            t = Path(tmp)
            p1, p2, p3, p4, p5 = t / "pp.json", t / "bd.json", t / "rh.json", t / "sp.json", t / "wl.json"
            for fp, obj in ((p1, pp), (p2, bd), (p3, rh), (p4, sp), (p5, wl)):
                fp.write_text(json.dumps(obj), encoding="utf-8")
            out_dir = t / "figs5_meta"
            proc = invoke([
                "--patch-plan", str(p1),
                "--bundles", str(p2),
                "--rehearsal", str(p3),
                "--synth-plan", str(p4),
                "--wave-ledger", str(p5),
                "--presentation", str(PRESENTATION),
                "--out-dir", str(out_dir),
            ])
            self.assertEqual(proc.returncode, 0, msg=proc.stderr)
            f5_claims = json.dumps(
                json.loads((out_dir / "figures_manifest.json").read_text(encoding="utf-8"))["rendered_claims"][
                    "fig5_arc9_live_remote_lean436_g4_wave1.png"
                ]
            )
            self.assertIn("faceb00cfa", f5_claims)
            self.assertIn("88,888", f5_claims)
            self.assertIn("999.99s", f5_claims)
            self.assertNotIn("51d9b1a280", f5_claims)

        # 3. Poison PRIN-06: full_g5_attested = True on Wave 1 ledger must fail closed
        wl_bad = copy.deepcopy(json.loads(WAVE_LEDGER.read_text(encoding="utf-8")))
        wl_bad["full_g5_attested"] = True
        with tempfile.TemporaryDirectory() as tmp:
            bad = Path(tmp) / "bad_wl.json"
            bad.write_text(json.dumps(wl_bad), encoding="utf-8")
            proc = invoke([
                "--patch-plan", str(PATCH_PLAN),
                "--bundles", str(BUNDLES),
                "--rehearsal", str(REHEARSAL),
                "--synth-plan", str(SYNTH_PLAN),
                "--wave-ledger", str(bad),
                "--presentation", str(PRESENTATION),
                "--out-dir", str(Path(tmp) / "figs_bad"),
            ])
            self.assertEqual(proc.returncode, 2)
            self.assertIn("dataset_structural_integrity", proc.stderr)

    def test_12_arc9_wave1_ledger_consistency_and_offline_html_sync(self) -> None:
        wl = json.loads(WAVE_LEDGER.read_text(encoding="utf-8"))
        self.assertEqual(int(wl["total_pilots"]), 6)
        self.assertTrue(wl["main_branch_frozen"])
        self.assertFalse(wl["full_g5_attested"])
        self.assertFalse(wl["rehearsal_mode"])
        self.assertTrue(wl["remote_ci_attestation"])
        for p in wl["pilots"]:
            rfile = SCARGO_ROOT / p["receipt_path"]
            self.assertTrue(rfile.is_file(), f"Missing archived pilot receipt: {p['receipt_path']}")
            self.assertEqual(sha256(rfile), p["receipt_sha256"])
        html = INDEX_HTML.read_text(encoding="utf-8")
        for expected in (
            f"{int(wl['total_saved_lines']):,}",
            f"{int(wl['total_verified_roots'])}",
            f"{int(wl['total_build_seconds_centis']) / 100.0:.2f}s",
            f"{int(wl['total_leanchecker_seconds_centis']) / 100.0:.2f}s",
        ):
            self.assertIn(expected, html, f"Expected live Wave 1 metric {expected!r} missing from index.html")


if __name__ == "__main__":
    unittest.main(verbosity=2)
