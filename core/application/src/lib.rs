//! Use cases and the ports they need, one module per bounded context.

mod actor;
mod error;
mod pagination;
pub mod ports;

pub mod identity;
// lrc:skip:start
pub mod sales;
// lrc:skip:end
// lrc:contexts

#[cfg(any(test, feature = "testing"))]
pub mod testing;

pub use actor::Actor;
pub use error::ApplicationError;
pub use pagination::Page;
