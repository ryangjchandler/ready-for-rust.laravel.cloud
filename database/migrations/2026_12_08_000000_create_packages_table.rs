use laravel::db::Transaction;

pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("packages", |table| {
            table.id();
            table.string("name").unique();
            table.text("description").default("");
            table.text("keywords").default("");
            table.jsonb("tags").default("[]");
            table.string("version");
            table.string("laravel_requirement");
            table.string("license").nullable();
            table.string("repository").nullable();
            table.string("homepage").nullable();
            table.string("documentation").nullable();
            table.string("publisher").nullable();
            table.big_integer("downloads").default(0);
            table.big_integer("recent_downloads").default(0);
            table.timestamp("first_published_at");
            table.timestamp("last_published_at");
            table.timestamps();

            table.index("tags").algorithm("gin");
            table.index("downloads");
            table.index("last_published_at");
        })
        .await
}
