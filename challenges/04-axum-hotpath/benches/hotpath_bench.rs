use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use axum_hotpath::*;
use std::sync::Arc;

fn bench_search_logic(c: &mut Criterion) {
    let mut group = c.benchmark_group("search_logic");

    for catalog_size in [1_000, 10_000, 100_000] {
        let catalog = Arc::new(generate_catalog(catalog_size));

        // Simulate a text search query
        group.bench_with_input(
            BenchmarkId::new("text_search", catalog_size),
            &catalog,
            |b, catalog| {
                let rt = tokio::runtime::Runtime::new().unwrap();
                b.iter(|| {
                    rt.block_on(async {
                        let query = axum::extract::Query(SearchQuery {
                            q: Some("premium".to_string()),
                            category: None,
                            min_price: None,
                            max_price: Some(100.0),
                        });
                        search_handler(query, catalog.clone()).await
                    })
                });
            },
        );

        // Simulate a category-only query (no regex)
        group.bench_with_input(
            BenchmarkId::new("category_filter", catalog_size),
            &catalog,
            |b, catalog| {
                let rt = tokio::runtime::Runtime::new().unwrap();
                b.iter(|| {
                    rt.block_on(async {
                        let query = axum::extract::Query(SearchQuery {
                            q: None,
                            category: Some("electronics".to_string()),
                            min_price: Some(10.0),
                            max_price: Some(50.0),
                        });
                        search_handler(query, catalog.clone()).await
                    })
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_search_logic);
criterion_main!(benches);
