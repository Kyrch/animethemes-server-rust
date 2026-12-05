use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("announcements").await? {
        return Ok(());
    }

    tx.schema()
        .create("announcements", |table| {
            table.big_increments("announcement_id");
            table.text("content");
            table.timestamp("start_at");
            table.timestamp("end_at");
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
