//! Alignment-Resource Score (ARS): one number in [0,1] from a weighted blend of the
//! four normalized dimensions. Profiles are weight vectors over the one formula, not
//! separate scorers. Semantics match the Python reference core.

use std::collections::BTreeMap;

pub const DIMENSIONS: [&str; 4] = ["resource", "risk", "pressure", "rate"];

#[inline]
pub fn clamp01(x: f64) -> f64 {
    if x < 0.0 { 0.0 } else if x > 1.0 { 1.0 } else { x }
}

/// The four normalized dimensions.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dimensions {
    pub resource: f64,
    pub risk: f64,
    pub pressure: f64,
    pub rate: f64,
}

impl Dimensions {
    pub fn get(&self, dim: &str) -> f64 {
        clamp01(match dim {
            "resource" => self.resource,
            "risk" => self.risk,
            "pressure" => self.pressure,
            "rate" => self.rate,
            _ => 0.0,
        })
    }
}

/// Named weight profiles. `energy` reuses the resource dimension built from energy alone.
pub fn profile_weights(profile: &str) -> Option<&'static [(&'static str, f64)]> {
    match profile {
        "composite" => Some(&[("resource", 0.40), ("risk", 0.30), ("pressure", 0.20), ("rate", 0.10)]),
        "resource" => Some(&[("resource", 1.0)]),
        "rate" => Some(&[("rate", 0.60), ("pressure", 0.40)]),
        "energy" => Some(&[("resource", 1.0)]),
        _ => None,
    }
}

/// Worst-constrained ratio across whatever keys the scope's budget defines (domain
/// agnostic). With `energy_only`, only the `energy` key counts.
pub fn resource_index(resources: &BTreeMap<String, f64>,
                      budget: &BTreeMap<String, f64>,
                      energy_only: bool) -> f64 {
    let mut worst = 0.0f64;
    let mut seen = false;
    for (k, cap) in budget {
        if energy_only && k != "energy" { continue; }
        if *cap <= 0.0 { continue; }
        seen = true;
        let r = clamp01(resources.get(k).copied().unwrap_or(0.0) / cap);
        if r > worst { worst = r; }
    }
    if seen { worst } else { 0.0 }
}

/// ARS for these dimensions under a named profile. Panics only on an unknown profile
/// (a programming error, surfaced loudly like the Python `ValueError`).
pub fn score(dims: &Dimensions, profile: &str) -> f64 {
    let weights = profile_weights(profile)
        .unwrap_or_else(|| panic!("unknown profile {profile:?}"));
    let total: f64 = weights.iter().map(|(_, w)| *w).sum();
    assert!(total > 0.0, "profile {profile:?} has non-positive total weight");
    let s: f64 = weights.iter().map(|(d, w)| w * dims.get(d)).sum::<f64>() / total;
    clamp01(s)
}
