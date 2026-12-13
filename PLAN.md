# PLAN: engine-core ledger

| ID | Milestone | Status | Evidence |
|---|---|---|---|
| E0 | Contract extracted from uring-kit (Engine, Token, BufferPool, IoVec) | done | 11 unit tests; both wasm targets build; published `estate-engine-core` 0.1.0 |
| E1 | uring-kit 0.2 depends on it | **doing** | uring-kit branch `feat/engine-core`: 7 suites pass; merges when the concurrent session's release commits land on main |
| E2 | exec-ops split in executor-kit | todo | docs/modularization.md |
| E3 | WasiEngine in exec-driver | todo | natively testable on Linux |
| E4 | Publish gates | todo | after uring-kit 0.2 |

## Resume block

Next action: E1 (uring-kit depends on engine-core).
