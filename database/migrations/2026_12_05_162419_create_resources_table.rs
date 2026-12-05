use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("resources").await? {
        return Ok(());
    }

    tx.schema()
        .create("resources", |table| {
            table.big_increments("resource_id");
            table.string("resourceable_type");
            table.big_integer("resourceable_id").unsigned();
            table.integer("site");
            table.string("link");
            table.integer("external_id").nullable();
            table.string("as").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index(["resourceable_type", "resourceable_id"]).name("resources_resourceable_index");
        })
        .await
}
