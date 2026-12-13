# estate-engine-core (lib `engine_core`)

The estate's platform-neutral IO engine contract: the `Engine` trait,
completion tokens (`Token`, `Op`), the registered-buffer pool
(`BufferPool`) and IO vectors (`IoVec`). Extracted from `uring-kit` so
wasm engines no longer have to route around a Linux FFI crate.

Implementations: `uring-kit` (`UringEngine`, `MioEngine` on Linux),
`exec-driver` (the WASI file engine on wasm).

No syscalls, no unsafe: types and contracts only. Builds on every target
including `wasm32-unknown-unknown` and `wasm32-wasip1`.
