use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("bookings", |table| {
            table.id();
            table.string("name");
            table.string("email");
            table.string("date");
            table.string("time");
            table.text("notes").nullable();
            table.string("status").default("requested");
            table.timestamps();
        })
        .await
}
