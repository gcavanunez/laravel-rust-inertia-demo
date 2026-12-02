use laravel::db::seeder;
use rand::Rng;
use rand::seq::IndexedRandom;

use crate::models::{Contact, Note, Organization, User};

#[seeder]
pub async fn demo_data() -> laravel::Result<()> {
    let user = User::query()
        .filter(User::email.eq(User::DEMO_EMAIL))
        .first_or_fail()
        .await?;

    let organizations = Organization::factory().count(15).create().await?;

    let mut contacts = Contact::factory()
        .count(75)
        .recycle(&organizations)
        .create()
        .await?;

    contacts.extend(
        Contact::factory()
            .without_organization()
            .count(25)
            .create()
            .await?,
    );

    for (contact, count) in pick_contacts_for_notes(&contacts) {
        Note::factory()
            .count(count)
            .for_(Note::user, &user)
            .for_(Note::contact, contact)
            .create()
            .await?;
    }

    Ok(())
}

fn pick_contacts_for_notes(contacts: &[Contact]) -> Vec<(&Contact, usize)> {
    let mut rng = rand::rng();

    contacts
        .choose_multiple(&mut rng, 40)
        .collect::<Vec<_>>()
        .into_iter()
        .map(|contact| (contact, rng.random_range(1..=5)))
        .collect()
}
