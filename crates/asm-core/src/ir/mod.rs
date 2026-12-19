//! The Session IR: a versioned, documented, agent-neutral representation of
//! a session. It is what `asm export` emits, what the archive stores, and
//! what cross-agent import converts through.
//!
//! The types live in the `asm-ir` crate, which has no SQLite and no native
//! stores, for clients that only need the format; they are re-exported here
//! so `asm_core::ir::…` paths keep working.

pub use asm_ir::*;
