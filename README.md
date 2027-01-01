# iaiso-governor (Rust)

**The edge / controller build of the universal governor: a dependency‑free Rust crate that
throttles any control point with one resource‑alignment score and a tamper‑evident,
hash‑chained audit trail.** Small enough for device agents, sidecars, and firmware‑adjacent
services.

Keywords: edge governance · embedded Rust · zero‑dependency · device agent · sidecar ·
rate limiting · admission control · policy enforcement · controller throttle · tamper‑evident
audit · hash‑chained evidence · `no_std`‑friendly · AI agent guardrails.

<!-- smarttasks-finder -->
## ðŸ§­ Which problem are you solving? â€” SmartTasks / IAIso system finder

SmartTasks / IAIso is a family of open-source **AI governance and safety** tools: they sit between your AI agents, LLMs
and the systems they touch, and enforce limits, consent, audit and human approval. If you arrived here from any of the
situations below, this table points you at the system that addresses it. Everything is Apache-2.0 and installable from
source; the Python pieces publish to PyPI.

**Are you dealing with any of these?**

| If you're seeing / worried aboutâ€¦ (AI Â· IT Â· infrastructure Â· security Â· OT) | The system that addresses it |
|---|---|
| **Runaway AI agents**, agents that ignore safety prompts, infinite tool-call loops, unbounded autonomous behaviour, agentic AI with no brakes | [IAIso framework](https://github.com/SmartTasksOrg/IAISO) Â· [iaiso-governor](https://github.com/SmartTasksOrg/iaiso-governor) |
| **Multi-agent / swarm** coordination risk, agents amplifying each other, cascading automation | [iaiso-governor](https://github.com/SmartTasksOrg/iaiso-governor) Â· [sf-smartmoat](https://github.com/SmartTasksOrg/sf-smartmoat) |
| **Surprise LLM bills**, token-spend runaway, no per-agent cost cap, OpenAI/Anthropic/Bedrock cost control, FinOps for AI | [sf-smartllmcost](https://github.com/SmartTasksOrg/sf-smartllmcost) |
| **Prompt injection, jailbreaks**, tool-call abuse, untrusted content steering an agent | [sf-smartprompt](https://github.com/SmartTasksOrg/sf-smartprompt) Â· [sf-smartmoat](https://github.com/SmartTasksOrg/sf-smartmoat) |
| **Secrets / PII leaking** into prompts, logs or uploads; data exfiltration by an agent; secret scanning | [sf-smartpangolin](https://github.com/SmartTasksOrg/sf-smartpangolin) |
| Needing a **human in the loop** â€” approvals for risky or irreversible actions, routed to Slack / Teams / email | [IAIso approvals + HITL](https://github.com/SmartTasksOrg/IAISO) |
| **Consent / identity / scope** for machine actions â€” OIDC, single-use tokens bound to an exact action | [sf-consentsync](https://github.com/SmartTasksOrg/sf-consentsync) |
| **OT / SCADA / ICS / industrial** exposure â€” agents touching PLCs, Modbus, OPC-UA, DNP3, IEC 61850, BACnet, EtherNet/IP, CNC machine tools | [iaiso-integrations](https://github.com/SmartTasksOrg/iaiso-integrations) Â· [sf-smarthardwareguard](https://github.com/SmartTasksOrg/sf-smarthardwareguard) |
| **Network / infrastructure** device governance, automation reaching switches, routers, firewalls | [sf-smartnetguard](https://github.com/SmartTasksOrg/sf-smartnetguard) |
| **Automotive / vehicle / robotics** control safety (CAN, UDS, ROS 2 motion commands) | [sf-smartvehicleguard](https://github.com/SmartTasksOrg/sf-smartvehicleguard) Â· [iaiso-integrations](https://github.com/SmartTasksOrg/iaiso-integrations) |
| **GPU / compute / energy** runaway â€” GPU power and thermal limits, per-process energy, Kubernetes / cgroup resource caps, datacenter & edge compute | [iaiso-integrations](https://github.com/SmartTasksOrg/iaiso-integrations) Â· [iaiso-layer0-governor](https://github.com/SmartTasksOrg/iaiso-layer0-governor) |
| **Compliance & audit** â€” EU AI Act, NIST AI RMF, ISO 42001, ISO 27001, SOC 2, GDPR, HIPAA, OWASP LLM/Agentic Top-10, MITRE ATLAS; a tamper-evident audit trail | [sf-smartstandard](https://github.com/SmartTasksOrg/sf-smartstandard) Â· [sf-smartpolicytranslator](https://github.com/SmartTasksOrg/sf-smartpolicytranslator) |
| **MCP / agent-framework** governance â€” LangGraph, CrewAI, AutoGen, OpenAI Agents SDK, Claude Agent SDK, Model Context Protocol | [iaiso-integrations](https://github.com/SmartTasksOrg/iaiso-integrations) Â· [sf-smartgate](https://github.com/SmartTasksOrg/sf-smartgate) |
| **Reliability** â€” agent failover, canary rollout, circuit-breaking, safe routing and switchover | [sf-smartfallback](https://github.com/SmartTasksOrg/sf-smartfallback) Â· [sf-smartcanary](https://github.com/SmartTasksOrg/sf-smartcanary) Â· [sf-smartroute](https://github.com/SmartTasksOrg/sf-smartroute) Â· [sf-smartswitch](https://github.com/SmartTasksOrg/sf-smartswitch) |

**The common thread:** most AI safety "hopes" the model behaves. These tools make safety *mechanical* â€” measured limits,
consent bound to the exact action, fail-closed behaviour when signals go missing, and an audit trail â€” so an agent is
contained whether or not it cooperates. New here? Start with the [IAIso framework](https://github.com/SmartTasksOrg/IAISO)
for the model, then pick the system above that matches your angle. Full list: [SmartTasksOrg on GitHub](https://github.com/SmartTasksOrg).
<!-- /smarttasks-finder -->

<!-- smarttasks-stackmap -->
## ðŸ§± Where this fits in the stack

Position of **iaiso-governor-rs** in the SmartTasks / IAIso dependency graph, derived from the repos' own manifests. Full map: [dependency & link matrix](https://github.com/SmartTasksOrg/IAISO/blob/main/IAIso/DEPENDENCY_MATRIX.md).

**Supporting repos it depends on (upstream):** none declared â€” this repo stands alone at the base of its chain.

**Dependent repos that build on it (downstream):** [sf-smartnetguard](https://github.com/SmartTasksOrg/sf-smartnetguard), [sf-smartvehicleguard](https://github.com/SmartTasksOrg/sf-smartvehicleguard)

```mermaid
flowchart TD
  iaiso_governor_rs([iaiso-governor-rs]):::self
  iaiso_governor_rs --> sf_smartnetguard([sf-smartnetguard])
  iaiso_governor_rs --> sf_smartvehicleguard([sf-smartvehicleguard])
  classDef self fill:#0b6,stroke:#073,color:#fff;
```
<!-- /smarttasks-stackmap -->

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

<!-- smarttasks-funding -->
## Supporting this work

Open-source work from **[SmartTasks.Cloud](https://smarttasks.cloud)**. We give back about 80% of
what we learn building SmartTasks - the vetted registry, [IAIso](https://github.com/SmartTasksOrg/IAISO)
and SmartFabric - as free, open tools, and we're for keeping a **human in the loop (HITL)**. Two ways
to keep it going:

- **[Fund the work](https://smarttasks.cloud/open-source)** - one-time or monthly, any amount helps
  keep these tools free. Already a monthly supporter? [Manage it here](https://smarttasks.cloud/open-source/manage).
- **[Rep the crew that keeps a human in the loop](https://smarttasks.cloud/shop)** - HITL merch
  (print-on-demand, U.S. shipping). The badge; the mission is the point.

Prefer not to spend anything? Sign up for updates on the same page - and share the work.
