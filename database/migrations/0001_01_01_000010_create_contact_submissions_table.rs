use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("contact_submissions", |table| {
            table.id();
            table.string("name");
            table.string("email").index();
            table.string("looking_for").nullable();
            table.string("heard_from").nullable();
            table.text("message");
            table.string("attachment_path").nullable();
            table.string("attachment_name").nullable();
            table.timestamps();
        })
        .await
}
