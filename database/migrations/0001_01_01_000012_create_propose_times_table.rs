use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("propose_times", |table| {
            table.id();
            table.string("name");
            table.string("email");
            table.string("date");
            table.string("time");
            table.string("status").default("requested");
            table.timestamps();
        })
        .await
}
