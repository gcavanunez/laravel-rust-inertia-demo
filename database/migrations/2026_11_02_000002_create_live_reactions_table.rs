use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("live_reactions", |table| {
            table.id();
            table.string("visitor");
            table.string("reaction");
            table.timestamps();
        })
        .await
}
