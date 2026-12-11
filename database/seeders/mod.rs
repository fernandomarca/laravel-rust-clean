use laravel::db::seeder;
use laravel::model::create;

use infrastructure::identity::UserModel;
use infrastructure::sales::PriceModel;

#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    UserModel::factory().count(35).create().await?;

    create!(UserModel::factory().admin() {
        name: "Test User",
        email: "test@example.com",
    })
    .await?;

    for (sku, currency, unit_price_minor) in [
        ("COFFEE-250G", "BRL", 3_490_i64),
        ("COFFEE-250G", "USD", 899),
        ("MUG-01", "BRL", 5_900),
        ("MUG-01", "EUR", 1_450),
        ("FILTER-100", "BRL", 1_290),
    ] {
        create!(PriceModel {
            sku,
            currency,
            unit_price_minor,
        })
        .await?;
    }

    Ok(())
}
