use reverse_geocoder::ReverseGeocoder;
use serde::Deserialize;
use std::sync::LazyLock;
use warp::Filter;

#[derive(Deserialize)]
struct LatLong {
    lat: f64,
    long: f64,
}

static GEOCODER: LazyLock<ReverseGeocoder> = LazyLock::new(ReverseGeocoder::new);

#[tokio::main]
async fn main() {
    let route = warp::any()
        .and(warp::query::<LatLong>())
        .map(|lat_long: LatLong| {
            warp::reply::json(&GEOCODER.search((lat_long.lat, lat_long.long)))
        });

    warp::serve(route).run(([127, 0, 0, 1], 3000)).await;
}
