//! In-memory fakes for the ports, and contract checks every implementation must pass.

pub mod contract;
mod fakes;

pub use fakes::{
    FakeHasher, FixedClock, InMemoryUsers, InlineTransaction, RecordedEvents, SequentialIds, admin, member,
};
// lrc:skip:start
pub use fakes::{InMemoryOrders, InMemoryPrices};
// lrc:skip:end
