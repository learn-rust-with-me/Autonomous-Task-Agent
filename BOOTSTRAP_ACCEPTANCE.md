# Bootstrap v0.1.0 — Acceptance evidence

Repository: learn-rust-with-me/Autonomous-Task-Agent
Branch: feat/bootstrap-v0.1.0
PR: https://github.com/learn-rust-with-me/Autonomous-Task-Agent/pull/1
Validated source commit: 242a24dc7d0ba9fe85529bebe2f9c3dfcb7c6fde

## CI evidence

- [Push run 48102178811](https://github.com/learn-rust-with-me/Autonomous-Task-Agent/actions/runs/48102178811): all six jobs succeeded.
- [PR run 48102197264](https://github.com/learn-rust-with-me/Autonomous-Task-Agent/actions/runs/48102197264): all six jobs succeeded.
- Rust: 9 unit tests passed, intended baseline failure observed, scripted agent completed six steps, independent acceptance test passed, completed checkpoint resumed without modification.
- Cargo Audit: 144 packages scanned, no failing advisory reported.
- Cargo Deny: both workspaces reported advisories ok, bans ok, licenses ok, sources ok. Non-failing duplicate-package and unused-license allowances remain visible. See THIRD_PARTY_LICENSES.md for the scoped CA data license allowance pending owner review.
- Gitleaks: checksum verified; six commits scanned; no leaks found.
- Aggregate security-gate: succeeded.

## Lockfile provenance

Artifact: [resolved-cargo-locks #16185952257](https://github.com/learn-rust-with-me/Autonomous-Task-Agent/actions/runs/48102197264/artifacts/16185952257)
ZIP bytes: 35049
ZIP SHA-256 (independently verified): d5b7c8589b0407fdff2a5e81380782bd9cc97817252bf868ddde202ade41c829

| File | Packages | SHA-256 | Git blob |
|---|---:|---|---|
| Cargo.lock | 144 | 555a93114a669cdccd8137c3fa975f2210f56368c760489dbb4bef9913b72d11 | 7dd63eb679f5258224b314d2d0671f0955206ce8 |
| demo-workspace/Cargo.lock | 1 | 479e8f9c617d77bf7c6faa25c27c44e942b41a2f605c012b5dc7c5f3c6fdb3b0 | 382c9f2598f590c3598024dedbfd8331b1dc9fa5 |

Both lockfiles were extracted from the verified ZIP, parsed as TOML format 4, checked for expected root packages and dependencies, crates.io sources, 64-character registry checksums, duplicate package identities and matched Git blob hashes before commit. No lockfile was manually synthesized. Registry checksum authenticity is additionally enforced by Cargo during dependency retrieval.

## Final gate

- [x] Baseline security gate on 242a24d.
- [x] Artifact provenance and exact file contents verified.
- [x] Strict CI configuration and lockfiles included in this follow-up commit.
- [ ] Fresh push/PR CI passes on the follow-up commit.
- [ ] Owner reviews the PR and scoped license allowance.

No merge or release without owner approval. No branch protection/ruleset changes were made. The scripted demo is not proof of an actual LLM's ability to fix arbitrary tasks, and the agent is not an OS sandbox.
