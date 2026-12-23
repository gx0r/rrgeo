use axum::{extract::Query, http::StatusCode, response::IntoResponse, routing::get, Json, Router};
use reverse_geocoder::ReverseGeocoder;
use serde::Deserialize;
use std::sync::LazyLock;
use tokio::net::TcpListener;

static GEOCODER: LazyLock<ReverseGeocoder> = LazyLock::new(ReverseGeocoder::new);

#[tokio::main]
async fn main() {
    tracing_subscriber::fmt::init();

    let app = Router::new().route("/", get(query));
    let addr = "127.0.0.1:3000";

    let listener = TcpListener::bind(addr).await.unwrap();

    tracing::debug!("listening on {}", addr);

    axum::serve(listener, app.into_make_service())
        .await
        .unwrap();
}

#[derive(Debug, Deserialize)]
struct LatLong {
    lat: f64,
    long: f64,
}

async fn query(Query(params): Query<LatLong>) -> impl IntoResponse {
    let loc = GEOCODER.search((params.lat, params.long));
    (StatusCode::OK, Json(loc))
}
