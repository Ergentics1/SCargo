// Copyright (c) 2026 Ergentics, LLC
// Licensed under the MIT License. See LICENSE in the project root.

#![forbid(unsafe_code)]

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub const PINNED_BASELINE_COMMIT: &str = "51d9b1a28026d458aef9c9af3df8b083276e3d2d";
pub const QUICK_CHECK_MAX_ROOTS: u64 = 8;
pub const QUICK_CHECK_MAX_CLOSURE: u64 = 2000;
pub const REQUIRED_WAVE1_PILOTS: u64 = 6;
pub const REQUIRED_ZC2_ROOTS: u64 = 28;
pub const REQUIRED_DOWNSTREAM_PROBED_PILOTS: u64 = 2;

// =============================================================================
// 1. Pure FIPS 180-4 SHA-256 (Zero External Dependencies, Zero Unsafe)
// =============================================================================

const K256: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub fn sha256_hex(data: &[u8]) -> String {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let bit_len = (data.len() as u64).wrapping_mul(8);
    let mut msg = Vec::with_capacity(data.len() + 72);
    msg.extend_from_slice(data);
    msg.push(0x80);
    while (msg.len() % 64) != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());
    let mut w = [0u32; 64];
    for chunk in msg.as_chunks::<64>().0 {
        for (i, word) in w.iter_mut().take(16).enumerate() {
            let j = i * 4;
            *word = u32::from_be_bytes([chunk[j], chunk[j + 1], chunk[j + 2], chunk[j + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let t1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(K256[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let t2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(t1);
            d = c;
            c = b;
            b = a;
            a = t1.wrapping_add(t2);
        }
        h[0] = h[0].wrapping_add(a);
        h[1] = h[1].wrapping_add(b);
        h[2] = h[2].wrapping_add(c);
        h[3] = h[3].wrapping_add(d);
        h[4] = h[4].wrapping_add(e);
        h[5] = h[5].wrapping_add(f);
        h[6] = h[6].wrapping_add(g);
        h[7] = h[7].wrapping_add(hh);
    }
    let mut out = String::with_capacity(64);
    for word in h {
        out.push_str(&format!("{:08x}", word));
    }
    out
}

pub fn is_hex_of_len(s: &str, len: usize) -> bool {
    s.len() == len && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

pub fn contains_verbatim_proof_body(raw: &str) -> bool {
    raw.contains(":= by")
        || raw.contains("private theorem ")
        || raw.contains("noncomputable def ")
        || raw.contains("public import Mathlib")
}

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

// =============================================================================
// 2. Minimal Zero-Dependency JSON Parser (Handles Ints & Floats)
// =============================================================================

#[derive(Debug, Clone)]
pub enum JVal {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Arr(Vec<JVal>),
    Obj(BTreeMap<String, JVal>),
}

impl JVal {
    pub fn get(&self, k: &str) -> Option<&JVal> {
        match self {
            JVal::Obj(m) => m.get(k),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            JVal::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }
    pub fn as_bool(&self) -> Option<bool> {
        match self {
            JVal::Bool(b) => Some(*b),
            _ => None,
        }
    }
    pub fn as_u64(&self) -> Option<u64> {
        match self {
            JVal::Int(n) if *n >= 0 => Some(*n as u64),
            _ => None,
        }
    }
    pub fn as_arr(&self) -> Option<&[JVal]> {
        match self {
            JVal::Arr(a) => Some(a.as_slice()),
            _ => None,
        }
    }
}

struct JParser<'a> {
    b: &'a [u8],
    i: usize,
}

impl<'a> JParser<'a> {
    fn skip_ws(&mut self) {
        while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') {
            self.i += 1;
        }
    }
    fn parse_val(&mut self) -> Result<JVal, String> {
        self.skip_ws();
        if self.i >= self.b.len() {
            return Err("unexpected EOF".to_string());
        }
        match self.b[self.i] {
            b'"' => self.parse_str().map(JVal::Str),
            b'{' => self.parse_obj(),
            b'[' => self.parse_arr(),
            b't' => self.expect(b"true").map(|()| JVal::Bool(true)),
            b'f' => self.expect(b"false").map(|()| JVal::Bool(false)),
            b'n' => self.expect(b"null").map(|()| JVal::Null),
            b'-' | b'0'..=b'9' => self.parse_num(),
            c => Err(format!("unexpected byte '{}' at {}", c as char, self.i)),
        }
    }
    fn expect(&mut self, lit: &[u8]) -> Result<(), String> {
        if self.b[self.i..].starts_with(lit) {
            self.i += lit.len();
            Ok(())
        } else {
            Err(format!("expected literal at {}", self.i))
        }
    }
    fn parse_str(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut out = String::new();
        while self.i < self.b.len() {
            let c = self.b[self.i];
            self.i += 1;
            if c == b'"' {
                return Ok(out);
            }
            if c == b'\\' {
                if self.i >= self.b.len() {
                    return Err("unterminated escape".to_string());
                }
                let e = self.b[self.i];
                self.i += 1;
                match e {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'u' => {
                        if self.i + 4 > self.b.len() {
                            return Err("short \\u escape".to_string());
                        }
                        let hex = std::str::from_utf8(&self.b[self.i..self.i + 4])
                            .map_err(|_| "invalid utf8 in \\u".to_string())?;
                        let code = u32::from_str_radix(hex, 16)
                            .map_err(|_| "bad hex in \\u".to_string())?;
                        self.i += 4;
                        if let Some(ch) = char::from_u32(code) {
                            out.push(ch);
                        }
                    }
                    _ => return Err(format!("invalid escape \\{}", e as char)),
                }
            } else {
                let start = self.i - 1;
                while self.i < self.b.len() && self.b[self.i] != b'"' && self.b[self.i] != b'\\' {
                    self.i += 1;
                }
                let seg = std::str::from_utf8(&self.b[start..self.i])
                    .map_err(|_| "invalid utf8".to_string())?;
                out.push_str(seg);
            }
        }
        Err("unterminated string".to_string())
    }
    fn parse_num(&mut self) -> Result<JVal, String> {
        let start = self.i;
        let mut is_float = false;
        if self.b[self.i] == b'-' {
            self.i += 1;
        }
        while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
            self.i += 1;
        }
        if self.i < self.b.len() && self.b[self.i] == b'.' {
            is_float = true;
            self.i += 1;
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                self.i += 1;
            }
        }
        if self.i < self.b.len() && matches!(self.b[self.i], b'e' | b'E') {
            is_float = true;
            self.i += 1;
            if self.i < self.b.len() && matches!(self.b[self.i], b'+' | b'-') {
                self.i += 1;
            }
            while self.i < self.b.len() && self.b[self.i].is_ascii_digit() {
                self.i += 1;
            }
        }
        let s = std::str::from_utf8(&self.b[start..self.i]).map_err(|_| "bad num".to_string())?;
        if is_float {
            let f: f64 = s.parse().map_err(|_| format!("bad float '{}'", s))?;
            Ok(JVal::Float(f))
        } else {
            let n: i64 = s.parse().map_err(|_| format!("bad int '{}'", s))?;
            Ok(JVal::Int(n))
        }
    }
    fn parse_arr(&mut self) -> Result<JVal, String> {
        self.i += 1;
        let mut v = Vec::new();
        self.skip_ws();
        if self.i < self.b.len() && self.b[self.i] == b']' {
            self.i += 1;
            return Ok(JVal::Arr(v));
        }
        loop {
            v.push(self.parse_val()?);
            self.skip_ws();
            if self.i >= self.b.len() {
                return Err("unterminated array".to_string());
            }
            match self.b[self.i] {
                b',' => self.i += 1,
                b']' => {
                    self.i += 1;
                    return Ok(JVal::Arr(v));
                }
                c => return Err(format!("expected ',' or ']', got '{}'", c as char)),
            }
        }
    }
    fn parse_obj(&mut self) -> Result<JVal, String> {
        self.i += 1;
        let mut m = BTreeMap::new();
        self.skip_ws();
        if self.i < self.b.len() && self.b[self.i] == b'}' {
            self.i += 1;
            return Ok(JVal::Obj(m));
        }
        loop {
            self.skip_ws();
            if self.i >= self.b.len() || self.b[self.i] != b'"' {
                return Err("expected string key".to_string());
            }
            let k = self.parse_str()?;
            self.skip_ws();
            if self.i >= self.b.len() || self.b[self.i] != b':' {
                return Err("expected ':'".to_string());
            }
            self.i += 1;
            let val = self.parse_val()?;
            m.insert(k, val);
            self.skip_ws();
            if self.i >= self.b.len() {
                return Err("unterminated object".to_string());
            }
            match self.b[self.i] {
                b',' => self.i += 1,
                b'}' => {
                    self.i += 1;
                    return Ok(JVal::Obj(m));
                }
                c => return Err(format!("expected ',' or '}}', got '{}'", c as char)),
            }
        }
    }
}

pub fn parse_json(raw: &str) -> Result<JVal, String> {
    let mut p = JParser {
        b: raw.as_bytes(),
        i: 0,
    };
    let v = p.parse_val()?;
    p.skip_ws();
    if p.i != p.b.len() {
        return Err("trailing characters after JSON".to_string());
    }
    Ok(v)
}

// =============================================================================
// 3. Receipt Structure & 8 Adversarial Wave 1 Negative Controls (`NEG-W1..W8`)
// =============================================================================

#[derive(Debug, Clone)]
pub struct Arc9WaveReceipt {
    pub ledger_id: String,
    pub baseline_commit: String,
    pub total_pilots: u64,
    pub total_verified_roots: u64,
    pub zc2_verified_roots: u64,
    pub total_saved_lines: u64,
    pub total_saved_bytes: u64,
    pub total_build_seconds_centis: u64,
    pub total_leanchecker_seconds_centis: u64,
    pub downstream_probed_pilots: u64,
    pub wg1_ledger_baseline_zone_a_prin06: bool,
    pub wg2_all_six_receipts_integrity_and_pass: bool,
    pub wg3_multi_zone_coverage_and_conservation: bool,
    pub wg4_downstream_signature_probes_passed: bool,
    pub wg5_anti_spoof_prin06_no_g5_promotion: bool,
    pub wg6_negatives_rejected: u64,
    pub wg6_all_negatives_pass: bool,
    pub input_digests_sha256: String,
    pub wave_digest_sha256: String,
    pub all_passed: bool,
}

impl Arc9WaveReceipt {
    pub fn to_canonical_json(&self) -> String {
        format!(
            concat!(
                "{{\n",
                "  \"all_passed\": {},\n",
                "  \"baseline_commit\": {},\n",
                "  \"downstream_probed_pilots\": {},\n",
                "  \"input_digests_sha256\": {},\n",
                "  \"ledger_id\": {},\n",
                "  \"total_build_seconds_centis\": {},\n",
                "  \"total_leanchecker_seconds_centis\": {},\n",
                "  \"total_pilots\": {},\n",
                "  \"total_saved_bytes\": {},\n",
                "  \"total_saved_lines\": {},\n",
                "  \"total_verified_roots\": {},\n",
                "  \"wave_digest_sha256\": {},\n",
                "  \"wg1_ledger_baseline_zone_a_prin06\": {},\n",
                "  \"wg2_all_six_receipts_integrity_and_pass\": {},\n",
                "  \"wg3_multi_zone_coverage_and_conservation\": {},\n",
                "  \"wg4_downstream_signature_probes_passed\": {},\n",
                "  \"wg5_anti_spoof_prin06_no_g5_promotion\": {},\n",
                "  \"wg6_all_negatives_pass\": {},\n",
                "  \"wg6_negatives_rejected\": {},\n",
                "  \"zc2_verified_roots\": {}\n",
                "}}\n"
            ),
            self.all_passed,
            json_escape(&self.baseline_commit),
            self.downstream_probed_pilots,
            json_escape(&self.input_digests_sha256),
            json_escape(&self.ledger_id),
            self.total_build_seconds_centis,
            self.total_leanchecker_seconds_centis,
            self.total_pilots,
            self.total_saved_bytes,
            self.total_saved_lines,
            self.total_verified_roots,
            json_escape(&self.wave_digest_sha256),
            self.wg1_ledger_baseline_zone_a_prin06,
            self.wg2_all_six_receipts_integrity_and_pass,
            self.wg3_multi_zone_coverage_and_conservation,
            self.wg4_downstream_signature_probes_passed,
            self.wg5_anti_spoof_prin06_no_g5_promotion,
            self.wg6_all_negatives_pass,
            self.wg6_negatives_rejected,
            self.zc2_verified_roots,
        )
    }
}

#[derive(Debug, Clone)]
pub struct PilotAdmissibilityInput<'a> {
    pub base_head: &'a str,
    pub full_build: bool,
    pub full_g5_attested: bool,
    pub remote_run_id: u64,
    pub has_deleted_files: bool,
    pub changed_roots: u64,
    pub ancestor_modules: u64,
    pub leanchecker_exit_code: u64,
    pub downstream_probe_enabled: bool,
    pub downstream_build_exit_code: u64,
    pub main_branch_frozen: bool,
    pub pr_state: &'a str,
    pub receipt_sha_matches: bool,
}

pub fn check_pilot_admissible(p: &PilotAdmissibilityInput<'_>) -> bool {
    p.base_head == PINNED_BASELINE_COMMIT
        && !p.full_build
        && !p.full_g5_attested
        && p.remote_run_id > 0
        && !p.has_deleted_files
        && (1..=QUICK_CHECK_MAX_ROOTS).contains(&p.changed_roots)
        && p.ancestor_modules <= QUICK_CHECK_MAX_CLOSURE
        && p.leanchecker_exit_code == 0
        && (!p.downstream_probe_enabled || p.downstream_build_exit_code == 0)
        && p.main_branch_frozen
        && p.pr_state == "OPEN"
        && p.receipt_sha_matches
}

pub fn run_8_wave_negative_controls() -> u64 {
    let base = PilotAdmissibilityInput {
        base_head: PINNED_BASELINE_COMMIT,
        full_build: false,
        full_g5_attested: false,
        remote_run_id: 45455562131,
        has_deleted_files: false,
        changed_roots: 8,
        ancestor_modules: 16,
        leanchecker_exit_code: 0,
        downstream_probe_enabled: true,
        downstream_build_exit_code: 0,
        main_branch_frozen: true,
        pr_state: "OPEN",
        receipt_sha_matches: true,
    };
    let mut rejected = 0u64;

    // NEG-W1: Stale base_head rejected
    let mut n1 = base.clone();
    n1.base_head = "0000000000000000000000000000000000000000";
    if !check_pilot_admissible(&n1) {
        rejected += 1;
    }

    // NEG-W2: Spoofed G5 promotion (`full_build = true` or `full_g5_attested = true`) rejected
    let mut n2a = base.clone();
    n2a.full_build = true;
    let mut n2b = base.clone();
    n2b.full_g5_attested = true;
    if !check_pilot_admissible(&n2a) && !check_pilot_admissible(&n2b) {
        rejected += 1;
    }

    // NEG-W3: Missing / zero remote workflow run ID rejected
    let mut n3 = base.clone();
    n3.remote_run_id = 0;
    if !check_pilot_admissible(&n3) {
        rejected += 1;
    }

    // NEG-W4: Deleted file routed into quick-check rejected
    let mut n4 = base.clone();
    n4.has_deleted_files = true;
    if !check_pilot_admissible(&n4) {
        rejected += 1;
    }

    // NEG-W5: Closure > 2000 or roots > 8 rejected
    let mut n5a = base.clone();
    n5a.ancestor_modules = 2001;
    let mut n5b = base.clone();
    n5b.changed_roots = 9;
    if !check_pilot_admissible(&n5a) && !check_pilot_admissible(&n5b) {
        rejected += 1;
    }

    // NEG-W6: Failed leanchecker or failed downstream build rejected
    let mut n6a = base.clone();
    n6a.leanchecker_exit_code = 1;
    let mut n6b = base.clone();
    n6b.downstream_build_exit_code = 1;
    if !check_pilot_admissible(&n6a) && !check_pilot_admissible(&n6b) {
        rejected += 1;
    }

    // NEG-W7: Unfrozen main branch or merged PR state rejected
    let mut n7a = base.clone();
    n7a.main_branch_frozen = false;
    let mut n7b = base.clone();
    n7b.pr_state = "MERGED";
    if !check_pilot_admissible(&n7a) && !check_pilot_admissible(&n7b) {
        rejected += 1;
    }

    // NEG-W8: Receipt SHA-256 tamper rejected
    let mut n8 = base;
    n8.receipt_sha_matches = false;
    if !check_pilot_admissible(&n8) {
        rejected += 1;
    }

    rejected
}

// =============================================================================
// 4. Multi-Receipt Live Wave 1 Ledger Verifier (`verify_arc9_wave`)
// =============================================================================

pub fn verify_arc9_wave(scargo_root: &Path) -> Result<Arc9WaveReceipt, String> {
    let ledger_path = scargo_root.join("transfer/receipts/pilot_wave1_ledger_v1.json");
    let ledger_bytes =
        fs::read(&ledger_path).map_err(|e| format!("read {}: {}", ledger_path.display(), e))?;
    let ledger_raw = String::from_utf8(ledger_bytes.clone())
        .map_err(|_| "invalid utf8 in pilot_wave1_ledger_v1.json".to_string())?;
    let ledger = parse_json(&ledger_raw)?;

    let ledger_id = ledger
        .get("ledger_id")
        .and_then(JVal::as_str)
        .unwrap_or("")
        .to_string();
    let target_repo = ledger
        .get("target_repo")
        .and_then(JVal::as_str)
        .unwrap_or("");
    let baseline = ledger
        .get("source_repo_commit")
        .and_then(JVal::as_str)
        .unwrap_or("")
        .to_string();
    let main_frozen = ledger
        .get("main_branch_frozen")
        .and_then(JVal::as_bool)
        .unwrap_or(false);
    let full_g5_attested = ledger
        .get("full_g5_attested")
        .and_then(JVal::as_bool)
        .unwrap_or(true);
    let rehearsal_mode = ledger
        .get("rehearsal_mode")
        .and_then(JVal::as_bool)
        .unwrap_or(true);
    let remote_attested = ledger
        .get("remote_ci_attestation")
        .and_then(JVal::as_bool)
        .unwrap_or(false);
    let decl_pilots = ledger.get("total_pilots").and_then(JVal::as_u64).unwrap_or(0);
    let decl_roots = ledger
        .get("total_verified_roots")
        .and_then(JVal::as_u64)
        .unwrap_or(0);
    let decl_saved_lines = ledger
        .get("total_saved_lines")
        .and_then(JVal::as_u64)
        .unwrap_or(0);
    let decl_saved_bytes = ledger
        .get("total_saved_bytes")
        .and_then(JVal::as_u64)
        .unwrap_or(0);
    let decl_build_centis = ledger
        .get("total_build_seconds_centis")
        .and_then(JVal::as_u64)
        .unwrap_or(0);
    let decl_lc_centis = ledger
        .get("total_leanchecker_seconds_centis")
        .and_then(JVal::as_u64)
        .unwrap_or(0);
    let decl_ds_probed = ledger
        .get("downstream_probed_pilots")
        .and_then(JVal::as_u64)
        .unwrap_or(0);

    let pilots = ledger
        .get("pilots")
        .and_then(JVal::as_arr)
        .ok_or("missing pilots array")?;

    let mut up08_clean = !contains_verbatim_proof_body(&ledger_raw);
    let mut wg2 = pilots.len() as u64 == REQUIRED_WAVE1_PILOTS && decl_pilots == REQUIRED_WAVE1_PILOTS;
    let mut wg5 = !full_g5_attested && !rehearsal_mode && remote_attested;

    let mut seen_prs: BTreeSet<u64> = BTreeSet::new();
    let mut seen_shards: BTreeSet<String> = BTreeSet::new();
    let mut seen_heads: BTreeSet<String> = BTreeSet::new();
    let mut seen_zones: BTreeSet<String> = BTreeSet::new();
    let mut seen_targets_by_zone: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut targets_disjoint = true;

    let mut sum_roots = 0u64;
    let mut sum_zc2_roots = 0u64;
    let mut sum_saved_lines = 0u64;
    let mut sum_saved_bytes = 0u64;
    let mut sum_build_centis = 0u64;
    let mut sum_lc_centis = 0u64;
    let mut count_ds_probed = 0u64;
    let mut all_ds_probes_ok = true;

    for p in pilots {
        let receipt_path_rel = p.get("receipt_path").and_then(JVal::as_str).unwrap_or("");
        let receipt_sha = p.get("receipt_sha256").and_then(JVal::as_str).unwrap_or("");
        let shard_id = p.get("shard_id").and_then(JVal::as_str).unwrap_or("");
        let zone_id = p.get("zone_id").and_then(JVal::as_str).unwrap_or("");
        let pr_num = p.get("pr_number").and_then(JVal::as_u64).unwrap_or(0);
        let pr_state = p.get("pr_state").and_then(JVal::as_str).unwrap_or("");
        let base_head = p.get("base_head").and_then(JVal::as_str).unwrap_or("");
        let cand_head = p.get("candidate_head").and_then(JVal::as_str).unwrap_or("");
        let run_id = p.get("remote_workflow_run_id").and_then(JVal::as_u64).unwrap_or(0);
        let check_id = p.get("check_run_id").and_then(JVal::as_u64).unwrap_or(0);
        let art_id = p.get("artifact_id").and_then(JVal::as_u64).unwrap_or(0);
        let art_sha = p.get("artifact_sha256").and_then(JVal::as_str).unwrap_or("");
        let status = p.get("status").and_then(JVal::as_str).unwrap_or("");
        let full_build = p.get("full_build").and_then(JVal::as_bool).unwrap_or(true);
        let zone_a_ok = p.get("zone_a_verified").and_then(JVal::as_bool).unwrap_or(false);
        let has_del = p.get("has_deleted_files").and_then(JVal::as_bool).unwrap_or(true);
        let roots = p.get("changed_roots").and_then(JVal::as_u64).unwrap_or(0);
        let closure = p.get("ancestor_modules").and_then(JVal::as_u64).unwrap_or(u64::MAX);
        let saved_l = p.get("saved_lines").and_then(JVal::as_u64).unwrap_or(0);
        let saved_b = p.get("saved_bytes").and_then(JVal::as_u64).unwrap_or(0);
        let build_c = p.get("build_seconds_centis").and_then(JVal::as_u64).unwrap_or(0);
        let lc_c = p.get("leanchecker_seconds_centis").and_then(JVal::as_u64).unwrap_or(0);
        let ds_enabled = p
            .get("downstream_probe_enabled")
            .and_then(JVal::as_bool)
            .unwrap_or(false);
        let ds_count = p
            .get("downstream_importers_count")
            .and_then(JVal::as_u64)
            .unwrap_or(0);
        let ds_exit = p
            .get("downstream_build_exit_code")
            .and_then(JVal::as_u64)
            .unwrap_or(1);
        let sig_decls = p
            .get("signature_probe_decls_checked")
            .and_then(JVal::as_u64)
            .unwrap_or(0);
        let sig_exit = p
            .get("signature_probe_exit_code")
            .and_then(JVal::as_u64)
            .unwrap_or(1);

        if !receipt_path_rel.starts_with("transfer/receipts/")
            || !seen_prs.insert(pr_num)
            || !seen_shards.insert(shard_id.to_string())
            || !seen_heads.insert(cand_head.to_string())
            || !is_hex_of_len(cand_head, 40)
            || !is_hex_of_len(art_sha, 64)
            || !is_hex_of_len(receipt_sha, 64)
            || check_id == 0
            || art_id == 0
            || status != "changed_roots_pass"
            || !zone_a_ok
            || build_c == 0
            || lc_c == 0
            || saved_l == 0
            || saved_b == 0
        {
            wg2 = false;
        }

        // Read and cryptographically verify referenced archived receipt file
        let rpath = scargo_root.join(receipt_path_rel);
        let rbytes = fs::read(&rpath).map_err(|e| format!("read {}: {}", rpath.display(), e))?;
        let r_actual_sha = sha256_hex(&rbytes);
        let rraw = String::from_utf8(rbytes)
            .map_err(|_| format!("invalid utf8 in {}", receipt_path_rel))?;
        if contains_verbatim_proof_body(&rraw) {
            up08_clean = false;
        }
        let rj = parse_json(&rraw)?;

        let r_status = rj.get("status").and_then(JVal::as_str).unwrap_or("");
        let r_scope = rj.get("scope").and_then(JVal::as_str).unwrap_or("");
        let r_full = rj.get("full_build").and_then(JVal::as_bool).unwrap_or(true);
        let r_reh = rj.get("rehearsal_mode").and_then(JVal::as_bool).unwrap_or(true);
        let r_rem = rj
            .get("remote_ci_attestation")
            .and_then(JVal::as_bool)
            .unwrap_or(false);
        let r_exit = rj.get("exit_code").and_then(JVal::as_u64).unwrap_or(1);
        let r_bexit = rj.get("build_exit_code").and_then(JVal::as_u64).unwrap_or(1);
        let r_lcexit = rj.get("leanchecker_exit_code").and_then(JVal::as_u64).unwrap_or(1);
        let r_base = rj.get("base_head").and_then(JVal::as_str).unwrap_or("");
        let r_cand = rj.get("candidate_head").and_then(JVal::as_str).unwrap_or("");
        let r_run = rj
            .get("remote_workflow_run_id")
            .and_then(JVal::as_u64)
            .unwrap_or(0);
        let r_anc = rj
            .get("ancestor_modules")
            .and_then(JVal::as_u64)
            .unwrap_or(u64::MAX);
        let r_za = rj.get("zone_a_verified").and_then(JVal::as_bool).unwrap_or(false);
        let r_del = rj.get("has_deleted_files").and_then(JVal::as_bool).unwrap_or(true);
        let r_targets = rj.get("targets").and_then(JVal::as_arr);

        let sha_ok = r_actual_sha == receipt_sha;
        let adm = PilotAdmissibilityInput {
            base_head,
            full_build,
            full_g5_attested,
            remote_run_id: run_id,
            has_deleted_files: has_del,
            changed_roots: roots,
            ancestor_modules: closure,
            leanchecker_exit_code: r_lcexit,
            downstream_probe_enabled: ds_enabled,
            downstream_build_exit_code: ds_exit,
            main_branch_frozen: main_frozen,
            pr_state,
            receipt_sha_matches: sha_ok,
        };
        if !check_pilot_admissible(&adm)
            || r_status != "changed_roots_pass"
            || r_scope != "changed-modules-only"
            || r_exit != 0
            || r_bexit != 0
            || r_lcexit != 0
            || r_base != base_head
            || r_cand != cand_head
            || r_run != run_id
            || r_anc != closure
            || !r_za
            || r_del
        {
            wg2 = false;
        }
        if r_full || r_scope != "changed-modules-only" || r_reh || !r_rem {
            wg5 = false;
        }

        match r_targets {
            Some(arr) if arr.len() as u64 == roots => {
                let zset = seen_targets_by_zone.entry(zone_id.to_string()).or_default();
                for tv in arr {
                    if let Some(tname) = tv.as_str() {
                        if !zset.insert(tname.to_string()) {
                            targets_disjoint = false;
                        }
                    } else {
                        wg2 = false;
                    }
                }
            }
            _ => wg2 = false,
        }

        if ds_enabled {
            count_ds_probed += 1;
            let r_ds_imps = rj
                .get("downstream_importers_checked")
                .and_then(JVal::as_arr)
                .map(|a| a.len() as u64)
                .unwrap_or(0);
            let r_ds_exit = rj
                .get("downstream_build_exit_code")
                .and_then(JVal::as_u64)
                .unwrap_or(1);
            let r_sig_decls = rj
                .get("signature_probe_decls_checked")
                .and_then(JVal::as_u64)
                .unwrap_or(0);
            let r_sig_exit = rj
                .get("signature_probe_exit_code")
                .and_then(JVal::as_u64)
                .unwrap_or(1);
            if ds_count == 0
                || ds_count != r_ds_imps
                || ds_exit != 0
                || r_ds_exit != 0
                || sig_decls == 0
                || sig_decls != r_sig_decls
                || sig_exit != 0
                || r_sig_exit != 0
            {
                all_ds_probes_ok = false;
            }
        }

        seen_zones.insert(zone_id.to_string());
        sum_roots += roots;
        if zone_id == "Z-C2" {
            sum_zc2_roots += roots;
        }
        sum_saved_lines += saved_l;
        sum_saved_bytes += saved_b;
        sum_build_centis += build_c;
        sum_lc_centis += lc_c;
    }

    let wg1 = ledger_id == "ARC9-WAVE1-LIVE-G4-LEDGER-V1"
        && target_repo == "Ergentics1/Riemannian"
        && baseline == PINNED_BASELINE_COMMIT
        && main_frozen
        && !full_g5_attested
        && !rehearsal_mode
        && remote_attested
        && up08_clean;

    let three_zones = seen_zones.contains("Z-C1A")
        && seen_zones.contains("Z-C2")
        && seen_zones.contains("Z-C3");
    let wg3 = three_zones
        && targets_disjoint
        && sum_zc2_roots == REQUIRED_ZC2_ROOTS
        && sum_roots == decl_roots
        && sum_saved_lines == decl_saved_lines
        && sum_saved_bytes == decl_saved_bytes
        && sum_build_centis == decl_build_centis
        && sum_lc_centis == decl_lc_centis
        && sum_saved_lines > 0
        && sum_saved_bytes > 0;

    let wg4 = all_ds_probes_ok
        && count_ds_probed >= REQUIRED_DOWNSTREAM_PROBED_PILOTS
        && count_ds_probed == decl_ds_probed;

    let neg_rejected = run_8_wave_negative_controls();
    let wg6 = neg_rejected == 8;

    let input_digests_sha256 = sha256_hex(&ledger_bytes);
    let payload = format!(
        "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
        ledger_id,
        baseline,
        decl_pilots,
        sum_roots,
        sum_zc2_roots,
        sum_saved_lines,
        sum_saved_bytes,
        sum_build_centis,
        sum_lc_centis,
        count_ds_probed,
        input_digests_sha256
    );
    let wave_digest_sha256 = sha256_hex(payload.as_bytes());
    let all_passed = wg1 && wg2 && wg3 && wg4 && wg5 && wg6;

    Ok(Arc9WaveReceipt {
        ledger_id,
        baseline_commit: baseline,
        total_pilots: decl_pilots,
        total_verified_roots: sum_roots,
        zc2_verified_roots: sum_zc2_roots,
        total_saved_lines: sum_saved_lines,
        total_saved_bytes: sum_saved_bytes,
        total_build_seconds_centis: sum_build_centis,
        total_leanchecker_seconds_centis: sum_lc_centis,
        downstream_probed_pilots: count_ds_probed,
        wg1_ledger_baseline_zone_a_prin06: wg1,
        wg2_all_six_receipts_integrity_and_pass: wg2,
        wg3_multi_zone_coverage_and_conservation: wg3,
        wg4_downstream_signature_probes_passed: wg4,
        wg5_anti_spoof_prin06_no_g5_promotion: wg5,
        wg6_negatives_rejected: neg_rejected,
        wg6_all_negatives_pass: wg6,
        input_digests_sha256,
        wave_digest_sha256,
        all_passed,
    })
}
