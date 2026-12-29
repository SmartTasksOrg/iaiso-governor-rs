//! The measure -> score -> decide -> throttle -> record loop. Semantics match the
//! Python reference: hard deny tags, plus pressure/resource ceilings that escalate the
//! smooth verb (the layer-0 deny-by-pressure / deny-by-budget behaviour).

use std::collections::BTreeMap;

use crate::decision::{verb_for, Decision, Verb, DEFAULT_THRESHOLDS};
use crate::evidence::Ledger;
use crate::score::{clamp01, resource_index, score, Dimensions};

#[derive(Clone, Debug, Default)]
pub struct Request {
    pub scope: String,
    pub source: String,
    pub resources: BTreeMap<String, f64>,
    pub risk: f64,
    pub risk_tags: Vec<String>,
    pub pressure: f64,
    pub rate: f64,
}

#[derive(Clone, Debug)]
pub struct Policy {
    pub profile: String,
    pub thresholds: (f64, f64, f64),
    pub deny_tags: Vec<String>,
    pub pressure_ceiling: f64,
    pub resource_ceiling: f64,
}

impl Default for Policy {
    fn default() -> Self {
        Policy { profile: "composite".into(), thresholds: DEFAULT_THRESHOLDS,
                 deny_tags: Vec::new(), pressure_ceiling: 0.95, resource_ceiling: 0.95 }
    }
}

pub struct Scope {
    pub name: String,
    pub budget: BTreeMap<String, f64>,
    pub policy: Policy,
}

pub struct Governor {
    pub scope: Scope,
    pub ledger: Ledger,
}

impl Governor {
    pub fn new(scope: Scope) -> Self { Governor { scope, ledger: Ledger::new() } }

    pub fn govern(&mut self, req: &Request) -> Decision {
        let pol = &self.scope.policy;
        let energy_only = pol.profile == "energy";
        let dims = Dimensions {
            resource: resource_index(&req.resources, &self.scope.budget, energy_only),
            risk: clamp01(req.risk),
            pressure: clamp01(req.pressure),
            rate: clamp01(req.rate),
        };
        let ars = score(&dims, &pol.profile);

        let (mut verb, mut reason);
        if let Some(tag) = req.risk_tags.iter().find(|t| pol.deny_tags.contains(t)) {
            verb = Verb::Deny;
            reason = format!("policy hard-stop: {tag}");
        } else {
            verb = verb_for(ars, pol.thresholds);
            reason = Self::reason(verb, &dims);
            if dims.pressure >= pol.pressure_ceiling {
                let f = Verb::Defer;
                if f.severity() > verb.severity() { verb = f; reason = "pressure at ceiling (controller overloaded)".into(); }
            }
            if dims.resource >= pol.resource_ceiling {
                let f = Verb::Shape;
                if f.severity() > verb.severity() { verb = f; reason = "a budget is near exhaustion".into(); }
            }
        }

        self.ledger.append(&self.scope.name, verb.as_str(), ars, &pol.profile, &reason);
        Decision { verb, ars, profile: pol.profile.clone(), reason }
    }

    fn dominant(dims: &Dimensions) -> &'static str {
        let pairs = [("resource", dims.resource), ("risk", dims.risk),
                     ("pressure", dims.pressure), ("rate", dims.rate)];
        pairs.iter().fold(pairs[0], |best, &p| if p.1 > best.1 { p } else { best }).0
    }

    fn reason(verb: Verb, dims: &Dimensions) -> String {
        if verb == Verb::Allow { "within budget and policy".into() }
        else { format!("{} is the binding dimension", Self::dominant(dims)) }
    }
}
