# iaiso-governor (Rust)

**The edge / controller build of the universal governor: a dependency‑free Rust crate that
throttles any control point with one resource‑alignment score and a tamper‑evident,
hash‑chained audit trail.** Small enough for device agents, sidecars, and firmware‑adjacent
services.

Keywords: edge governance · embedded Rust · zero‑dependency · device agent · sidecar ·
rate limiting · admission control · policy enforcement · controller throttle · tamper‑evident
audit · hash‑chained evidence · `no_std`‑friendly · AI agent guardrails.

## The problem

Governance usually lives in the cloud, but the place that most needs a throttle is often the
**controller** — a network‑device agent, an edge gateway, a resource‑constrained service —
where you can't ship a heavy runtime or a tree of dependencies, and where you still need a
verifiable record of why each action was allowed or blocked.

## What it is

The same measure → score → decide → throttle → record primitive as the
[Python reference core](https://github.com/SmartTasksOrg/iaiso-governor), in a Rust crate
that pulls in **zero external crates** — SHA‑256 for the evidence chain is implemented
in‑tree and verified against the FIPS 180‑4 test vectors. It builds small
(`opt-level="z"`, LTO) and ports toward `no_std`.

## Who it's for

- **Edge / embedded engineers** putting an admission gate on a constrained device.
- **Network / infra teams** embedding a governor inside a Go/Rust device agent (see
  `sf-smartnetguard`).
- Anyone who wants the governor contract with **no supply‑chain surface** beyond `std`.

## Quick start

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

```bash
cargo test            # unit (incl. SHA-256 vectors) + symptom/contract tests
cargo build --release
```

## Parity with the reference

Dimensions (`resource/risk/pressure/rate`), profiles (`composite/resource/rate/energy`),
thresholds `(0.50, 0.75, 0.90)`, the hard per‑dimension ceilings, and the four verbs all
match the Python core. Each ledger verifies its **own** chain; cross‑language chain interop
is out of scope by design.

## Honesty / limitations

Composed in a single working session, not through a governed multi‑round pipeline. Tests
demonstrate the control firing **on the inputs shown** — engineering validity, not a
field‑efficacy claim.

## Related — the SmartFamily governance stack

- **[iaiso-governor](https://github.com/SmartTasksOrg/iaiso-governor)** — Python reference core.
- **iaiso-governor-rs** (this repo) — Rust edge / controller build.
- **[sf-smartnetguard](https://github.com/SmartTasksOrg/sf-smartnetguard)** — network device
  governance (gNMI / NETCONF, multivendor).
- **[sf-smartvehicleguard](https://github.com/SmartTasksOrg/sf-smartvehicleguard)** —
  automotive governance (UNECE R155/R156, ISO/SAE 21434).

## License

Apache-2.0.
