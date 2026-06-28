use criterion::{criterion_group, criterion_main, Criterion, BenchmarkId};

fn bench_pipeline_scaling(c: &mut Criterion) {
    let mut group = c.benchmark_group("pipeline_scaling");

    for (sensors, per_sensor) in [(5, 1_000), (10, 5_000), (50, 10_000)] {
        let data = allocmania::generate_test_data(sensors, per_sensor);
        let label = format!("{}x{}", sensors, per_sensor);
        group.bench_with_input(
            BenchmarkId::new("full_pipeline", &label),
            &data,
            |b, data| b.iter(|| allocmania::run_pipeline(std::hint::black_box(data))),
        );
    }

    group.finish();
}

fn bench_individual_stages(c: &mut Criterion) {
    let data = allocmania::generate_test_data(10, 5_000);

    c.bench_function("stage_parse", |b| {
        b.iter(|| allocmania::parse_readings(std::hint::black_box(&data)))
    });

    let readings = allocmania::parse_readings(&data);
    c.bench_function("stage_normalize", |b| {
        b.iter(|| allocmania::normalize_readings(std::hint::black_box(&readings)))
    });

    let normalized = allocmania::normalize_readings(&readings);
    c.bench_function("stage_stats", |b| {
        b.iter(|| allocmania::compute_stats(std::hint::black_box(&normalized)))
    });
}

criterion_group!(benches, bench_pipeline_scaling, bench_individual_stages);
criterion_main!(benches);
