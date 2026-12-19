//! The Session IR: a versioned, documented, agent-neutral representation of
//! a coding-agent session. It is what `asm export` emits, what the hub
//! archive stores, and what cross-agent import converts through.
//!
//! This crate is the format alone: the types, the version constant and their
//! JSON, with no SQLite and no access to any agent's store, so a program that
//! links its own SQLite driver can read and write it. `asm-core` re-exports
//! everything here as `asm_core::ir` (and `AgentKind`, `Usage` from
//! `asm_core::model`), so the two paths name the same types.
//!
//! Fidelity contract: everything the IR models converts cleanly; everything
//! it does not model rides in per-agent `extensions` bags so an A→B→A
//! round-trip can restore it. Opaque provider payloads (signed/encrypted
//! reasoning) are summarized, never carried — they are provider-bound by
//! construction.

mod agent;
mod v1;

pub use agent::AgentKind;
pub use v1::*;

/// What a session cost, as far as its agent recorded it.
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Usage {
    pub cost_usd: Option<f64>,
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
    pub cache_read_tokens: Option<u64>,
    pub cache_write_tokens: Option<u64>,
}
