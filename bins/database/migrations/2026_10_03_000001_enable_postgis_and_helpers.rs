use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    // The schema builder has helpers for some extensions, but not PostGIS.
    tx.query("CREATE EXTENSION IF NOT EXISTS postgis;")
        .statement()
        .await?;

    Ok(())
}
