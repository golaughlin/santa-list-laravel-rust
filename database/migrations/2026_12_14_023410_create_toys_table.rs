use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("toys", |table| {
            table.id();
            table.string("name").unique();
            table.timestamps();
        })
        .await?;

    tx.schema()
        .alter("presents", |table| {
            table.foreign_id("toy_id").nullable().constrained().cascade_on_delete();
        })
        .await?;

    // Presents typed in before toys existed become the catalogue's first toys...
    tx.query(
        "INSERT INTO toys (name, created_at, updated_at)
         SELECT name, MIN(created_at), MAX(updated_at) FROM presents GROUP BY name",
    )
    .statement()
    .await?;

    tx.query("UPDATE presents SET toy_id = (SELECT toys.id FROM toys WHERE toys.name = presents.name)")
        .statement()
        .await?;

    tx.query(
        "DELETE FROM presents WHERE id NOT IN (
             SELECT keep.id FROM (SELECT MIN(id) AS id FROM presents GROUP BY child_id, toy_id) AS keep
         )",
    )
    .statement()
    .await?;

    tx.schema()
        .alter("presents", |table| {
            table.drop_column("name");
            table.foreign_id("toy_id").change();
            table.unique(["child_id", "toy_id"]);
        })
        .await
}
