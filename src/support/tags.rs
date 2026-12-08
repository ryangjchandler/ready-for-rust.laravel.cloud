use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Tag {
    pub slug: &'static str,
    pub name: &'static str,
    #[serde(skip)]
    terms: &'static [&'static str],
    /// Generic words that only count in a crate's name or keywords, where they describe the crate itself...
    #[serde(skip)]
    keyword_terms: &'static [&'static str],
}

pub const ALL: &[Tag] = &[
    tag(
        "auth",
        "Auth",
        &[
            "auth",
            "authentication",
            "login",
            "sign-in",
            "passkey",
            "passkeys",
            "webauthn",
            "oauth",
            "oauth2",
            "two-factor",
            "2fa",
            "totp",
            "sanctum",
            "passport",
            "fortify",
            "socialite",
            "sso",
            "jwt",
            "magic links",
            "impersonate",
        ],
    ),
    tag(
        "permissions",
        "Permissions",
        &[
            "permission",
            "permissions",
            "roles",
            "rbac",
            "acl",
            "authorization",
            "policies",
        ],
    ),
    tag(
        "admin",
        "Admin panels",
        &[
            "admin",
            "admin panel",
            "admin panels",
            "dashboard",
            "crud",
            "backoffice",
        ],
    ),
    tag(
        "ai",
        "AI & MCP",
        &[
            "ai",
            "llm",
            "llms",
            "openai",
            "anthropic",
            "agent",
            "agents",
            "embeddings",
            "mcp",
            "model context protocol",
            "gpt",
            "claude",
            "gemini",
            "prompt",
            "prompts",
        ],
    ),
    tag(
        "database",
        "Database",
        &[
            "query builder",
            "eloquent",
            "nested set",
            "casts",
            "schemaless",
            "sluggable",
        ],
    )
    .keywords(&[
        "database",
        "databases",
        "db",
        "orm",
        "sql",
        "postgres",
        "postgresql",
        "mysql",
        "sqlite",
        "mongodb",
        "migrations",
    ]),
    tag(
        "tenancy",
        "Multi-tenancy",
        &[
            "tenancy",
            "tenant",
            "tenants",
            "multi-tenant",
            "multi-tenancy",
            "tenanted",
        ],
    ),
    tag(
        "queues",
        "Queues & jobs",
        &[
            "queue",
            "queues",
            "jobs",
            "horizon",
            "workflow",
            "workflows",
            "durable",
            "scheduler",
            "schedule",
            "cron",
            "background jobs",
        ],
    ),
    tag(
        "payments",
        "Payments",
        &[
            "payment",
            "payments",
            "stripe",
            "paddle",
            "cashier",
            "billing",
            "invoice",
            "invoices",
            "invoicing",
            "e-invoicing",
            "subscriptions",
            "checkout",
        ],
    ),
    tag(
        "notifications",
        "Mail & notifications",
        &[
            "mail",
            "email",
            "emails",
            "mailer",
            "mailcoach",
            "smtp",
            "notification",
            "notifications",
            "sms",
            "telegram",
            "slack",
            "discord",
            "push notifications",
        ],
    ),
    tag(
        "media",
        "Files & media",
        &[
            "upload",
            "uploads",
            "storage",
            "filesystem",
            "s3",
            "media",
            "medialibrary",
            "image",
            "images",
            "thumbnails",
        ],
    ),
    tag(
        "documents",
        "PDFs & documents",
        &[
            "pdf",
            "pdfs",
            "excel",
            "csv",
            "xlsx",
            "ods",
            "spreadsheet",
            "spreadsheets",
            "docx",
            "typst",
            "export",
            "exports",
            "markdown",
        ],
    ),
    tag(
        "frontend",
        "Frontend & views",
        &[
            "inertia",
            "react",
            "vue",
            "svelte",
            "livewire",
            "blade",
            "htmx",
            "templates",
            "template",
            "components",
            "ssr",
            "typescript",
            "tailwind",
            "icons",
            "wayfinder",
            "modal",
            "modals",
            "views",
        ],
    ),
    tag(
        "api",
        "APIs",
        &[
            "openapi",
            "swagger",
            "graphql",
            "json api",
            "api tokens",
            "rest api",
            "api resources",
        ],
    )
    .keywords(&["api", "rest"]),
    tag("webhooks", "Webhooks", &["webhook", "webhooks"]),
    tag(
        "search",
        "Search",
        &[
            "search",
            "meilisearch",
            "typesense",
            "algolia",
            "elasticsearch",
            "full-text",
        ],
    ),
    tag(
        "localization",
        "Localization",
        &[
            "localization",
            "localisation",
            "i18n",
            "l10n",
            "translation",
            "translations",
            "translatable",
            "translator",
            "locale",
            "locales",
            "lang",
        ],
    ),
    tag(
        "observability",
        "Monitoring & debugging",
        &[
            "log",
            "logs",
            "logging",
            "monitor",
            "monitoring",
            "telemetry",
            "opentelemetry",
            "tracing",
            "traces",
            "metrics",
            "errors",
            "debug",
            "debugger",
            "debugging",
            "telescope",
            "sentry",
            "flare",
            "health",
            "profiler",
            "analytics",
            "audit",
            "activitylog",
            "devtools",
        ],
    ),
    tag(
        "security",
        "Security",
        &[
            "security",
            "csp",
            "content security policy",
            "security headers",
            "hsts",
            "rate limiting",
            "throttling",
            "honeypot",
            "spam",
            "captcha",
            "encryption",
            "firewall",
            "suspicious",
        ],
    ),
    tag(
        "caching",
        "Caching",
        &["cache", "caching", "responsecache", "response cache"],
    ),
    tag(
        "realtime",
        "Real-time",
        &[
            "websocket",
            "websockets",
            "broadcasting",
            "realtime",
            "real-time",
            "reverb",
            "pusher",
            "sse",
            "server-sent events",
        ],
    ),
    tag(
        "seo",
        "SEO",
        &[
            "seo",
            "sitemap",
            "sitemaps",
            "feed",
            "feeds",
            "rss",
            "atom",
            "open graph",
            "og image",
            "redirects",
        ],
    ),
    tag(
        "testing",
        "Testing",
        &["testing", "tests", "mock", "mocking", "fixtures", "assertions"],
    ),
    tag("ports", "PHP ports", &["port of", "ported", "rust port"]),
];

const fn tag(slug: &'static str, name: &'static str, terms: &'static [&'static str]) -> Tag {
    Tag {
        slug,
        name,
        terms,
        keyword_terms: &[],
    }
}

impl Tag {
    const fn keywords(self, keyword_terms: &'static [&'static str]) -> Tag {
        Tag { keyword_terms, ..self }
    }
}

pub fn find(slug: &str) -> Option<&'static Tag> {
    ALL.iter().find(|tag| tag.slug == slug)
}

/// The slugs of every tag whose terms appear as whole words in a crate's name and keywords, or in its
/// description and categories for terms that aren't keyword-only...
pub fn matching<'a>(
    names: impl IntoIterator<Item = &'a str>,
    descriptions: impl IntoIterator<Item = &'a str>,
) -> Vec<String> {
    let names = haystack(names);
    let everything = format!("{names}{}", haystack(descriptions));

    ALL.iter()
        .filter(|tag| {
            tag.terms.iter().any(|term| everything.contains(&format!(" {term} ")))
                || tag
                    .keyword_terms
                    .iter()
                    .any(|term| names.contains(&format!(" {term} ")))
        })
        .map(|tag| tag.slug.to_owned())
        .collect()
}

fn haystack<'a>(texts: impl IntoIterator<Item = &'a str>) -> String {
    let words = texts
        .into_iter()
        .flat_map(|text| text.split(|c: char| !c.is_alphanumeric() && c != '-'))
        .flat_map(|word| {
            let word = word.trim_matches('-').to_lowercase();
            let parts = word.split('-').map(str::to_owned).collect::<Vec<_>>();

            std::iter::once(word).chain(if parts.len() > 1 { parts } else { Vec::new() })
        })
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>();

    format!(" {} ", words.join(" "))
}
