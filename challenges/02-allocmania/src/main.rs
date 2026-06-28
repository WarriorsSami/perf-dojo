#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn main() {
    #[cfg(feature = "dhat-heap")]
    let _profiler = dhat::Profiler::new_heap();

    let data = allocmania::generate_test_data(50, 10_000);
    eprintln!("Generated {} raw lines", data.len());

    let stats = allocmania::run_pipeline(&data);

    for s in stats.iter().take(10) {
        println!(
            "{}: n={}, min={:.1}, max={:.1}, mean={:.1}, stddev={:.1}",
            s.sensor_id, s.count, s.min, s.max, s.mean, s.stddev
        );
    }

    eprintln!("Processed {} sensors", stats.len());
}
