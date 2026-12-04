use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("dm_premises", |table| {
            table.increments("id");
            table.text("address_room").nullable();
            table.text("address_number").nullable();
            table.text("address_street").nullable();
            table.text("address_locality").nullable();
            table.text("address_city").nullable();
            table.text("address_postcode").nullable();
            table.text("search_postcode").nullable();
            table.timestamp("created_at").use_current();
            table.timestamp("updated_at").use_current();

            table
                .index(["search_postcode"])
                .name("dm_premises_search_postcode_idx");
            table
                .index(["address_postcode"])
                .name("dm_premises_address_postcode_idx");
        })
        .await
}
