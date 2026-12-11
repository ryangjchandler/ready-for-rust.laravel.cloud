use laravel::config::Section;

#[derive(Debug, Clone, Section)]
pub struct Sentry {
    #[env("SENTRY_DSN")]
    pub dsn: Option<String>,
}

#[derive(Debug, Clone, Section)]
pub struct LexiconDashboard {
    /// The password that opens Lexicon's dashboard outside `local`, entered at the browser's prompt.
    #[env("LEXICON_DASHBOARD_PASSWORD")]
    pub password: Option<String>,
}
