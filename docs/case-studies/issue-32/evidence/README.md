# Evidence archive

This archive contains the intake snapshot and the Rust implementation and benchmark runs through the first package check. GitHub
timestamps and immutable commit/run IDs accompany the original
material. Raw evidence stays in Git and is excluded from the crate.

| Files | Contents |
| --- | --- |
| `trees-issue*.json`, `trees-pr-initial.json` | Rust issue and initial draft PR metadata. The issue had no comments or registered sub-issues at intake. The draft had no conversation, inline comments, or reviews at intake. |
| `collections-*.json`, `collections-pr-116.patch.gz` | Upstream issue, issue comments, full PR patch, commits, PR conversation, inline comments and reviews, plus machine-readable benchmark data. |
| `doublets-*.json`, `doublets-pr-592.patch.gz` | Original C# incident, issue comments, full linked fix patch, commits and all three types of review discussion. |
| `*-workflow-runs.json`, `workflow-logs/*.zip` | Run manifests and GitHub's log ZIPs, including failed, cancelled and passing runs from the three related branch snapshots and the manually dispatched benchmark runs. |
| `*-benchmark-artifacts.json`, `artifacts/*.zip` | Artifact manifests and all five downloadable artifacts from the linked manual benchmark runs, including raw C#, C++, shared-endpoint, and Rust reports. |
| `session-*.txt.gz` | Four public session transcripts linked by the upstream issue or PR. The filenames contain the IDs from the original Gists. |
| `workflow-log-gaps.tsv` | Seven skipped Data.Doublets auto-merge runs and the superseded Rust PR run for which GitHub supplied no log contents. |

The three run manifests record 129 runs. There are 121 workflow log
ZIPs and five benchmark ZIPs, all checked for archive integrity. The
[local logs](../logs/) contain the Rust reproductions, coverage and
benchmark measurements. The newer [Rust PR checks](https://github.com/linksplatform/trees-rs/pull/33/checks)
track implementation verification at their corresponding commit IDs.

List the files in a workflow archive before reading a log. Large logs
can be read in 1,500-line chunks.

```sh
unzip -l workflow-logs/Collections.Methods-46286804982.zip
unzip -p workflow-logs/Collections.Methods-46286804982.zip '3_test (linux-gcc-sanitizers-validation).txt' |
  nl -ba | sed -n '1,1500p'
gzip -dc collections-pr-116.patch.gz | sed -n '1,1500p'
```
