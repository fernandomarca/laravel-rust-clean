//! The domain: entities, value objects, domain events and business rules, one module per bounded
//! context. Contexts never import each other; they share only `shared`.

pub mod identity;
pub mod sales;
// lrc:contexts
pub mod shared;

#[cfg(test)]
mod properties;
