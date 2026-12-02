pub mod dotted_keys;
pub mod file_uploads;
pub mod form_component;
pub mod optimistic_toggles;
pub mod optimistic_updates;
pub mod precognition;
pub mod secondary_validation;
pub mod use_form;
pub mod validation;
pub mod wayfinder;

#[laravel::input]
#[validate(authenticated)]
pub struct ProfileForm {
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, email, max_length(255))]
    pub email: String,
    #[validate(max_length(1000))]
    pub bio: Option<String>,
    #[validate(required, one_of("developer", "designer", "manager", "other"))]
    pub role: String,
    #[serde(default)]
    pub subscribe: bool,
}
