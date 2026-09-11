//! The shell. This cut has no store, no ports, and no world, and says so
//! rather than pretending: a daemon earns its process when the engine has a
//! step function to drive and a store to persist. Until then the binary
//! exists so the engine/shell split is a workspace fact, not a plan.

fn main() -> anyhow::Result<()> {
    anyhow::bail!(
        "njordr {}: no world configured; the engine has a state document and no step function yet (see docs/architecture/njordr.md)",
        env!("CARGO_PKG_VERSION")
    )
}
