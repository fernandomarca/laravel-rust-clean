//! The domain: entities, value objects, domain events and business rules, one module per bounded
//! context. Contexts never import each other; they share only `shared`.

pub mod identity;
// lrc:skip:start
pub mod sales;
// lrc:skip:end
// lrc:contexts
pub mod shared;

#[cfg(test)]
mod properties;
