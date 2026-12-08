# Roadmap

| Phase | Deliverable | Gate |
|---|---|---|
| v0.1.0 | CLI, checkpoint, policy, deterministic demo, CI | Unit tests, demo, audit, deny, gitleaks, security-gate, PR review |
| v0.2.0 | SQLite task queue, leases, cancellation and retry budgets | Recovery and concurrency tests |
| v0.3.0 | GitHub adapter: branch, commit, push, PR and CI feedback | Least-privilege credentials, isolated worktree and integration tests |
| v0.4.0 | Multi-agent planning, verification and security review | Independent evidence and loop limits |
| v0.5.0 | Iced dashboard and MCP interface | Authentication, permissions and integration tests |
| v1.0.0 | Production isolation, telemetry, deployment | Threat model and operational runbook |

Current status: commit 242a24d passed all six jobs on runs 48102178811 and 48102197264. Verified Cargo.lock files are committed in the follow-up change; strict locked CI and final review are pending. See BOOTSTRAP_ACCEPTANCE.md. Require explicit owner approval before merge or release.
