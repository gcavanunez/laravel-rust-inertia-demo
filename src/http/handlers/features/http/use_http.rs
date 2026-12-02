use laravel::prelude::*;
use serde_json::{Value, json};

#[laravel::input]
#[validate(authenticated)]
pub struct Greeting {
    pub name: Option<String>,
}

pub async fn store(Valid(greeting): Valid<Greeting>) -> Json<Value> {
    let name = greeting.name.unwrap_or_else(|| "World".to_owned());

    Json(json!({
        "message": format!("Hello, {name}!"),
        "timestamp": laravel::now().timestamp(),
    }))
}
