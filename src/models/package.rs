use laravel::db::Json;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::search::Searchable;
use laravel::time::Timestamp;

#[model(searchable)]
pub struct Package {
    pub id: i64,
    #[search(weight = 3, sortable)]
    pub name: String,
    #[default]
    #[search]
    pub description: String,
    #[default]
    #[serde(skip)]
    #[search(weight = 2)]
    pub keywords: String,
    #[default]
    pub tags: Json<Vec<String>>,
    pub version: String,
    pub laravel_requirement: String,
    pub license: Option<String>,
    pub repository: Option<String>,
    pub homepage: Option<String>,
    pub documentation: Option<String>,
    pub publisher: Option<String>,
    #[default]
    #[search(sortable)]
    pub downloads: i64,
    #[default]
    pub recent_downloads: i64,
    pub first_published_at: Timestamp,
    #[search(sortable)]
    pub last_published_at: Timestamp,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl Searchable for Package {}

#[factory(Package)]
pub struct PackageFactory;

impl PackageFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Package> {
        create!(Package {
            name: format!("laravel-{}", fake.unique().slug()),
            description: fake.sentence(),
            version: "0.1.0",
            laravel_requirement: "^0.3",
            first_published_at: laravel::now(),
            last_published_at: laravel::now(),
        })
    }
}
