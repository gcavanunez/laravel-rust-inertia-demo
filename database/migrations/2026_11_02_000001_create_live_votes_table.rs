use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("live_votes", |table| {
            table.id();
            table.string("visitor").unique();
            table.string("framework");
            table.timestamps();
        })
        .await
}
