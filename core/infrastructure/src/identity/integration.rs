//! Identity's published language: the events other contexts and systems may consume. Each type
//! is one version of one event; change it only compatibly, or add the next version beside it.

use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::outbox::IntegrationEvent;

/// `identity.user_registered`, version 1.
#[derive(Debug, Serialize, Deserialize)]
pub struct UserRegisteredV1 {
    pub user_id: Uuid,
    pub by: Uuid,
}

impl IntegrationEvent for UserRegisteredV1 {
    const TYPE: &'static str = "identity.user_registered";
    const VERSION: i32 = 1;

    fn aggregate_id(&self) -> Uuid {
        self.user_id
    }
}

/// `identity.user_removed`, version 1.
#[derive(Debug, Serialize, Deserialize)]
pub struct UserRemovedV1 {
    pub user_id: Uuid,
    pub by: Uuid,
}

impl IntegrationEvent for UserRemovedV1 {
    const TYPE: &'static str = "identity.user_removed";
    const VERSION: i32 = 1;

    fn aggregate_id(&self) -> Uuid {
        self.user_id
    }
}
