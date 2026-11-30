# Issue #32 · Size-balanced trees in Rust

A hot/cold insertion sequence breaks Chen's invariant on crates.io
`platform-trees` 0.3.4 after the eleventh insertion. An independent
deletion sequence breaks it on the thirteenth removal from a complete
tree. Both failures trace to the old iterative algorithm, which
rotated while descending and skipped maintenance on the subtrees
that rotations changed. [Rust issue](https://github.com/linksplatform/trees-rs/issues/32) · [Fix and verification](https://github.com/linksplatform/trees-rs/pull/33)

## Timeline

Times are UTC. The C# and C++ measurements come from the linked
investigations. The Rust measurements below were reproduced separately.

| Time | Event and evidence |
| --- | --- |
| 2026-11-25 10:55 | Data.Doublets reported that updates sharing one endpoint got steadily slower on its C# united store. Its example measured 20 µs for the first 1,000 updates and 184 µs for the last 1,000 on the default index. The AVL and split-store baselines stayed shallow. [Data.Doublets #577](https://github.com/linksplatform/Data.Doublets/issues/577) |
| 2026-11-28 09:13 | A maintainer requested a depth regression and a report against the tree library. [Data.Doublets comment](https://github.com/linksplatform/Data.Doublets/issues/577#issuecomment-7237094676) |
| 2026-11-29 06:44 | Data.Doublets PR #592 reproduced height 1,992 for 4,097 records in the united store's default source index (bound 16). It also found that the explicit recursionless option selected the recursive tree. The PR used a local tree implementation pending the dependency release. [Data.Doublets #592](https://github.com/linksplatform/Data.Doublets/pull/592) |
| 2026-11-29 08:01–08:07 | Collections.Methods #115 catalogued four C# and C++ implementations. It reported heights 2,049 and 17 for 4,096 hot/cold inserts in C#, and 19 for 8,192 in C++. The recursive C++ delete-only reproduction left 12 nodes in a height-12 chain (bound 5). PR #116 proposed Chen maintenance and linear-time rebuilds. [Collections.Methods #115](https://github.com/linksplatform/Collections.Methods/issues/115) · [PR #116](https://github.com/linksplatform/Collections.Methods/pull/116) |
| 2026-11-29 08:10 | The hosted Data.Doublets shared-endpoint benchmark captured the incident workload. [Benchmark run](https://github.com/linksplatform/Data.Doublets/actions/runs/46241326037) |
| 2026-11-29 09:13–12:53 | Review specified the recursive reference algorithm, elimination of recursion from the iterative implementation, use of the known insertion path, 100% test coverage, minimum unnecessary rotations, opt-in instrumentation, benchmarking and publishing requirements. [Algorithm and CI](https://github.com/linksplatform/Collections.Methods/pull/116#issuecomment-7253618213) · [Inspection](https://github.com/linksplatform/Collections.Methods/pull/116#issuecomment-7254585350) · [Benchmark scope](https://github.com/linksplatform/Collections.Methods/pull/116#issuecomment-7256134215) |
| 2026-11-29 16:56 | The Collections.Methods hosted benchmark captured C# and C++ comparisons. The archive includes the original reports from both projects. [Benchmark run](https://github.com/linksplatform/Collections.Methods/actions/runs/46286800162) |
| 2026-11-29 16:56–20:33 | Collections.Methods validation caught a C++ allocator mismatch and workflow policy failures. The sanitizer log reports `alloc-dealloc-mismatch (operator new vs free)` at line 209 of `3_test (linux-gcc-sanitizers-validation).txt`. The C# and C++ validation runs succeeded at the final upstream head. [Failed C++ run](https://github.com/linksplatform/Collections.Methods/actions/runs/46286804982) · [Final C++ run](https://github.com/linksplatform/Collections.Methods/actions/runs/46307171251) · [Final C# run](https://github.com/linksplatform/Collections.Methods/actions/runs/46307171236) |
| 2026-11-30 04:54 | Collections.Methods merged PR #116 at `6debaab` and closed #115. [Merge commit](https://github.com/linksplatform/Collections.Methods/commit/6debaab803414123ec26e9b23b36ffc727f8f614) |
| 2026-11-30 05:01 | trees-rs #32 asked for a full Rust investigation, an archive, a repository-wide fix, and reports for affected projects. The Rust base already had two tree traits. Only the iterative trait provided mutation methods. [trees-rs #32](https://github.com/linksplatform/trees-rs/issues/32) · [Rust base trait before the fix](https://github.com/linksplatform/trees-rs/blob/b44b3700381b6619f4752566b5b838a09c876bd5/src/trees/recursive_size_balanced_tree.rs) |
| 2026-11-30 05:26 | The first Rust implementation push passed tests on all three operating systems. Hosted Clippy 1.100 flagged a test fixture's index loop (`needless_range_loop`, flattened log lines 2423–2448). The fixture now iterates the storage with `enumerate`. [Interim CI](https://github.com/linksplatform/trees-rs/actions/runs/46359627965) |
| 2026-11-30 05:27 | The Rust project reported the verified dependency and persisted-index impact to doublets-rs. The downstream library build passed with the pinned Git fix. [doublets-rs #99](https://github.com/linksplatform/doublets-rs/issues/99) |
| 2026-11-30 05:33–05:35 | The hosted manual dispatch produced the full Rust benchmark report. The PR checks passed on all three operating systems and reached 100% library line coverage on Rust 1.100.1. The package job then hit `rg: command not found` at line 5975 of its flattened log. The package check now uses standard `grep`. [Hosted benchmarks](https://github.com/linksplatform/trees-rs/actions/runs/46360357254) · [PR validation run](https://github.com/linksplatform/trees-rs/actions/runs/46360339002) |

## Root causes

| Implementation | Defect |
| --- | --- |
| Collections.Methods C# recursive | `attachCount` and `maintainThreashold` skipped every second insertion. Alternation aligned the skipped updates with the hot range. Deletion didn't call maintenance. [Upstream issue](https://github.com/linksplatform/Collections.Methods/issues/115) |
| Collections.Methods C++ recursive | Insertion used Chen's algorithm. The deletion path skipped maintenance, allowing the surviving spine to remain a chain. [Upstream issue](https://github.com/linksplatform/Collections.Methods/issues/115) |
| Collections.Methods C# and C++ recursionless | One pass made local rotation decisions and skipped repair of the rotated subtrees. [Upstream implementation and fix](https://github.com/linksplatform/Collections.Methods/pull/116) |
| trees-rs iterative insertion | The outer cases at lines 58–64 and 91–97 used the *child's* projected size, where Chen compares its *grandchild* with the sibling. The inner cases checked a grandchild, but prerequisite sizes and rotations were evaluated on descent. After the final insertion there was no unwind or scheduled repair of changed subtrees. [Rust insertion before the fix](https://github.com/linksplatform/trees-rs/blob/b44b3700381b6619f4752566b5b838a09c876bd5/src/trees/iterative_size_balanced_tree.rs#L44-L118) |
| trees-rs iterative deletion | Checking the projected size on descent missed downstream imbalances left by rotations. The two-child case recursively called `detach_core` for a replacement and transplanted it without maintaining the resulting root. Subtracting from an empty child before confirming membership could also underflow. An equivalent comparator key could remove a different node. [Rust deletion before the fix](https://github.com/linksplatform/trees-rs/blob/b44b3700381b6619f4752566b5b838a09c876bd5/src/trees/iterative_size_balanced_tree.rs#L122-L182) |
| trees-rs navigation | Extremum helpers read the child field of node zero when the supplied subtree was empty. That could invoke a caller accessor with an invalid index via `get_next` or `get_previous`. [Rust navigation before the fix](https://github.com/linksplatform/trees-rs/blob/b44b3700381b6619f4752566b5b838a09c876bd5/src/trees/recursive_size_balanced_tree.rs#L193-L225) |
| Persisted trees | Local maintenance assumes that the child subtrees satisfied the invariant before a single edit. Reopening links and sizes from the old algorithms preserves all existing violations, including any away from the next edit's path. [Upstream file-backed reproduction](https://github.com/linksplatform/Data.Doublets/pull/592) |

## Reproduction and measurement

Run the example with `cargo run --locked --example tree_balance`.
Pass `-- --verbose` to print one line per edit, including the root,
height, and any violating node. Tracing lives in this example. The test
fixture's rotation and size-read instrumentation wraps ordinary storage.

| Workload | Released `0.3.4` | Fixed |
| --- | --- | --- |
| Insert `1, 2049, 2, 2050, …, 2048, 4096` | Insert 11 (key 6) first breaks balance, at node 3. Final height 17 with a remaining violation. Bound 16. | All inserts preserve balance. Final height 13. |
| Seed a complete 31-node tree and delete `2, 6, 27, 8, 16, 1, 14, 10, 5, 26, 13, 7, 4` | Removing key 4 breaks balance at node 17. | Both implementations preserve balance at each edit and finish with the same links and sizes. |

The released run used a clean Cargo example project depending on
`platform-trees = "=0.3.4"`. It used the same example and storage
fixture. The deletion sequence was found by trying deterministic
permutations against independently built complete trees of at most
255 nodes, then keeping the first failing prefix. Running the two
integration checks on the release with their unchanged iterative calls
fails on nodes 3 and 17. Both checks pass on the fixed crate.
[Released example output](logs/released-reproduction.txt) · [Released regression failures](logs/released-regressions.txt) · [Fixed example output](logs/fixed-reproduction.txt)

The [README reference report](../../../README.md#reference-measurements)
records all benchmark rows for recursive and iterative trees, and
absolute and relative circular lists. On 10,000 hot/cold keys, the
reference run recorded 293 ns/update for the recursive tree and 254
ns/update for the iterative tree (0.869× elapsed time). They each used
240,056 bytes of backing storage and allocated zero heap bytes during
the measured operations. The fixed trees support ordered search. List
timings cover known-ID edits. Shuffled and descending orders are also
measured because the recurring hot/cold pattern is only one workload.
The report records elapsed time, a per-workload ratio, allocated bytes
and backing storage. Results depend on CPU, compiler, storage accessors
and key order. [Reference run](logs/benchmarks.md)

## Solutions considered

- **Chen maintenance and an in-place rebuild.** Let `s(x)` be subtree
  size, including its root. For a node with left child `L` and right
  child `R`, require `s(L) ≥ max(s(R.left), s(R.right))` and the mirror
  inequality. A deepest child at height `h − 1` contains a grandchild
  at height `h − 2`. Its sibling must have at least that grandchild's
  size. This gives the AVL minimum-node recurrence
  `m(h) = 1 + m(h − 1) + m(h − 2)` with `m(0) = 0` and `m(1) = 1`.
  The shared height helper uses that exact recurrence over all
  supported index widths. The recursive implementation repairs the
  two children and then the root in both directions after a rotation.
  The iterative implementation schedules these steps with LIFO
  storage. It skips reading a grandchild after insertion when the
  known path proves that its size stayed the same, unless a child
  rotated. Both variants take a two-child replacement from the larger
  subtree, with a right-side successor on ties. The code uses the
  existing storage accessor and rotation hooks. [Upstream algorithm](https://github.com/linksplatform/Collections.Methods/pull/116)
- **Day–Stout–Warren for existing storage.** Reuse the rotations to
  make a vine, create the bottom level, and compress the remainder
  into a complete tree. Every rotation preserves order, node IDs and
  accurate sizes. The transformation runs in linear time and fixed
  extra space. Edits abort their pre-mutation traversal and retry
  after rebuilding if a successful search or replacement path must
  exceed the height bound. An explicit rebuild on opening old data
  also covers shallow and off-path violations. A valid tree never
  triggers this fallback. [Stout and Warren, *Tree Rebalancing in
  Optimal Time and Space*](https://web.eecs.umich.edu/~qstout/pap/CACM86.pdf)
- **Other balanced structures.** Rust's `BTreeSet` provides sorted
  lookup and mutation with nodes that store multiple keys and own
  their storage. `intrusive-collections`' red-black tree supports
  caller-embedded links, but would replace the two existing index
  fields with its pointer-based link and need an adapter for each
  layout. `orbtree` is a C++ order-statistic red-black tree with
  compact integer-indexed variants and subtree weights, a useful
  design comparison. Its color and weight layout would change the
  persisted representation and introduce a foreign implementation
  into the Rust crate. All three would require consumer migration
  beyond the problem here. [Rust BTreeSet](https://doc.rust-lang.org/std/collections/struct.BTreeSet.html) · [intrusive-collections](https://github.com/Amanieu/intrusive-rs) · [orbtree](https://github.com/dkondor/orbtree)

## Requirements and verification

| Requirement | Implementation and verification |
| --- | --- |
| Archive issue history, logs and related data. Review all feedback and research existing solutions. | This report describes the timeline, causes and options. [Evidence index](evidence/README.md) |
| Correct all mutation paths, provide original recursive maintenance and fully iterative maintenance, use the known direction where safe. | A shared rotation decision and independent traversal implementations. Tests compare every intermediate link, size and tracked rotation, enumerate all 40,320 eight-node insertion orders and 322,560 first deletions, and cover ordered and interleaved churn. [Regression tests](../../../tests/tree_balance_tests.rs) |
| Test balance, height and unnecessary rotations without instrumentation in default storage. | Tests check Chen's invariant, ordering and sizes at every node, the exact AVL height bound, and a complete breadth-first insertion with zero rotations. A plain BST supplies a control for inserts that should need no rotations. The decorator checks that both implementations rotate identically and the iterative implementation reads fewer sizes on its insertion workload. [Regression tests](../../../tests/tree_balance_tests.rs) |
| Preserve node identities, layout and other valid behavior. Guard non-members and aliases. | Existing entry points and storage hooks stay available. Both edits reject aliases and missing nodes without changing even a legacy tree. Removed nodes are cleared, navigation handles empty subtrees, and tests exercise all 255 nonzero IDs with `u8`. [Regression tests](../../../tests/tree_balance_tests.rs) |
| Repair old data in linear time with constant auxiliary space. | A complete-tree rebuild preserves IDs, order and exact sizes. Tests compare canonical complete shapes for both vine directions for sizes 0–128, and exercise deep insert, delete and replacement paths on a 128 KiB stack. [Regression tests](../../../tests/tree_balance_tests.rs) |
| Test PRs and the default branch and enforce 100% coverage. | CI tests Linux, macOS and Windows and enforces 100% instrumented library line coverage on Linux. The local Rust 1.99.0 run reports 700/700 instrumented lines. The hosted Rust 1.100.1 run reports 656/656 with its coverage map. Doctests pass separately. [CI workflow](../../../.github/workflows/ci.yml) · [Local coverage report](logs/coverage.txt) · [Doctests](logs/doc-tests.txt) |
| Run benchmarks manually, measure speed and memory across the repository and show results in the package. | A dependency-free harness covers the four concrete mutating traits, with the other traits supplying accessors. The full table is checked into the crate README, which describes capacity and scratch space. CI compares the published README table against the recorded output and smoke-tests the harness. [Manual benchmark workflow](../../../.github/workflows/ci.yml) · [README comparison](../../../README.md#performance-and-capacity) |
| Prepare trusted publishing and retain backward-compatible authentication. | Only main-branch publish jobs request OIDC and try crates.io authentication first. Existing Cargo token secrets are fallbacks. The normal changelog fragment drives the automated release version. A publishing run requires a crate owner to register `linksplatform/trees-rs` and `ci.yml` as a trusted publisher on crates.io, or an existing Cargo token secret. [Release workflow](../../../.github/workflows/ci.yml) · [crates.io trusted publishing](https://crates.io/docs/trusted-publishing) |
| Report affected projects with a reproducer, workaround and suggested code change. | Collections.Methods and Data.Doublets already track the C# and C++ faults. The Rust downstream locks the affected version and delegates both source and target mutations to it. The new report supplies a pinned dependency reproducer, a verified pinned Git dependency workaround, and index-level regression and migration suggestions. [Collections.Methods #115](https://github.com/linksplatform/Collections.Methods/issues/115) · [Data.Doublets #577](https://github.com/linksplatform/Data.Doublets/issues/577) · [doublets-rs #99](https://github.com/linksplatform/doublets-rs/issues/99) |

The maintainer's pipeline, engineering and architecture guidance
informed the test gate, scheduled maintenance continuations, test-only
decoration, and use of existing storage primitives. The explicit
rebuild is part of the public tree API so consumers can reuse
the existing rotation logic. [Pipeline template](https://github.com/link-foundation/csharp-ai-driven-development-pipeline-template) · [Engineering guidance](https://github.com/link-assistant/hive-mind/blob/main/docs/BEST-PRACTICES.md) · [Architecture principles](https://github.com/link-foundation/code-architecture-principles)
