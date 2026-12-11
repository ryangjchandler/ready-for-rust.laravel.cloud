use laravel::storage;
use laravel::testing::prelude::*;

fn app_with_password() -> Application {
    app::testing::configure()
        .with_envs([("SEARCH_ENGINE", "lexicon"), ("LEXICON_DASHBOARD_PASSWORD", "secret")])
        .create()
}

#[laravel::test(app = app_with_password)]
async fn the_dashboard_opens_only_with_the_password(app: Application) -> laravel::Result<()> {
    storage::fake("local")?;

    app.get("/lexicon")
        .await
        .assert_unauthorized()
        .assert_header_contains("www-authenticate", "Basic");

    app.get("/lexicon")
        .header("authorization", "Basic cnlhbjp3cm9uZw==")
        .await
        .assert_unauthorized();

    app.get("/lexicon")
        .header("authorization", "Basic cnlhbjpzZWNyZXQ=")
        .await
        .assert_ok();

    Ok(())
}

#[laravel::test]
async fn the_dashboard_stays_closed_without_a_password(app: Application) -> laravel::Result<()> {
    app.get("/lexicon").await.assert_forbidden();

    Ok(())
}
