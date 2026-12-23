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

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::to_bytes;

    #[tokio::test]
    async fn it_serves_results_on_axum() {
        let uri = "/?lat=44.962786&long=-93.344722".parse().unwrap();
        let params = Query::<LatLong>::try_from_uri(&uri).unwrap();

        let resp = query(params).await.into_response();
        assert_eq!(resp.status(), StatusCode::OK);

        let body = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        let body = std::str::from_utf8(&body).unwrap();
        assert!(body.contains(
            r#""record":{"lat":44.9483,"lon":-93.34801,"name":"Saint Louis Park","admin1":"Minnesota","admin2":"Hennepin County","cc":"US"}"#
        ));
    }
}
