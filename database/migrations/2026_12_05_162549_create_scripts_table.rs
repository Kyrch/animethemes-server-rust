use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    if tx.schema().has_table("video_scripts").await? {
        return Ok(());
    }

    tx.schema()
        .create("video_scripts", |table| {
            table.big_increments("script_id");
            table.string("path");
            table.big_integer("video_id").unsigned().nullable();
            table.foreign("video_id").references("videos", "video_id").cascade_on_delete();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
