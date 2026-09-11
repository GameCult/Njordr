# Njörðr Instructions

Njörðr is the GameCult economy daemon: one economy organ serving Aetheria
and Delvehold, owning the economy whole. The specification is
`docs/architecture/njordr.md` and it is the authority for what this
repository builds; when code and spec disagree, say so and fix the one that
is wrong, never route around it.

## Shape

- `crates/njordr-engine`: the pure, deterministic step function over a state
  document and a stream of exogenous events. No I/O, no environment, no
  ports, no clock of its own, no knowledge of the shell. Every input reaches
  it as one typed event it cannot attribute. This crate is embedded in the
  Aetheria client over a C ABI, so nothing may enter it that cannot be
  compiled there.
- `crates/njordr`: the shell. Lifecycle, the CultCache store per world,
  CultMesh discovery and the Eve composition graph, the Ghostlight consumer
  port, the game-host command port. It feeds the engine and persists what it
  returns. It holds no opinion about a price.

## Rules the spec makes non-negotiable

- Prices, product properties, rarity, and quality are derived, never stored.
- Lots are conserved; provenance is permanent and acyclic.
- A property is a vector over authored dimensions, never a scalar quality.
- A recipe names roles, never materials; a role is filled by any lot that
  meets it.
- The engine owns no trader and no maker; it executes authored policy.
- Fixtures before engine: a capability lands with the fixture that proves
  it, and the catalog is validated by replay, not by reading.

## Canonical state

- `state/map.yaml` is the human-readable project map and carries the next
  action.
- Evidence and scratch surfaces follow when there is enough of a body to
  need them; do not create them ceremonially.

## Session bootstrap

1. Read `state/map.yaml` and `docs/architecture/njordr.md`.
2. Run `cargo test` and read the result line.
3. Restate the next action from the map before editing.

Build and prove on the host the artifact runs on: the daemon on Linux
through the deploy path's builder, the engine's embedding on the Unity
target. A Windows compile is where the shell is, not where the artifact
runs.
