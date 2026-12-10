use std::collections::HashMap;

use laravel::db::Json;
use laravel::http::client::{self, PendingRequest};
use laravel::model::create;
use laravel::prelude::*;
use laravel::queue::{Queueable, job};
use laravel::time::Timestamp;
use laravel::{search, task};
use serde::Deserialize;

use crate::models::Package;
use crate::support::tags;

const FRAMEWORK: &str = "laravel-rust";

/// Indexes every crate on crates.io that depends on the framework...
#[derive(Queueable)]
pub struct SyncPackages {
    /// Refetch every crate's metadata, even when its version hasn't changed.
    pub fresh: bool,
}

#[job(timeout = 1.hours())]
impl SyncPackages {
    async fn handle(self) -> laravel::Result<()> {
        let crates_io = crates_io();
        let dependents = dependents(&crates_io).await?;
        let known: HashMap<String, String> = Package::all()
            .await?
            .into_iter()
            .map(|package| (package.name, package.version))
            .collect();

        for chunk in dependents.chunks(100) {
            for summary in summaries(&crates_io, chunk).await? {
                let requirement = &dependents_requirement(chunk, &summary.name);

                if !self.fresh && known.get(&summary.name) == Some(&summary.newest_version) {
                    Package::query()
                        .filter(Package::name.eq(&summary.name))
                        .update()
                        .downloads(summary.downloads)
                        .recent_downloads(summary.recent_downloads.unwrap_or_default())
                        .await?;

                    continue;
                }

                // crates.io asks crawlers to send at most one request per second...
                task::sleep(1.seconds()).await;

                let details = details(&crates_io, &summary.name).await?;
                store(details, requirement).await?;
            }
        }

        let names: Vec<&str> = dependents.iter().map(|dependent| dependent.name.as_str()).collect();
        let stale = Package::query()
            .filter(Package::name.is_not_in(names))
            .pluck(Package::id)
            .await?;
        Package::destroy(stale).await?;

        // Refreshed download counts are bulk updates, which don't sync the search index...
        search::sync(Package::query()).await?;

        Ok(())
    }
}

fn crates_io() -> PendingRequest {
    client::base_url("https://crates.io/api/v1")
        .header(
            "user-agent",
            "ready-for-rust (https://github.com/ryangjchandler/ready-for-rust.laravel.cloud)",
        )
        .accept_json()
        .retry(3, 2.seconds())
        .ensure_successful()
}

struct Dependent {
    name: String,
    requirement: String,
}

#[derive(Deserialize)]
struct ReverseDependencies {
    dependencies: Vec<ReverseDependency>,
    versions: Vec<DependentVersion>,
    meta: Meta,
}

#[derive(Deserialize)]
struct ReverseDependency {
    version_id: i64,
    req: String,
    kind: String,
}

#[derive(Deserialize)]
struct DependentVersion {
    id: i64,
    #[serde(rename = "crate")]
    name: String,
}

#[derive(Deserialize)]
struct Meta {
    total: usize,
}

async fn dependents(crates_io: &PendingRequest) -> laravel::Result<Vec<Dependent>> {
    let mut dependents: Vec<Dependent> = Vec::new();
    let mut page = 1;

    loop {
        let response: ReverseDependencies = crates_io
            .get(format!("/crates/{FRAMEWORK}/reverse_dependencies"))
            .query([("per_page", 100), ("page", page)])
            .await?
            .json()?;
        let names: HashMap<i64, String> = response
            .versions
            .into_iter()
            .map(|version| (version.id, version.name))
            .collect();
        let seen = page * 100;

        for dependency in response.dependencies {
            let Some(name) = names.get(&dependency.version_id) else {
                continue;
            };

            if dependency.kind == "dev" || dependents.iter().any(|dependent| &dependent.name == name) {
                continue;
            }

            dependents.push(Dependent {
                name: name.clone(),
                requirement: dependency.req,
            });
        }

        if seen >= response.meta.total {
            return Ok(dependents);
        }

        page += 1;
        task::sleep(1.seconds()).await;
    }
}

fn dependents_requirement(dependents: &[Dependent], name: &str) -> String {
    dependents
        .iter()
        .find(|dependent| dependent.name == name)
        .map(|dependent| dependent.requirement.clone())
        .unwrap_or_default()
}

#[derive(Deserialize)]
struct Summaries {
    crates: Vec<Summary>,
}

#[derive(Deserialize)]
struct Summary {
    name: String,
    newest_version: String,
    downloads: i64,
    recent_downloads: Option<i64>,
}

async fn summaries(crates_io: &PendingRequest, dependents: &[Dependent]) -> laravel::Result<Vec<Summary>> {
    let mut query: Vec<(&str, &str)> = vec![("per_page", "100")];
    query.extend(dependents.iter().map(|dependent| ("ids[]", dependent.name.as_str())));

    let response: Summaries = crates_io.get("/crates").query(query).await?.json()?;

    Ok(response.crates)
}

#[derive(Deserialize)]
struct Details {
    #[serde(rename = "crate")]
    krate: Crate,
    versions: Vec<Version>,
}

#[derive(Deserialize)]
struct Crate {
    name: String,
    description: Option<String>,
    newest_version: String,
    #[serde(default)]
    keywords: Option<Vec<String>>,
    #[serde(default)]
    categories: Option<Vec<String>>,
    repository: Option<String>,
    homepage: Option<String>,
    documentation: Option<String>,
    downloads: i64,
    recent_downloads: Option<i64>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Deserialize)]
struct Version {
    num: String,
    license: Option<String>,
    created_at: Timestamp,
    published_by: Option<Publisher>,
}

#[derive(Deserialize)]
struct Publisher {
    login: String,
}

async fn details(crates_io: &PendingRequest, name: &str) -> laravel::Result<Details> {
    Ok(crates_io
        .get(format!("/crates/{name}"))
        .query([("include", "keywords,categories,versions")])
        .await?
        .json()?)
}

async fn store(details: Details, requirement: &str) -> laravel::Result<()> {
    let Details { krate, versions } = details;
    let newest = versions.iter().find(|version| version.num == krate.newest_version);
    let description = krate.description.unwrap_or_default().trim().to_owned();
    let keywords = krate.keywords.unwrap_or_default();
    let categories = krate.categories.unwrap_or_default();
    let tags = tags::matching(
        std::iter::once(krate.name.as_str()).chain(keywords.iter().map(String::as_str)),
        std::iter::once(description.as_str()).chain(categories.iter().map(String::as_str)),
    );

    Package::update_or_create(
        Package::name.eq(&krate.name),
        create!(Package {
            description,
            keywords: keywords.join(" "),
            tags: Json(tags),
            version: krate.newest_version.clone(),
            laravel_requirement: requirement,
            license: newest.and_then(|version| version.license.clone()),
            repository: krate.repository,
            homepage: krate.homepage,
            documentation: krate.documentation,
            publisher: newest.and_then(|version| version.published_by.as_ref().map(|by| by.login.clone())),
            downloads: krate.downloads,
            recent_downloads: krate.recent_downloads.unwrap_or_default(),
            first_published_at: krate.created_at,
            last_published_at: newest.map(|version| version.created_at).unwrap_or(krate.updated_at),
            ..
        }),
    )
    .await?;

    Ok(())
}
