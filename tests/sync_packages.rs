use app::jobs::SyncPackages;
use app::models::Package;
use laravel::http::client;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

fn app_on_lexicon() -> Application {
    app::testing::configure()
        .with_envs([("SEARCH_ENGINE", "lexicon")])
        .create()
}

fn details(name: &str, version: &str, description: &str, keywords: &[&str]) -> serde_json::Value {
    json!({
        "crate": {
            "name": name,
            "description": description,
            "newest_version": version,
            "keywords": keywords,
            "categories": ["web-programming"],
            "repository": format!("https://github.com/example/{name}"),
            "homepage": null,
            "documentation": null,
            "downloads": 1200,
            "recent_downloads": 300,
            "created_at": "2026-12-01T10:00:00Z",
            "updated_at": "2026-12-05T10:00:00Z",
        },
        "versions": [
            { "num": version, "license": "MIT", "created_at": "2026-12-04T10:00:00Z", "published_by": { "login": "taylor" } },
            { "num": "0.0.1", "license": "MIT", "created_at": "2026-12-01T10:00:00Z", "published_by": null },
        ],
    })
}

#[laravel::test]
async fn syncing_indexes_dependents_and_removes_crates_that_stopped_depending(
    _app: Application,
) -> laravel::Result<()> {
    create!(Package::factory() { name: "laravel-abandoned" }).await?;

    let http = client::fake()
        .with(
            "crates.io/api/v1/crates/laravel-rust/reverse_dependencies*",
            json!({
                "dependencies": [
                    { "version_id": 1, "req": "^0.3", "kind": "normal" },
                    { "version_id": 2, "req": "^0.2", "kind": "dev" },
                ],
                "versions": [
                    { "id": 1, "crate": "laravel-passkey" },
                    { "id": 2, "crate": "some-app" },
                ],
                "meta": { "total": 2 },
            }),
        )
        .with(
            "crates.io/api/v1/crates/laravel-passkey*",
            details("laravel-passkey", "0.2.0", "Passwordless sign-in with WebAuthn passkeys, behind a small API backed by your database.", &["auth"]),
        )
        .with(
            "crates.io/api/v1/crates?*",
            json!({ "crates": [{ "name": "laravel-passkey", "newest_version": "0.2.0", "downloads": 1200, "recent_downloads": 300 }] }),
        );

    SyncPackages { fresh: false }.dispatch_sync().await?;

    let packages = Package::all().await?;
    assert_eq!(packages.len(), 1);

    let package = &packages[0];
    assert_eq!(package.name, "laravel-passkey");
    assert_eq!(package.version, "0.2.0");
    assert_eq!(package.laravel_requirement, "^0.3");
    assert_eq!(package.publisher.as_deref(), Some("taylor"));
    assert_eq!(package.downloads, 1200);
    assert_eq!(package.last_published_at.to_string(), "2026-12-04T10:00:00Z");
    assert_eq!(package.tags.0, ["auth"]);

    http.assert_not_sent(|request| request.url().contains("/crates/some-app"));

    Ok(())
}

#[laravel::test]
async fn syncing_an_unchanged_crate_only_refreshes_its_downloads(_app: Application) -> laravel::Result<()> {
    create!(Package::factory() { name: "laravel-pdf", version: "0.3.0", description: "Kept", downloads: 5 }).await?;

    let http = client::fake()
        .with(
            "crates.io/api/v1/crates/laravel-rust/reverse_dependencies*",
            json!({
                "dependencies": [{ "version_id": 1, "req": "^0.3", "kind": "normal" }],
                "versions": [{ "id": 1, "crate": "laravel-pdf" }],
                "meta": { "total": 1 },
            }),
        )
        .with(
            "crates.io/api/v1/crates?*",
            json!({ "crates": [{ "name": "laravel-pdf", "newest_version": "0.3.0", "downloads": 900, "recent_downloads": null }] }),
        );

    SyncPackages { fresh: false }.dispatch_sync().await?;

    let package = Package::first_where(Package::name.eq("laravel-pdf")).await?.unwrap();
    assert_eq!(package.downloads, 900);
    assert_eq!(package.description, "Kept");
    http.assert_sent_count(2);

    Ok(())
}

#[laravel::test(app = app_on_lexicon)]
async fn syncing_keeps_the_search_index_in_step(_app: Application) -> laravel::Result<()> {
    storage::fake("local")?;

    let pdf = create!(Package::factory() { name: "laravel-pdf", version: "0.3.0", downloads: 5 }).await?;
    let excel = create!(Package::factory() { name: "laravel-excel", version: "1.0.0", downloads: 100 }).await?;
    create!(Package::factory() { name: "laravel-abandoned" }).await?;

    let _http = client::fake()
        .with(
            "crates.io/api/v1/crates/laravel-rust/reverse_dependencies*",
            json!({
                "dependencies": [
                    { "version_id": 1, "req": "^0.3", "kind": "normal" },
                    { "version_id": 2, "req": "^0.3", "kind": "normal" },
                ],
                "versions": [{ "id": 1, "crate": "laravel-pdf" }, { "id": 2, "crate": "laravel-excel" }],
                "meta": { "total": 2 },
            }),
        )
        .with(
            "crates.io/api/v1/crates?*",
            json!({ "crates": [
                { "name": "laravel-pdf", "newest_version": "0.3.0", "downloads": 900, "recent_downloads": null },
                { "name": "laravel-excel", "newest_version": "1.0.0", "downloads": 100, "recent_downloads": null },
            ] }),
        );

    SyncPackages { fresh: false }.dispatch_sync().await?;

    let keys = Package::search("").order_by(Package::downloads.desc()).keys().await?;
    assert_eq!(keys, [pdf.id, excel.id]);

    Ok(())
}
