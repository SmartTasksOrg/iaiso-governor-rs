//! iaiso-governor (Rust) -- the controller-level / edge build of the universal
//! governor core. One throttle, one resource-alignment score, one hash-chained
//! evidence trail, no external dependencies. Semantics match the Python reference.

pub mod sha256;
pub mod score;
pub mod decision;
pub mod evidence;
pub mod governor;

pub use decision::{verb_for, Decision, Verb, DEFAULT_THRESHOLDS};
pub use evidence::{Ledger, Record, GENESIS};
pub use governor::{Governor, Policy, Request, Scope};
pub use score::{clamp01, resource_index, score, Dimensions, DIMENSIONS};
