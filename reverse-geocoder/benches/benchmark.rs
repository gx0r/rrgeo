use criterion::{criterion_group, criterion_main, Criterion};
use reverse_geocoder::ReverseGeocoder;
use std::sync::LazyLock;

static GEOCODER: LazyLock<ReverseGeocoder> = LazyLock::new(ReverseGeocoder::new);

fn criterion_benchmark(c: &mut Criterion) {
    c.bench_function("search", |b| b.iter(|| GEOCODER.search((45.0, 54.0))));
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
