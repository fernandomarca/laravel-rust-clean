use infrastructure::identity::UserModel;
use laravel::broadcast::Channels;
use laravel::prelude::*;
// lrc:skip:start
use uuid::Uuid;
// lrc:skip:end

pub fn routes(channel: &mut Channels) {
    channel.private("users", async |_user: Authenticated<UserModel>| true);
    // lrc:skip:start
    channel.private("orders.{customer}", customer_orders);
    // lrc:skip:end
}

// lrc:skip:start
/// A customer follows their own orders; admins may follow anyone's.
async fn customer_orders(Params(customer): Params<Uuid>, Authenticated(user): Authenticated<UserModel>) -> bool {
    user.id == customer || user.is_admin()
}
// lrc:skip:end
