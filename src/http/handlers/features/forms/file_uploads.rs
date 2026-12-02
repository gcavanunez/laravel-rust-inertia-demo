use laravel::http::UploadedFile;
use laravel::inertia::{HttpResponse, Inertia};
use laravel::prelude::*;

#[laravel::input]
#[validate(authenticated)]
pub struct Uploads {
    #[validate(image, max_kilobytes(2048))]
    pub photo: Option<UploadedFile>,
    #[serde(default)]
    #[validate(max_items(5), each(file, max_kilobytes(5120)))]
    pub files: Vec<UploadedFile>,
}

pub async fn store(inertia: Inertia, Valid(uploads): Valid<Uploads>) -> HttpResponse {
    let count = uploads.files.len() + usize::from(uploads.photo.is_some());

    inertia
        .flash("message", format!("Uploaded {count} file(s) successfully!"))
        .back()
}
