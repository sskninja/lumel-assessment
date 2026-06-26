use axum::{Router, routing::post};
use tokio::net::TcpListener;
use utoipa::OpenApi;
use utoipa_swagger_ui::SwaggerUi;

mod error;
mod models;
mod routes;
mod state;

#[derive(OpenApi)]
#[openapi(
    paths(
        routes::set_inventory,
        routes::set_reservation_by_user,
        routes::check_status,
    ),
    components(
        schemas(
            models::SetInventory,
            models::InventoryResponse,
            models::GetUser,
            models::CheckStatus,
            models::StatusResponse,
        )
    ),
    tags(
        (name = "reservation", description = "Reservation APIs")
    )
)]
struct ApiDoc;

#[tokio::main]
async fn main() {
    let shared_state = state::init_state();

    let app = Router::new()
        .merge(SwaggerUi::new("/swagger-ui").url("/api-docs/openapi.json", ApiDoc::openapi()))
        .route("/inventory", post(routes::set_inventory))
        .route("/reserve", post(routes::set_reservation_by_user))
        .route("/status", post(routes::check_status))
        .with_state(shared_state);

    let listener = TcpListener::bind("127.0.0.1:3000").await.unwrap();
    println!("Server running on http://127.0.0.1:3000");
    println!("Swagger UI available at http://127.0.0.1:3000/swagger-ui");
    axum::serve(listener, app).await.unwrap();
}
