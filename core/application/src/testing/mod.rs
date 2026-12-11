//! In-memory fakes for the ports, and contract checks every implementation must pass.

pub mod contract;
mod fakes;

pub use fakes::{
    FakeHasher, FixedClock, InMemoryOrders, InMemoryPrices, InMemoryUsers, InlineTransaction, RecordedEvents,
    SequentialIds, admin, member,
};
