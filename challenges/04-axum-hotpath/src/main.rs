#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

#[tokio::main]
async fn main() {
    #[cfg(feature = "dhat-heap")]
    let _profiler = dhat::Profiler::new_heap();

    let catalog_size = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(100_000);

    eprintln!("Generating catalog with {} products...", catalog_size);
    let app = axum_hotpath::build_router(catalog_size);

    let addr = "0.0.0.0:3000";
    eprintln!("Server listening on http://{}", addr);
    eprintln!("Try: curl 'http://localhost:3000/search?q=premium&category=electronics&max_price=100'");
    eprintln!("Load test: k6 run load_test.js");

    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
