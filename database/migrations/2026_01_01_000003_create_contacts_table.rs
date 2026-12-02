use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("contacts", |table| {
            table.id();
            table.string("first_name");
            table.string("last_name");
            table.string("email").nullable();
            table.string("phone").nullable();
            table.foreign_id("organization_id").nullable().constrained().null_on_delete();
            table.boolean("is_favorite").default(false);
            table.timestamps();
        })
        .await
}
