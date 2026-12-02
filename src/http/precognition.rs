use axum::body::Body;
use axum::extract::FromRequest;
use laravel::http::{IntoResponse, Json, Request, Response, StatusCode};
use laravel::validation::{InvalidInput, ValidatesRequest, ValidationError};
use serde::de::DeserializeOwned;
use serde_json::{Map, Value, json};

/// Validated input that also answers [Precognition](https://laravel.com/docs/precognition)
/// requests.
///
/// A request with the `Precognition: true` header only asks whether its input is valid, so it never
/// reaches the handler: it gets `204` when the input passes, or `422` with the errors of the fields
/// named in `Precognition-Validate-Only`. Every other request validates exactly as `Valid<T>` does.
#[derive(Debug)]
pub struct Precognitive<T>(pub T);

impl<S, T> FromRequest<S> for Precognitive<T>
where
    S: Send + Sync,
    T: DeserializeOwned + ValidatesRequest + Send,
{
    type Rejection = Response;

    async fn from_request(request: http::Request<Body>, state: &S) -> Result<Self, Response> {
        let request = Request::from_request(request, state).await.map_err(rejection)?;

        if request.header("precognition") != Some("true") {
            return request
                .validate::<T>()
                .await
                .map(Self)
                .map_err(|error| rejection(error.into()));
        }

        Err(match request.validate::<T>().await {
            Ok(_) => success(),
            Err(ValidationError::Invalid(errors)) => match requested_errors(&request, &errors) {
                errors if errors.is_empty() => success(),
                errors => failure(errors),
            },
            Err(ValidationError::Failed(error)) => rejection(error),
        })
    }
}

fn rejection(error: laravel::Error) -> Response {
    Response::from_http(axum::response::IntoResponse::into_response(error))
}

fn requested_errors(request: &Request, errors: &InvalidInput) -> Map<String, Value> {
    let only: Option<Vec<&str>> = request
        .header("precognition-validate-only")
        .map(|fields| fields.split(',').map(str::trim).collect());

    errors
        .errors()
        .iter()
        .filter(|(field, _)| only.as_ref().is_none_or(|only| only.contains(&field.as_str())))
        .map(|(field, messages)| (field.clone(), json!(messages)))
        .collect()
}

fn success() -> Response {
    precognitive(StatusCode::NO_CONTENT.into_response()).with_header("precognition-success", "true")
}

fn failure(errors: Map<String, Value>) -> Response {
    let message = errors
        .values()
        .find_map(|messages| messages.get(0))
        .cloned()
        .unwrap_or_default();

    precognitive(
        (
            StatusCode::UNPROCESSABLE_ENTITY,
            Json(json!({ "message": message, "errors": errors })),
        )
            .into_response(),
    )
}

fn precognitive(response: Response) -> Response {
    response
        .with_header("precognition", "true")
        .with_header("vary", "Precognition")
}
