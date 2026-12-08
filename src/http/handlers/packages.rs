use std::collections::HashMap;

use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::Package;
use crate::support::tags;

#[laravel::query]
#[derive(Serialize)]
pub struct PackageFilters {
    #[default]
    pub q: String,
    pub tag: Option<String>,
    pub sort: Option<String>,
}

#[derive(Serialize)]
struct TagCount {
    slug: &'static str,
    name: &'static str,
    count: usize,
}

pub async fn index(Query(filters): Query<PackageFilters>) -> laravel::Result<Page> {
    let mut query = Package::query();

    for term in filters.q.split_whitespace() {
        query = query.filter(
            Package::name.contains(term) | Package::description.contains(term) | Package::keywords.contains(term),
        );
    }

    let tag = filters.tag.as_deref().and_then(tags::find);
    let query = query.when_some(tag, |query, tag| query.filter(Package::tags.json_contains(tag.slug)));
    let query = match filters.sort.as_deref() {
        Some("recent") => query.order_by(Package::last_published_at.desc()),
        Some("name") => query.order_by(Package::name.asc()),
        _ => query.order_by(Package::downloads.desc()),
    };

    let packages = query
        .order_by(Package::id.asc())
        .paginate(25)
        .await?
        .with_query_string()
        .on_each_side(1);
    let tags = tag_counts().await?;
    let total = Package::query().count().await?;
    let synced_at: Option<Timestamp> = Package::query().max(Package::updated_at).await?;

    Ok(inertia::render(
        "Packages/Index",
        props! { packages, tags, total, synced_at, filters },
    ))
}

async fn tag_counts() -> laravel::Result<Vec<TagCount>> {
    let mut counts: HashMap<String, usize> = HashMap::new();

    for tags in Package::query().pluck(Package::tags).await? {
        for tag in tags.0 {
            *counts.entry(tag).or_default() += 1;
        }
    }

    let mut tags: Vec<TagCount> = tags::ALL
        .iter()
        .filter_map(|tag| {
            counts.get(tag.slug).map(|&count| TagCount {
                slug: tag.slug,
                name: tag.name,
                count,
            })
        })
        .collect();
    tags.sort_by(|a, b| b.count.cmp(&a.count).then(a.name.cmp(b.name)));

    Ok(tags)
}
