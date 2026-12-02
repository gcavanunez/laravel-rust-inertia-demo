use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Contact, User};

#[model]
pub struct Note {
    pub id: i64,
    pub body: String,
    pub contact_id: i64,
    pub user_id: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub contact: BelongsTo<Contact>,
    #[belongs_to]
    pub user: BelongsTo<User>,
}

#[factory(Note)]
pub struct NoteFactory;

impl NoteFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Note> {
        create!(Note {
            body: fake.paragraph(),
            contact: Contact::factory(),
            user: User::factory(),
        })
    }
}
