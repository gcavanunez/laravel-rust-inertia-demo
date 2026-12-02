use laravel::inertia::{self, HttpResponse, Inertia, Page, props};
use laravel::prelude::*;

const ORDER_ID: i64 = 900_719_925_474_099_988;

#[laravel::query]
pub struct Options {
    #[default = true]
    preserve: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct Order {
    #[validate(required)]
    pub id: i64,
}

pub async fn show(Query(Options { preserve }): Query<Options>) -> Page {
    inertia::render(
        "Features/DataLoading/BigIntegers",
        props! {
            preserve,
            orderId => ORDER_ID,
            expectedOrderId => ORDER_ID.to_string(),
            customerId => 42,
        },
    )
    .preserve_big_integers(preserve)
}

pub async fn store(inertia: Inertia, Valid(order): Valid<Order>) -> HttpResponse {
    inertia.flash("receivedOrderId", order.id.to_string()).back()
}
