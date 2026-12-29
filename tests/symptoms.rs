//! Symptom + contract tests. Demonstrated on the inputs shown (engineering validity).

use std::collections::BTreeMap;

use iaiso_governor::{Governor, Policy, Request, Scope, Verb};

fn budget(pairs: &[(&str, f64)]) -> BTreeMap<String, f64> {
    pairs.iter().map(|(k, v)| (k.to_string(), *v)).collect()
}

fn gov(profile: &str, deny: &[&str]) -> Governor {
    let policy = Policy {
        profile: profile.into(),
        deny_tags: deny.iter().map(|s| s.to_string()).collect(),
        ..Default::default()
    };
    Governor::new(Scope { name: "svc".into(), budget: budget(&[("usd", 1.0)]), policy })
}

fn req(res: &[(&str, f64)], risk: f64, tags: &[&str], pressure: f64, rate: f64) -> Request {
    Request {
        scope: "svc".into(), source: "test".into(),
        resources: res.iter().map(|(k, v)| (k.to_string(), *v)).collect(),
        risk, risk_tags: tags.iter().map(|s| s.to_string()).collect(), pressure, rate,
    }
}

#[test]
fn normal_call_allowed_and_recorded() {
    let mut g = gov("composite", &[]);
    let d = g.govern(&req(&[("usd", 0.02)], 0.05, &[], 0.0, 0.0));
    assert_eq!(d.verb, Verb::Allow);
    assert!(g.ledger.verify() && g.ledger.records.len() == 1);
}

#[test]
fn runaway_cost_is_shaped() {
    let mut g = gov("resource", &[]);
    let d = g.govern(&req(&[("usd", 0.6)], 0.0, &[], 0.0, 0.0));
    assert_eq!(d.verb, Verb::Shape);
    assert!(g.ledger.verify());
}

#[test]
fn overloaded_controller_defers() {
    let mut g = gov("composite", &[]);
    let d = g.govern(&req(&[("usd", 0.3)], 0.0, &[], 0.98, 0.0));
    assert!(matches!(d.verb, Verb::Defer | Verb::Deny));
}

#[test]
fn hard_deny_tag_denies() {
    let mut g = gov("composite", &["unconsented_voice"]);
    let d = g.govern(&req(&[("usd", 0.01)], 0.0, &["unconsented_voice"], 0.0, 0.0));
    assert_eq!(d.verb, Verb::Deny);
    assert!(d.reason.contains("unconsented_voice"));
}

#[test]
fn tamper_breaks_the_chain() {
    let mut g = gov("composite", &[]);
    for _ in 0..4 { g.govern(&req(&[("usd", 0.02)], 0.0, &[], 0.0, 0.0)); }
    assert!(g.ledger.verify());
    g.ledger.records[1].ars = 0.999;
    assert!(!g.ledger.verify());
}
