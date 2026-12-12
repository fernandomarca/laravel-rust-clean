//! Adapters that implement the application's ports with Laravel for Rust, one module per
//! bounded context, plus the transactional outbox that delivers their events and the inbox that
//! keeps their consumers idempotent.

pub mod identity;
pub mod inbox;
pub mod outbox;
pub mod sales;
pub mod shared;
// lrc:contexts
