use laravel::db::Condition;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::Contact;

#[model]
pub struct Organization {
    pub id: i64,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub contacts: HasMany<Contact>,
}

impl Organization {
    pub fn matching(search: &str) -> Condition {
        Organization::name.contains(search)
    }
}

#[factory(Organization)]
pub struct OrganizationFactory;

impl OrganizationFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Organization> {
        create!(Organization { name: fake.company() })
    }
}
