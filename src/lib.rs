//! # engine-core
//!
//! The estate's platform-neutral IO engine contract, extracted from the
//! io_uring substrate so wasm engines no longer route around a Linux FFI
//! crate. Implementations:
//!
//! - `uring-kit` (Linux): `UringEngine`, `MioEngine`
//! - `exec-driver` (wasm): the WASI file engine
//!
//! No syscalls, no unsafe: this crate is types and contracts only.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

pub mod buffer;
pub mod engine;
pub mod iovec;
pub mod token;

pub use buffer::{BufferPool, DEFAULT_BUF_SIZE, DEFAULT_POOL_SIZE};
pub use engine::{Cqe, Engine, Poll};
pub use iovec::IoVec;
pub use token::{Op, Token};

/// Descriptor type used by the engine contract.
///
/// Matches `std::os::fd::RawFd` wherever std exposes descriptors
/// (Unix, WASI). Browser wasm has no descriptors, so it is an opaque
/// integer handle there, which keeps the contract compiling.
#[cfg(not(all(target_family = "wasm", target_os = "unknown")))]
pub use std::os::fd::RawFd;

/// Descriptor type used by the engine contract (opaque integer on
/// browser wasm, where std has no descriptor module).
#[cfg(all(target_family = "wasm", target_os = "unknown"))]
pub type RawFd = i32;
