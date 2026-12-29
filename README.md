# iaiso-governor (Rust)

The **controller-level / edge** build of the universal governor core — the same
measure → score → decide → throttle → record primitive as the
[Python reference](https://github.com/SmartTasksOrg/iaiso-governor), in a
**dependency-free** Rust crate suitable for device agents and embedded/edge contexts.

```rust
use std::collections::BTreeMap;
use iaiso_governor::{Governor, Policy, Request, Scope, Verb};

let mut budget = BTreeMap::new();
budget.insert("usd".into(), 1.0);
let mut gov = Governor::new(Scope {
    name: "agent-pool".into(),
    budget,
    policy: Policy { profile: "resource".into(), ..Default::default() },
});

let mut req = Request { scope: "agent-pool".into(), ..Default::default() };
req.resources.insert("usd".into(), 0.6);

let d = gov.govern(&req);
assert_eq!(d.verb, Verb::Shape);
assert!(gov.ledger.verify());        // every decision is on the hash chain
```

## Why Rust here

The governor is meant to live **at controller points** — network-device agents,
edge gateways, firmware-adjacent services — where a memory-safe systems language with
no runtime and no dependencies is the right fit. This crate pulls in **zero** external
crates (SHA-256 is implemented in-tree and verified against the FIPS 180-4 test
vectors), so it builds small (`opt-level="z"`, LTO) and ports toward `no_std`.

## Parity with the reference

Dimensions (`resource/risk/pressure/rate`), profiles
(`composite/resource/rate/energy`), thresholds `(0.50, 0.75, 0.90)`, the hard
per-dimension ceilings, and the four verbs all match the Python core. Each ledger
verifies its **own** chain; cross-language chain interop is out of scope (the canonical
record body differs by design).

## Build & test

```bash
cargo test            # unit (incl. SHA-256 vectors) + symptom/contract tests
cargo build --release
```

## License

Apache-2.0.
