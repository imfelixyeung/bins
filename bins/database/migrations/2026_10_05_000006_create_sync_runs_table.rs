use laravel::db::AnyTransaction;
use laravel::db::col;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // How far each sync has got. A row is written as the sync starts and filled in
    // as it ends, so `/api/status` can report on a sync that is still running, as
    // well as on the last one that finished.
    tx.schema()
        .create("sync_runs", |table| {
            table.increments("id");
            // Which dataset was synced: premises, jobs or postcodes.
            table.text("target");
            // What it read: the URL of a dataset, or the path of a local file.
            table.text("source");
            table.text("state");
            table.check(
                "sync_runs_state",
                col("state").is_in(["running", "synced", "unchanged", "failed"]),
            );
            table.timestamp("started_at").use_current();
            // Left null while the sync is still running.
            table.timestamp("finished_at").nullable();
            // Rows the table holds once the sync is done.
            table.big_integer("rows").nullable();
            // Why the sync did what it did, and why it failed when it failed.
            table.text("message").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table.index(["target"]).name("sync_runs_target_idx");
        })
        .await
}
