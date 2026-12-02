use laravel::db::Condition;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Note, Organization};

#[model]
pub struct Contact {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub email: Option<String>,
    pub phone: Option<String>,
    pub organization_id: Option<i64>,
    #[default]
    pub is_favorite: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub organization: BelongsTo<Option<Organization>>,
    #[has_many]
    pub notes: HasMany<Note>,
}

impl Contact {
    pub fn name(&self) -> String {
        format!("{} {}", self.first_name, self.last_name)
    }

    pub fn matching(search: &str) -> Condition {
        Contact::first_name.contains(search)
            | Contact::last_name.contains(search)
            | Contact::email.contains(search)
    }

    pub fn is_favorited() -> Condition {
        Contact::is_favorite.eq(true)
    }
}

#[factory(Contact)]
pub struct ContactFactory;

impl ContactFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Contact> {
        create!(Contact {
            first_name: fake.first_name(),
            last_name: fake.last_name(),
            email: fake.unique().email(),
            phone: fake.phone_number(),
            organization: Organization::factory(),
            is_favorite: fake.boolean(20),
        })
    }

    pub fn favorite(self) -> Self {
        self.state(|contact, _| contact.is_favorite(true))
    }

    pub fn without_organization(self) -> Self {
        self.state(|contact, _| contact.organization_id(None::<i64>))
    }
}
