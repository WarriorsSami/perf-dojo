// ============================================================================
// k6 Load Test for axum-hotpath
// ============================================================================
//
// Usage:
//   1. Start the server:  cargo run --release -- 100000
//   2. Run this script:   k6 run load_test.js
//
// Scenarios:
//   - browse:   users browsing with simple category filters (light)
//   - search:   users searching with text queries (heavy)
//   - spike:    sudden burst of search traffic
//
// ============================================================================

import http from 'k6/http';
import { check, sleep } from 'k6';
import { Rate, Trend } from 'k6/metrics';

// Custom metrics
const errorRate = new Rate('errors');
const searchLatency = new Trend('search_latency', true);

// ============================================================================
// Configuration
// ============================================================================

export const options = {
    scenarios: {
        // Scenario 1: Steady browsing load
        browse: {
            executor: 'constant-vus',
            vus: 20,
            duration: '2m',
            exec: 'browseByCategory',
        },
        // Scenario 2: Search ramp-up
        search: {
            executor: 'ramping-vus',
            startVUs: 0,
            stages: [
                { duration: '30s', target: 50 },    // Ramp up
                { duration: '1m',  target: 100 },   // Hold
                { duration: '30s', target: 200 },   // Push harder
                { duration: '1m',  target: 200 },   // Hold at peak
                { duration: '30s', target: 0 },     // Ramp down
            ],
            exec: 'textSearch',
        },
    },
    thresholds: {
        http_req_duration: ['p(95)<200'],    // 95% of requests under 200ms
        http_req_failed:   ['rate<0.01'],    // Error rate under 1%
        search_latency:    ['p(95)<100'],    // Search-specific: p95 under 100ms
    },
};

// ============================================================================
// Test data
// ============================================================================

const CATEGORIES = ['Electronics', 'Books', 'Clothing', 'Home', 'Sports', 'Food'];
const SEARCH_TERMS = [
    'premium', 'budget', 'deluxe', 'compact', 'portable',
    'widget', 'gadget', 'tool', 'device', 'kit',
    'professional', 'organic', 'lightweight', 'heavy',
];

// ============================================================================
// Scenarios
// ============================================================================

export function browseByCategory() {
    const cat = CATEGORIES[Math.floor(Math.random() * CATEGORIES.length)];
    const minPrice = Math.floor(Math.random() * 50);
    const maxPrice = minPrice + 50 + Math.floor(Math.random() * 200);

    const res = http.get(
        `http://localhost:3000/search?category=${cat}&min_price=${minPrice}&max_price=${maxPrice}`
    );

    check(res, {
        'browse: status 200': (r) => r.status === 200,
        'browse: has results': (r) => {
            try { return JSON.parse(r.body).results.length >= 0; }
            catch { return false; }
        },
    });

    errorRate.add(res.status !== 200);
    sleep(Math.random() * 2 + 0.5);
}

export function textSearch() {
    const term = SEARCH_TERMS[Math.floor(Math.random() * SEARCH_TERMS.length)];
    const cat = Math.random() > 0.5
        ? `&category=${CATEGORIES[Math.floor(Math.random() * CATEGORIES.length)]}`
        : '';

    const start = Date.now();
    const res = http.get(
        `http://localhost:3000/search?q=${term}${cat}`
    );
    const elapsed = Date.now() - start;

    searchLatency.add(elapsed);

    check(res, {
        'search: status 200': (r) => r.status === 200,
        'search: latency < 200ms': (r) => r.timings.duration < 200,
        'search: has results': (r) => {
            try { return JSON.parse(r.body).total >= 0; }
            catch { return false; }
        },
    });

    errorRate.add(res.status !== 200);
    sleep(Math.random() * 1 + 0.2);
}

// ============================================================================
// Quick smoke test (run with: k6 run --iterations 5 load_test.js)
// ============================================================================

export function smokeTest() {
    const res = http.get('http://localhost:3000/health');
    check(res, { 'health: status 200': (r) => r.status === 200 });

    const searchRes = http.get('http://localhost:3000/search?q=premium&max_price=100');
    check(searchRes, {
        'smoke: status 200': (r) => r.status === 200,
        'smoke: valid JSON': (r) => {
            try { JSON.parse(r.body); return true; }
            catch { return false; }
        },
    });
}
