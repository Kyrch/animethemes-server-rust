use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("songs").await? {
        return Ok(());
    }

    tx.schema()
        .create("songs", |table| {
            table.big_increments("song_id");
            table.string("title").nullable();
            table.string("title_native").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
            
        })
        .await
}
