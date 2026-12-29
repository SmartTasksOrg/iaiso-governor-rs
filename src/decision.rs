//! The four verbs and the bands that map an ARS onto them.

use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verb { Allow, Shape, Defer, Deny }

impl Verb {
    pub fn as_str(&self) -> &'static str {
        match self { Verb::Allow => "allow", Verb::Shape => "shape",
                     Verb::Defer => "defer", Verb::Deny => "deny" }
    }
    /// Severity order for escalation (Allow < Shape < Defer < Deny).
    pub fn severity(&self) -> u8 {
        match self { Verb::Allow => 0, Verb::Shape => 1, Verb::Defer => 2, Verb::Deny => 3 }
    }
    pub fn max(self, other: Verb) -> Verb {
        if other.severity() > self.severity() { other } else { self }
    }
}

impl fmt::Display for Verb {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result { write!(f, "{}", self.as_str()) }
}

/// (shape, defer, deny) upper edges of the allow/shape/defer bands.
pub const DEFAULT_THRESHOLDS: (f64, f64, f64) = (0.50, 0.75, 0.90);

pub fn verb_for(ars: f64, thresholds: (f64, f64, f64)) -> Verb {
    let (t1, t2, t3) = thresholds;
    if ars < t1 { Verb::Allow }
    else if ars < t2 { Verb::Shape }
    else if ars < t3 { Verb::Defer }
    else { Verb::Deny }
}

#[derive(Clone, Debug)]
pub struct Decision {
    pub verb: Verb,
    pub ars: f64,
    pub profile: String,
    pub reason: String,
}

impl Decision {
    pub fn allowed(&self) -> bool { self.verb == Verb::Allow }
}
