//! Composition root: wires each core use case to the framework's adapters.

use application::identity::{ListUsers, RegisterUser, RemoveUser};
// lrc:skip:start
use application::sales::{AddOrderLine, CancelOrder, CreateOrder, GetOrder, ListOrders, PlaceOrder};
// lrc:skip:end
use infrastructure::identity::{LaravelPasswordHasher, LaravelUserQueries, LaravelUserRepository, OutboxUserEvents};
// lrc:skip:start
use infrastructure::sales::{LaravelOrderQueries, LaravelOrderRepository, LaravelPriceList, OutboxOrderEvents};
// lrc:skip:end
use infrastructure::shared::{LaravelIdGenerator, LaravelUnitOfWork};
// lrc:skip:start
use infrastructure::shared::LaravelClock;
// lrc:skip:end

type Users = LaravelUserRepository;
// lrc:skip:start
type Orders = LaravelOrderRepository;
// lrc:skip:end
type Transaction = LaravelUnitOfWork;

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

// lrc:skip:start
pub fn create_order() -> CreateOrder<Orders, LaravelIdGenerator, OutboxOrderEvents, Transaction> {
    CreateOrder::new(
        LaravelOrderRepository,
        LaravelIdGenerator,
        OutboxOrderEvents,
        LaravelUnitOfWork,
    )
}

pub fn add_order_line() -> AddOrderLine<Orders, LaravelPriceList, OutboxOrderEvents, Transaction> {
    AddOrderLine::new(
        LaravelOrderRepository,
        LaravelPriceList,
        OutboxOrderEvents,
        LaravelUnitOfWork,
    )
}

pub fn place_order() -> PlaceOrder<Orders, LaravelClock, OutboxOrderEvents, Transaction> {
    PlaceOrder::new(
        LaravelOrderRepository,
        LaravelClock,
        OutboxOrderEvents,
        LaravelUnitOfWork,
    )
}

pub fn cancel_order() -> CancelOrder<Orders, LaravelClock, OutboxOrderEvents, Transaction> {
    CancelOrder::new(
        LaravelOrderRepository,
        LaravelClock,
        OutboxOrderEvents,
        LaravelUnitOfWork,
    )
}

pub fn get_order() -> GetOrder<Orders> {
    GetOrder::new(LaravelOrderRepository)
}

pub fn list_orders() -> ListOrders<LaravelOrderQueries> {
    ListOrders::new(LaravelOrderQueries)
}
// lrc:skip:end
