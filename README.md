# Njörðr

> **Parked, 2026-11-27.** Superseded by the Aetheria living-world economy (GameCult/Aetheria, campaign `aetheria-living-world`, ruling `living-world-supersedes-njordr`). Its core ideas, a pure deterministic step, prices from committed state and one stock owner, are invariants of that economy. Delvehold reuses Aetheria's engine. This repository is archived and kept for reference; nothing consumes it.

The GameCult economy daemon. One economy for Aetheria and Delvehold, in
which every item is the product of a supply chain, materials fill roles at
different trade-offs, prices are a pure function of committed state, and the
economy both produces from player choices and reacts to them.

Njörðr is two things. The engine (`crates/njordr-engine`) is a pure,
deterministic step function over a state document and a stream of typed
events; it does no I/O and is embedded in the Aetheria client for
single-player. The shell (`crates/njordr`) is the daemon around it: store,
discovery, ports, lifecycle.

The specification is [`docs/architecture/njordr.md`](docs/architecture/njordr.md).
The map and next action are in [`state/map.yaml`](state/map.yaml).

```bash
cargo test
```
