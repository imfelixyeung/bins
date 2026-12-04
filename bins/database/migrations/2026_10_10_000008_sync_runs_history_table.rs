use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // Every sync run is now kept rather than only the most recent one of each target,
    // so the dataset history pages can list them. The index is widened to cover the
    // order those pages read in, which makes the old target-only index redundant.
    //
    // The builder has no ordering option for index columns, so this is a plain
    // `(target, started_at)` index; PostgreSQL can scan it backwards.
    tx.schema()
        .alter("sync_runs", |table| {
            table.drop_index("sync_runs_target_idx");
            table
                .index(["target", "started_at"])
                .name("sync_runs_target_started_at_idx");
        })
        .await
}
