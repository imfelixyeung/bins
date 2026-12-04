use laravel::db::AnyTransaction;
use laravel::db::{col, raw};

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("postcodes", |table| {
            table.text("id").primary();
            table.double("latitude");
            table.double("longitude");
            table.check("postcodes_valid_latitude", col("latitude").between(-90, 90));
            table.check(
                "postcodes_valid_longitude",
                col("longitude").between(-180, 180),
            );
            table.geography("location").stored_as(raw!(
                "ST_SetSRID(ST_MakePoint(longitude, latitude), 4326)::geography"
            ));
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            // A GiST index, which distance queries like `ST_DWithin` can use.
            table
                .spatial_index("location")
                .name("postcodes_location_idx");
        })
        .await
}
