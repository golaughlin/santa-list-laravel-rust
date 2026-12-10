use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("children", |table| {
            table.id();
            table.string("first_name");
            table.string("last_name");
            table.date("date_of_birth");
            table.enumeration("gender", ["boy", "girl", "other"]);
            table.string("street_address");
            table.string("city");
            table.string("region").nullable();
            table.string("postal_code").nullable();
            table.string("country");
            table.enumeration("standing", ["nice", "naughty"]).default("nice").index();
            table.timestamps();

            table.index(["last_name", "first_name"]);
        })
        .await?;

    tx.schema()
        .create("presents", |table| {
            table.id();
            table.foreign_id("child_id").constrained().cascade_on_delete();
            table.string("name");
            table.text("notes").nullable();
            table.timestamps();
        })
        .await
}
