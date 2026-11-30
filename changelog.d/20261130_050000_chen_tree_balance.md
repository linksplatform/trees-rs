---
bump: minor
---

### Fixed

- Run Chen's size-bound maintenance after every iterative insertion and removal, including removal of a node with two children.
- Leave storage intact for missing, duplicate, and equivalent-key edits.

### Added

- Recursive insertion and removal, a height-bound query, and in-place complete rebuilding for legacy indexes.
- A reproducible balance regression and benchmarks for the tree and circular-list variants.
