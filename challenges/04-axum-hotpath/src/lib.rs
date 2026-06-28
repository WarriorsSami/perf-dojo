// ============================================================================
// perf-dojo / Challenge 04: Axum Hot Path
// ============================================================================
//
// A simple HTTP server with a product search endpoint. It works, but
// under load it falls apart. Your mission:
//
//   1. Run the server, load test it with k6 or oha.
//   2. Profile the server WHILE it's under load (samply attach / perf record).
//   3. Find the hot path bottlenecks.
//   4. Fix them, re-run load test, compare.
//
// TARGET: p95 < 50ms at 500 concurrent users.
// CURRENT: ... you'll find out. 😈
//
// There are at least 5 performance issues.
//
// ============================================================================

use axum::{extract::Query, routing::get, Json, Router};
use regex::Regex;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

// ============================================================================
// Data model
// ============================================================================

#[derive(Debug, Clone, Serialize)]
pub struct Product {
    pub id: u64,
    pub name: String,
    pub description: String,
    pub price: f64,
    pub category: String,
    pub tags: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct SearchQuery {
    pub q: Option<String>,
    pub category: Option<String>,
    pub min_price: Option<f64>,
    pub max_price: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct SearchResponse {
    pub results: Vec<Product>,
    pub total: usize,
    pub query_time_ms: f64,
}

// ============================================================================
// In-memory "database"
// ============================================================================

pub fn generate_catalog(n: usize) -> Vec<Product> {
    let categories = ["Electronics", "Books", "Clothing", "Home", "Sports", "Food"];
    let adjectives = [
        "Premium", "Budget", "Deluxe", "Essential", "Professional",
        "Compact", "Portable", "Heavy-Duty", "Lightweight", "Organic",
    ];
    let nouns = [
        "Widget", "Gadget", "Tool", "Device", "Kit",
        "Set", "Pack", "Bundle", "System", "Module",
    ];
    let tag_pool = [
        "bestseller", "new", "sale", "limited", "eco-friendly",
        "imported", "handmade", "refurbished", "exclusive", "popular",
    ];

    let mut products = Vec::with_capacity(n);
    let mut rng_state: u64 = 42;

    for id in 0..n {
        rng_state = rng_state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let adj = adjectives[(rng_state / 100 % adjectives.len() as u64) as usize];
        let noun = nouns[(rng_state / 10000 % nouns.len() as u64) as usize];
        let cat = categories[(rng_state / 1000000 % categories.len() as u64) as usize];
        let price = 5.0 + (rng_state % 50000) as f64 / 100.0;

        let num_tags = 1 + (rng_state / 100000 % 4) as usize;
        let tags: Vec<String> = (0..num_tags)
            .map(|i| {
                rng_state = rng_state.wrapping_mul(6364136223846793005).wrapping_add(1);
                tag_pool[(rng_state % tag_pool.len() as u64) as usize].to_string()
            })
            .collect();

        products.push(Product {
            id: id as u64,
            name: format!("{} {} {}", adj, noun, id),
            description: format!(
                "A {} {} perfect for your {} needs. Product number {}.",
                adj.to_lowercase(), noun.to_lowercase(), cat.to_lowercase(), id
            ),
            price,
            category: cat.to_string(),
            tags,
        });
    }

    products
}

// ============================================================================
// Search handler — HERE BE BOTTLENECKS
// ============================================================================

/// Search products.
///
/// 🐌 ANTI-PATTERN: Compiles a new Regex on every request.
/// 🐌 ANTI-PATTERN: Clones the entire product for each match (no references).
/// 🐌 ANTI-PATTERN: Searches by iterating ALL products (no index).
/// 🐌 ANTI-PATTERN: Serializes every field even for list views.
/// 🐌 ANTI-PATTERN: Blocking CPU work on the async runtime (no spawn_blocking).
pub async fn search_handler(
    Query(params): Query<SearchQuery>,
    catalog: Arc<Vec<Product>>,
) -> Json<SearchResponse> {
    let start = std::time::Instant::now();

    let mut results: Vec<Product> = Vec::new();

    for product in catalog.iter() {
        let mut matches = true;

        // Text search: compile a regex per request per product 😱
        if let Some(ref query) = params.q {
            let pattern = format!("(?i){}", regex::escape(query));
            let re = Regex::new(&pattern).unwrap();
            let name_match = re.is_match(&product.name);
            let desc_match = re.is_match(&product.description);
            let tag_match = product.tags.iter().any(|t| re.is_match(t));
            if !name_match && !desc_match && !tag_match {
                matches = false;
            }
        }

        // Category filter
        if let Some(ref cat) = params.category {
            if product.category.to_lowercase() != cat.to_lowercase() {
                matches = false;
            }
        }

        // Price range filter
        if let Some(min) = params.min_price {
            if product.price < min {
                matches = false;
            }
        }
        if let Some(max) = params.max_price {
            if product.price > max {
                matches = false;
            }
        }

        if matches {
            results.push(product.clone()); // Clone the whole product
        }
    }

    // Sort by price ascending
    results.sort_by(|a, b| a.price.partial_cmp(&b.price).unwrap());

    let total = results.len();
    // Return first 50 results
    results.truncate(50);

    let elapsed = start.elapsed();

    Json(SearchResponse {
        results,
        total,
        query_time_ms: elapsed.as_secs_f64() * 1000.0,
    })
}

// ============================================================================
// Server setup
// ============================================================================

pub fn build_router(catalog_size: usize) -> Router {
    let catalog = Arc::new(generate_catalog(catalog_size));

    let catalog_for_search = catalog.clone();

    Router::new()
        .route("/health", get(|| async { "OK" }))
        .route(
            "/search",
            get(move |query: Query<SearchQuery>| {
                let cat = catalog_for_search.clone();
                async move { search_handler(query, cat).await }
            }),
        )
}
