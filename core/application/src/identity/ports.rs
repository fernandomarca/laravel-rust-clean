use std::future::Future;

use domain::identity::{Email, PasswordHash, User, UserId};

use super::{ListUsersQuery, UserSummary};
use crate::Page;
use crate::ports::Result;

pub trait UserRepository: Send + Sync {
    fn email_exists(&self, email: &Email) -> impl Future<Output = Result<bool>> + Send;

    fn find(&self, id: UserId) -> impl Future<Output = Result<Option<User>>> + Send;

    fn add(&self, user: &User) -> impl Future<Output = Result<()>> + Send;

    fn remove(&self, user: &User) -> impl Future<Output = Result<()>> + Send;
}

/// Read side: queries return summaries shaped for display, never domain entities.
pub trait UserQueries: Send + Sync {
    fn search(&self, query: &ListUsersQuery) -> impl Future<Output = Result<Page<UserSummary>>> + Send;
}

pub trait PasswordHasher: Send + Sync {
    fn hash(&self, plain: &str) -> impl Future<Output = Result<PasswordHash>> + Send;
}
