use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // What upstream says about each dataset it publishes, so a sync can tell
    // whether the file it is about to download is the one it already holds.
    tx.schema()
        .create("etags", |table| {
            table.increments("id");
            table.text("url").unique();
            table.text("etag").nullable();

            // When the file itself last changed, as sent by its `last-modified` header.
            // Only written once the data has been imported, so this is the version of
            // the file the tables hold.
            table.timestamp("modified_at").nullable();

            // When upstream was last asked about the file, whether or not anything had
            // changed since the run before.
            table.timestamp("checked_at").use_current();

            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();
        })
        .await
}
