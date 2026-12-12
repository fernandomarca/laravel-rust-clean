//! Composition of the identity context's use cases.

use application::identity::{ListUsers, RegisterUser, RemoveUser};
use infrastructure::identity::{LaravelPasswordHasher, LaravelUserQueries, LaravelUserRepository, OutboxUserEvents};
use infrastructure::shared::{LaravelIdGenerator, LaravelUnitOfWork};

use super::Transaction;

type Users = LaravelUserRepository;

pub fn register_user() -> RegisterUser<Users, LaravelPasswordHasher, LaravelIdGenerator, OutboxUserEvents, Transaction>
{
    RegisterUser::new(
        LaravelUserRepository,
        LaravelPasswordHasher,
        LaravelIdGenerator,
        OutboxUserEvents,
        LaravelUnitOfWork,
    )
}

pub fn remove_user() -> RemoveUser<Users, OutboxUserEvents, Transaction> {
    RemoveUser::new(LaravelUserRepository, OutboxUserEvents, LaravelUnitOfWork)
}

pub fn list_users() -> ListUsers<LaravelUserQueries> {
    ListUsers::new(LaravelUserQueries)
}
