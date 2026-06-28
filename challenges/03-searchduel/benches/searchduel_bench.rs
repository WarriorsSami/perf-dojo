use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};
use rand::{Rng, RngExt};
use searchduel::*;

// ============================================================================
// Duel 1: String Search
// ============================================================================

fn bench_string_search(c: &mut Criterion) {
    let mut group = c.benchmark_group("string_search");

    for size in [1_000, 10_000, 100_000] {
        // Build a haystack of `size` chars, place needle near the end
        let padding: String = "abcdefghij ".repeat(size / 11);
        let haystack = format!("{}the elusive target phrase hides here{}", padding, " end");
        let needle = "elusive target phrase";

        group.bench_with_input(
            BenchmarkId::new("naive", size),
            &(&haystack, needle),
            |b, (h, n)| b.iter(|| string_search::naive_search(std::hint::black_box(h), std::hint::black_box(n))),
        );

        group.bench_with_input(
            BenchmarkId::new("stdlib", size),
            &(&haystack, needle),
            |b, (h, n)| b.iter(|| string_search::stdlib_search(std::hint::black_box(h), std::hint::black_box(n))),
        );

        group.bench_with_input(
            BenchmarkId::new("regex_cold", size),
            &(&haystack, needle),
            |b, (h, n)| b.iter(|| string_search::regex_search(std::hint::black_box(h), std::hint::black_box(n))),
        );

        let re = regex::Regex::new(&regex::escape(needle)).unwrap();
        group.bench_with_input(
            BenchmarkId::new("regex_precompiled", size),
            &(&haystack, &re),
            |b, (h, re)| b.iter(|| string_search::regex_precompiled_search(std::hint::black_box(h), std::hint::black_box(re))),
        );

        group.bench_with_input(
            BenchmarkId::new("yours", size),
            &(&haystack, needle),
            |b, (h, n)| b.iter(|| string_search::your_search(std::hint::black_box(h), std::hint::black_box(n))),
        );
    }

    group.finish();
}

// ============================================================================
// Duel 2: Key-Value Lookup
// ============================================================================

fn bench_kv_lookup(c: &mut Criterion) {
    let mut group = c.benchmark_group("kv_lookup");

    for data_size in [100, 1_000, 10_000] {
        let data = generate_kv_data(data_size);
        let queries = generate_queries(&data, 1_000, 0.8);

        group.bench_with_input(
            BenchmarkId::new("hashmap", data_size),
            &(&data, &queries),
            |b, (d, q)| b.iter(|| kv_lookup::hashmap_lookup(std::hint::black_box(d), std::hint::black_box(q))),
        );

        group.bench_with_input(
            BenchmarkId::new("btreemap", data_size),
            &(&data, &queries),
            |b, (d, q)| b.iter(|| kv_lookup::btreemap_lookup(std::hint::black_box(d), std::hint::black_box(q))),
        );

        group.bench_with_input(
            BenchmarkId::new("sorted_vec", data_size),
            &(&data, &queries),
            |b, (d, q)| b.iter(|| kv_lookup::sorted_vec_lookup(std::hint::black_box(d), std::hint::black_box(q))),
        );

        // Only run linear scan for small data (it's O(n*m), gets brutal)
        if data_size <= 1_000 {
            group.bench_with_input(
                BenchmarkId::new("linear", data_size),
                &(&data, &queries),
                |b, (d, q)| b.iter(|| kv_lookup::linear_lookup(std::hint::black_box(d), std::hint::black_box(q))),
            );
        }
    }

    group.finish();
}

// ============================================================================
// Duel 3: Sorting
// ============================================================================

fn bench_sorting(c: &mut Criterion) {
    let mut group = c.benchmark_group("sorting");

    for size in [100, 1_000, 10_000] {
        let mut rng = rand::rng();
        let data: Vec<u64> = (0..size).map(|_| rng.random_range(0..10_000)).collect();

        group.bench_with_input(
            BenchmarkId::new("std_sort", size),
            &data,
            |b, data| {
                b.iter_batched(|| data.clone(), |mut d| sorting::std_sort(&mut d),
                    criterion::BatchSize::SmallInput)
            },
        );

        group.bench_with_input(
            BenchmarkId::new("std_unstable", size),
            &data,
            |b, data| {
                b.iter_batched(|| data.clone(), |mut d| sorting::std_unstable_sort(&mut d),
                    criterion::BatchSize::SmallInput)
            },
        );

        // Only run selection sort for small sizes
        if size <= 1_000 {
            group.bench_with_input(
                BenchmarkId::new("selection", size),
                &data,
                |b, data| {
                    b.iter_batched(|| data.clone(), |mut d| sorting::selection_sort(&mut d),
                        criterion::BatchSize::SmallInput)
                },
            );
        }

        group.bench_with_input(
            BenchmarkId::new("counting", size),
            &data,
            |b, data| {
                b.iter_batched(|| data.clone(), |mut d| sorting::counting_sort(&mut d, 9999),
                    criterion::BatchSize::SmallInput)
            },
        );
    }

    group.finish();
}

// ============================================================================
// Duel 4: Summing
// ============================================================================

fn bench_summing(c: &mut Criterion) {
    let mut group = c.benchmark_group("summing");

    for size in [1_000, 100_000, 1_000_000] {
        let data: Vec<f64> = (0..size).map(|i| (i as f64) * 0.001).collect();

        group.bench_with_input(
            BenchmarkId::new("indexed", size),
            &data,
            |b, data| b.iter(|| summing::sum_indexed(std::hint::black_box(data))),
        );

        group.bench_with_input(
            BenchmarkId::new("iterator", size),
            &data,
            |b, data| b.iter(|| summing::sum_iterator(std::hint::black_box(data))),
        );

        group.bench_with_input(
            BenchmarkId::new("chunked", size),
            &data,
            |b, data| b.iter(|| summing::sum_chunked(std::hint::black_box(data))),
        );

        group.bench_with_input(
            BenchmarkId::new("fold", size),
            &data,
            |b, data| b.iter(|| summing::sum_fold(std::hint::black_box(data))),
        );
    }

    group.finish();
}

criterion_group!(benches, bench_string_search, bench_kv_lookup, bench_sorting, bench_summing);
criterion_main!(benches);
