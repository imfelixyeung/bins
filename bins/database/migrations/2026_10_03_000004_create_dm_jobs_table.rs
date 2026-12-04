use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dm_jobs", |table| {
            table.increments("id");
            table.integer("premises_id");
            table.text("bin");
            table.date("date");

            table
                .index(["premises_id", "date"])
                .name("dm_jobs_premises_id_date_idx");
        })
        .await
}
