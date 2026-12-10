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
    let tagged = match filters.tag.as_deref().and_then(tags::find) {
        Some(tag) => Some(
            Package::query()
                .filter(Package::tags.json_contains(tag.slug))
                .pluck(Package::id)
                .await?,
        ),
        None => None,
    };
    let order = match filters.sort.as_deref() {
        Some("recent") => Some(Package::last_published_at.desc()),
        Some("name") => Some(Package::name.asc()),
        Some("downloads") => Some(Package::downloads.desc()),
        _ if filters.q.trim().is_empty() => Some(Package::downloads.desc()),
        _ => None,
    };

    let packages = Package::search(&filters.q)
        .when_some(tagged, |search, ids| search.filter(Package::id.is_in(ids)))
        .when_some(order, |search, order| {
            search.order_by(order).order_by(Package::id.asc())
        })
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
