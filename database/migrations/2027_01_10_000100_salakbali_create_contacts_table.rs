use laravel::db::Transaction;

/// Create the contact table.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("salakbali_contacts", |table| {
            table.id();
            table.string("kind");
            table.string("display_name");
            table.string("email").nullable();
            table.string("phone").nullable();
            table.string("tax_id").nullable();
            table.text("address").nullable();
            table.string("external_ref").nullable();
            table.boolean("active").default(true);
            table.timestamps();

            table.unique(["kind", "email"]);
            table.index(["kind", "active", "display_name"]);
        })
        .await
}
