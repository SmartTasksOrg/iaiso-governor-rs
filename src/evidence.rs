//! Append-only, hash-chained evidence ledger. Each record commits to the previous
//! record's hash, so any tampering breaks the chain at `verify()`.
//!
//! The canonical body is a fixed-field string (not cross-language JSON); each ledger
//! verifies its own chain. Cross-language chain interop is intentionally out of scope.

use crate::sha256;

pub const GENESIS: &str = "sha256:0000000000000000000000000000000000000000000000000000000000000000";

#[derive(Clone, Debug)]
pub struct Record {
    pub seq: u64,
    pub prev: String,
    pub scope: String,
    pub verb: String,
    pub ars: f64,
    pub profile: String,
    pub reason: String,
    pub this: String,
}

impl Record {
    fn canonical_body(seq: u64, prev: &str, scope: &str, verb: &str,
                      ars: f64, profile: &str, reason: &str) -> String {
        // Fixed field order; ars at fixed precision for stable hashing.
        format!("seq={seq};prev={prev};scope={scope};verb={verb};ars={ars:.6};profile={profile};reason={reason}")
    }
}

#[derive(Clone, Debug, Default)]
pub struct Ledger {
    pub records: Vec<Record>,
}

impl Ledger {
    pub fn new() -> Self { Ledger { records: Vec::new() } }

    pub fn append(&mut self, scope: &str, verb: &str, ars: f64, profile: &str, reason: &str) -> &Record {
        let seq = self.records.len() as u64;
        let prev = self.records.last().map(|r| r.this.clone()).unwrap_or_else(|| GENESIS.to_string());
        let body = Record::canonical_body(seq, &prev, scope, verb, ars, profile, reason);
        let this = format!("sha256:{}", sha256::hex(body.as_bytes()));
        self.records.push(Record {
            seq, prev, scope: scope.into(), verb: verb.into(), ars,
            profile: profile.into(), reason: reason.into(), this,
        });
        self.records.last().unwrap()
    }

    /// Re-walk the chain; return false at the first broken or tampered link.
    pub fn verify(&self) -> bool {
        let mut prev = GENESIS.to_string();
        for (i, r) in self.records.iter().enumerate() {
            if r.seq != i as u64 || r.prev != prev { return false; }
            let body = Record::canonical_body(r.seq, &r.prev, &r.scope, &r.verb, r.ars, &r.profile, &r.reason);
            let want = format!("sha256:{}", sha256::hex(body.as_bytes()));
            if want != r.this { return false; }
            prev = r.this.clone();
        }
        true
    }
}
