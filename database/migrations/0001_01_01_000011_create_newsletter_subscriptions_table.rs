use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("newsletter_subscriptions", |table| {
            table.id();
            table.string("email").unique();
            table.timestamps();
        })
        .await
}
