use app::models::Package;
use laravel::db::Json;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

fn app_on_lexicon() -> Application {
    app::testing::configure()
        .with_envs([("SEARCH_ENGINE", "lexicon")])
        .create()
}

#[laravel::test(app = app_on_lexicon)]
async fn the_index_lists_packages_by_downloads(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;

    create!(Package::factory() { name: "laravel-pdf", downloads: 10 }).await?;
    create!(Package::factory() { name: "laravel-cashier", downloads: 500 }).await?;

    app.get("/")
        .await
        .assert_inertia()
        .component("Packages/Index")
        .equals("total", 2)
        .has_count("packages.data", 2)
        .equals("packages.data.0.name", "laravel-cashier")
        .equals("packages.data.1.name", "laravel-pdf");

    Ok(())
}

#[laravel::test(app = app_on_lexicon)]
async fn searching_matches_every_term_across_name_description_and_keywords(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;

    create!(Package::factory() { name: "laravel-pdf", description: "Render PDF documents", keywords: "dompdf" })
        .await?;
    create!(Package::factory() { name: "typst-laravel", description: "Typst rendering", keywords: "pdf images" })
        .await?;
    create!(Package::factory() { name: "laravel-excel", description: "Spreadsheet exports" }).await?;

    app.get("/?q=pdf")
        .await
        .assert_inertia()
        .has_count("packages.data", 2)
        .equals("filters.q", "pdf");

    app.get("/?q=typst+PDF")
        .await
        .assert_inertia()
        .has_count("packages.data", 1)
        .equals("packages.data.0.name", "typst-laravel");

    Ok(())
}

#[laravel::test(app = app_on_lexicon)]
async fn filtering_by_tag_lists_only_tagged_packages(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;

    create!(Package::factory() { name: "laravel-sanctum", tags: Json(vec!["auth".to_owned(), "api".to_owned()]) })
        .await?;
    create!(Package::factory() { name: "laravel-passkey", tags: Json(vec!["auth".to_owned()]) }).await?;
    create!(Package::factory() { name: "laravel-openapi", tags: Json(vec!["api".to_owned()]) }).await?;

    app.get("/?tag=auth&sort=name")
        .await
        .assert_inertia()
        .has_count("packages.data", 2)
        .equals("packages.data.0.name", "laravel-passkey")
        .equals("packages.data.1.name", "laravel-sanctum")
        .first("tags", |tag| tag.equals("slug", "api").equals("count", 2).etc());

    Ok(())
}

#[laravel::test(app = app_on_lexicon)]
async fn an_unknown_tag_is_ignored(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;

    Package::factory().count(2).create().await?;

    app.get("/?tag=nope")
        .await
        .assert_inertia()
        .has_count("packages.data", 2);

    Ok(())
}

#[laravel::test(app = app_on_lexicon)]
async fn searching_ranks_by_relevance_and_tolerates_typos(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;

    create!(Package::factory() { name: "laravel-pdf", description: "Render documents", downloads: 10 }).await?;
    create!(Package::factory() { name: "typst-laravel", description: "Typst rendering", keywords: "pdf", downloads: 500 })
        .await?;
    create!(Package::factory() { name: "laravel-excel", description: "Spreadsheet exports", downloads: 900 }).await?;

    app.get("/?q=pdf")
        .await
        .assert_inertia()
        .has_count("packages.data", 2)
        .equals("packages.data.0.name", "laravel-pdf")
        .equals("packages.data.1.name", "typst-laravel");

    app.get("/?q=pdf&sort=downloads")
        .await
        .assert_inertia()
        .equals("packages.data.0.name", "typst-laravel");

    app.get("/?q=spredsheet")
        .await
        .assert_inertia()
        .has_count("packages.data", 1)
        .equals("packages.data.0.name", "laravel-excel");

    Ok(())
}
