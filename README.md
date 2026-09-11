# Njörðr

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
