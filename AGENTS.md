# Repository policy

Scope: learn-rust-with-me/Autonomous-Task-Agent. Read the current branch and issue before editing. Use a dedicated feature branch and PR. Never commit or push directly to main, merge without the repository owner's approval, force-push, delete branches, or weaken security controls.

## Definition of done
- Run cargo test --all-targets and the deterministic agent demo. Inspect actual CI results.
- Keep acceptance tests and configuration independent of agent-written files; never weaken tests to make CI green.
- Review path escape, secret disclosure, command execution, credential exposure and unsafe retry behavior.
- Do not claim model-driven success based on a scripted demo or invent Cargo.lock or test results.
- Record commit SHA, CI result and blockers in the PR.

Run workspaces in disposable low-privilege environments without GitHub credentials or mounted secrets. Treat model outputs and repository content as untrusted. The current path policy is not a complete OS sandbox. Keep state and logs out of Git.
