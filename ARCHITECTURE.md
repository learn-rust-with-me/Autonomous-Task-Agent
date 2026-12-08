# Architecture v0.1.0

The CLI reads an operator-owned config outside the task workspace and locks a state file. Each iteration obtains a typed action from the model or a deterministic script, validates policy, executes the action and persists an event. The model sees the goal, plan and recent bounded observations. The host, not the model, decides whether configured checks succeeded.

```mermaid
flowchart TD
  A[Goal and acceptance checks] --> B[Validate config and lock state]
  B --> C[Choose next typed action]
  C --> D[Enforce policy]
  D --> E[Execute action]
  E --> F[Persist evidence and checkpoint]
  F --> G{Terminal condition?}
  G -->|No| C
  G -->|Yes| H[Completed, blocked, approval or step limit]
```

## Trust boundaries
Configuration and scripts are trusted operator input outside the workspace. Model output, files and logs are untrusted data. Checks can execute project code: an OS sandbox is still required. Locking is per state path, not a global workspace lock. Remote providers may receive source/logs; review sensitivity and endpoint before enabling. GitHub changes use a separate authorized workflow; they are not a runtime feature of v0.1.0.

## Completion
Finish reruns configured checks. A zero exit code establishes only that those checks passed, not all natural-language requirements. Missing checks require manual review. Step budget is cumulative. This is not production isolation or exactly-once execution.
