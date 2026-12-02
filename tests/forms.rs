use app::models::{Contact, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn use_form_flashes_the_submitted_name(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/features/forms/use-form")
        .acting_as(&user)
        .from("/features/forms/use-form")
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("bio", ""),
            ("role", "developer"),
            ("subscribe", "1"),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Features/Forms/UseForm")
        .flash("message", "Form submitted successfully! Name: Taylor");

    app.post("/features/forms/use-form")
        .acting_as(&user)
        .from("/features/forms/use-form")
        .form([("name", ""), ("email", "nope"), ("role", "ninja")])
        .await
        .assert_redirect_back_with_errors(&["name", "email", "role"]);

    Ok(())
}

#[laravel::test]
async fn validation_uses_custom_messages(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/features/forms/validation")
        .acting_as(&user)
        .from("/features/forms/validation")
        .form([("name", ""), ("email", "bad"), ("age", "12"), ("website", "nope")])
        .await
        .assert_invalid_messages(&[
            ("name", "Please enter your full name."),
            ("email", "That doesn't look like a valid email."),
            ("age", "You must be at least 18 years old."),
            ("website", "Please enter a valid URL"),
        ]);

    app.post("/features/forms/validation")
        .acting_as(&user)
        .from("/features/forms/validation")
        .form([
            ("name", "Taylor"),
            ("email", "taylor@example.com"),
            ("age", "40"),
            ("website", ""),
        ])
        .await
        .assert_redirect_back_without_errors();

    Ok(())
}

#[laravel::test]
async fn the_secondary_form_uses_its_own_error_bag(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/features/forms/validation/secondary")
        .acting_as(&user)
        .from("/features/forms/validation")
        .form([("title", ""), ("body", "short")])
        .await
        .assert_invalid_in("secondaryForm", &["title", "body"]);

    Ok(())
}

#[laravel::test]
async fn precognition_validates_only_the_requested_fields(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/features/forms/precognition")
        .acting_as(&user)
        .header("precognition", "true")
        .header("precognition-validate-only", "username")
        .json(json!({ "username": "ab" }))
        .await
        .assert_unprocessable()
        .assert_header("precognition", "true")
        .assert_json_path("errors.username.0", "The username field must be at least 3 characters.")
        .assert_json_missing_path("errors.email");

    app.post("/features/forms/precognition")
        .acting_as(&user)
        .header("precognition", "true")
        .header("precognition-validate-only", "username")
        .json(json!({ "username": "validuser" }))
        .await
        .assert_no_content()
        .assert_header("precognition", "true")
        .assert_header("precognition-success", "true");

    app.post("/features/forms/precognition")
        .acting_as(&user)
        .header("precognition", "true")
        .header("precognition-validate-only", "password,password_confirmation")
        .json(json!({ "password": "secret123", "password_confirmation": "different" }))
        .await
        .assert_unprocessable()
        .assert_json_missing_path("errors.password")
        .assert_json_path_where("errors.password_confirmation", |messages: Vec<String>| {
            messages.len() == 1
        });

    Ok(())
}

#[laravel::test]
async fn precognitive_forms_still_submit_normally(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/features/forms/precognition")
        .acting_as(&user)
        .from("/features/forms/precognition")
        .form([
            ("username", "taylor"),
            ("email", "taylor@example.com"),
            ("password", "secret123"),
            ("password_confirmation", "secret123"),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("message", "Account created for taylor!");

    app.post("/features/forms/form-component")
        .acting_as(&user)
        .header("precognition", "true")
        .json(json!({ "name": "Taylor", "email": "taylor@example.com", "role": "designer" }))
        .await
        .assert_no_content()
        .assert_header("precognition-success", "true");

    Ok(())
}

#[laravel::test]
async fn dotted_keys_arrive_as_nested_objects(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/features/forms/dotted-keys")
        .acting_as(&user)
        .from("/features/forms/dotted-keys")
        .form([
            ("user[name]", "Taylor"),
            ("user[email]", "taylor@example.com"),
            ("address[street]", "1 Main St"),
            ("address[city]", "Little Rock"),
            ("tags[]", "rust"),
            ("tags[]", "laravel"),
        ])
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("message", "Form submitted successfully!")
        .flash("parsedData.address.city", "Little Rock")
        .flash("parsedData.tags", json!(["rust", "laravel"]));

    app.post("/features/forms/dotted-keys")
        .acting_as(&user)
        .from("/features/forms/dotted-keys")
        .form([
            ("user[name]", ""),
            ("user[email]", ""),
            ("address[street]", ""),
            ("address[city]", ""),
        ])
        .await
        .assert_invalid_messages(&[
            ("user.name", "The name field is required."),
            ("address.city", "The city field is required."),
        ]);

    Ok(())
}

#[laravel::test]
async fn file_uploads_are_counted(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/features/forms/file-uploads")
        .acting_as(&user)
        .from("/features/forms/file-uploads")
        .attach("photo", Attachment::fake_image("photo.png", 32, 32))
        .attach("files[0]", Attachment::from_data(b"hello".to_vec(), "a.txt"))
        .attach("files[1]", Attachment::from_data(b"world".to_vec(), "b.txt"))
        .follow_redirects()
        .await
        .assert_inertia()
        .flash("message", "Uploaded 3 file(s) successfully!");

    app.post("/features/forms/file-uploads")
        .acting_as(&user)
        .from("/features/forms/file-uploads")
        .attach("photo", Attachment::from_data(b"not an image".to_vec(), "photo.png"))
        .await
        .assert_redirect_back_with_errors(&["photo"]);

    Ok(())
}

#[laravel::test]
async fn optimistic_toggles_can_fail_on_purpose(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let contact = create!(Contact::factory() { is_favorite: false }).await?;
    let path = format!("/features/forms/optimistic-toggle/{}", contact.id);

    app.post(&path)
        .acting_as(&user)
        .from("/features/forms/optimistic-updates")
        .form([("simulate_error", "1")])
        .await
        .assert_redirect_back_with_errors(&["contact"]);

    app.post(&path)
        .acting_as(&user)
        .from("/features/forms/optimistic-updates")
        .follow_redirects()
        .await
        .assert_inertia()
        .component("Features/Forms/OptimisticUpdates")
        .flash("message", "Added to favorites.");

    assert!(Contact::find_or_fail(contact.id).await?.is_favorite);

    Ok(())
}

#[laravel::test]
async fn the_wayfinder_page_receives_a_sample_contact(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;
    let contact = Contact::factory().create().await?;

    app.get("/features/forms/wayfinder")
        .acting_as(&user)
        .await
        .assert_inertia()
        .component("Features/Forms/Wayfinder")
        .equals("sampleContact.id", contact.id);

    Ok(())
}
