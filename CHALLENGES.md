# Challenge Guide

Each challenge follows the same loop: **Measure → Profile → Hypothesize → Fix → Re-measure**.

---

## Challenge 01: Word Frequency Counter ⭐⭐

**Type:** CLI tool (macro-benchmark + micro-benchmark)

**What it does:** Reads a text file, counts word frequencies, outputs the top N words sorted by count.

**The code works correctly.** But it's embarrassingly slow for large files.

### Your mission

1. Generate a test file:
   ```bash
   # Download a real corpus (War and Peace from Project Gutenberg)
   curl -o data/war_and_peace.txt https://www.gutenberg.org/files/2600/2600-0.txt
   ```

2. Establish a baseline:
   ```bash
   cargo build --release
   hyperfine --warmup 3 './target/release/wordfreq data/war_and_peace.txt'
   cargo bench -- --save-baseline before
   ```

3. Profile:
   ```bash
   cargo flamegraph --bin wordfreq -- data/war_and_peace.txt
   # or
   samply record ./target/release/wordfreq data/war_and_peace.txt
   ```

4. Find and fix performance issues ONE AT A TIME, re-benchmarking after each.

5. Try the `dhat` allocator to find allocation hotspots:
   ```bash
   cargo run --release --features dhat-heap -- data/war_and_peace.txt
   ```

### Target

Achieve at least a **5× speedup** on War and Peace (or comparable 3+ MB text file).

### Hints (try without first!)

<details>
<summary>Hint Level 1: What categories of issues exist?</summary>

There are issues in three categories:
- Regex usage
- Memory allocation patterns
- Algorithm choice

</details>

<details>
<summary>Hint Level 2: Where specifically?</summary>

1. The regex is compiled on every call to `extract_words`.
2. Every word is allocated as a new `String` even before lowercasing.
3. The intermediate `Vec<String>` is unnecessary — you could stream directly into the HashMap.
4. The `build_frequency_map` clones the key even when the entry already exists.
5. The sort function is O(n²) bubble sort instead of the standard library's O(n log n).
6. The `dedup_by` in `count_words` is pointless since the HashMap already prevents duplicates.

</details>

<details>
<summary>Hint Level 3: How to fix them?</summary>

1. Use `std::sync::LazyLock` (or `once_cell::Lazy`) to compile the regex once.
2. Skip the intermediate `to_string()` — work with `&str` slices from the regex matches.
3. Iterate regex matches directly into the HashMap instead of collecting into a Vec first.
4. Use the entry API properly, or use `*map.entry(word).or_insert(0) += 1` with the word only cloned on first insertion.
5. Replace bubble sort with `sort_by` or `sort_unstable_by`.
6. Remove the `dedup_by` call entirely.
7. BONUS: Consider using `to_ascii_lowercase()` on bytes instead of `to_lowercase()` on strings (avoids Unicode overhead for ASCII-only text).
8. BONUS: Pre-allocate the HashMap with `HashMap::with_capacity`.

</details>

### What you'll practice

- `hyperfine` for CLI macro-benchmarks
- `criterion` for micro-benchmarks with baselines
- `cargo flamegraph` or `samply` for CPU profiling
- `dhat` for allocation profiling
- The optimization loop discipline

---

## Challenge 02: Allocation Mania ⭐⭐⭐

**Type:** Data pipeline (allocation-focused profiling)

**What it does:** Parses CSV sensor readings, normalizes units, computes per-sensor statistics.

**The code works correctly.** But it allocates memory like a drunken sailor.

### Your mission

1. Establish a baseline:
   ```bash
   cargo bench -- --save-baseline before
   cargo run --release --features dhat-heap   # Check allocation count
   ```

2. Profile allocations (not CPU):
   ```bash
   cargo run --release --features dhat-heap
   # Open the DHAT viewer: https://nnethercote.github.io/dh_view/dh_view.html
   ```

3. Reduce total allocations by **80%+** without changing the output.

### Target

- Reduce total heap allocations by 80%.
- Achieve at least a **3× speedup** on the full pipeline benchmark.

### Hints

<details>
<summary>Hint Level 1: Categories</summary>

Issues fall into:
- Unnecessary String allocations
- Intermediate collections that could be eliminated
- Values that should be enums instead of Strings
- Missing capacity pre-allocation

</details>

<details>
<summary>Hint Level 2: Specific locations</summary>

1. `parse_readings`: The `split().map(to_string()).collect()` creates a `Vec<String>` per line — work with `&str` slices instead.
2. `parse_readings`: No capacity hint on the result Vec.
3. `normalize_readings`: Clones `sensor_id`, `timestamp`, and `tags` for every reading.
4. `classify_quality`: Returns a `String` for what's really a 3-variant enum.
5. `compute_stats`: Clones `sensor_id` twice per reading (once for values, once for quality).
6. `compute_stats`: Iterates the values Vec 4 separate times.
7. The entire pipeline materializes 3 intermediate collections (readings, normalized, stats groups).

</details>

<details>
<summary>Hint Level 3: Fix strategies</summary>

1. Replace `classify_quality` with a `Quality` enum. Use `&'static str` or an enum for display.
2. Use string interning or indices for `sensor_id` instead of cloning strings.
3. Work with `&str` slices from the CSV lines instead of allocating `String` per field.
4. Single-pass aggregation: compute min/max/sum/sum_of_squares in one iteration.
5. Combine parse + normalize into a single pass (avoid intermediate Vec).
6. Pre-allocate all Vecs and HashMaps with capacity hints.
7. ADVANCED: Use an arena allocator (`bumpalo`) to batch-allocate all the short-lived data.

</details>

### What you'll practice

- `dhat` crate for allocation profiling
- Understanding the DHAT viewer output
- Thinking about data ownership and lifetime design
- Trading memory layout for fewer allocations

---

## Challenge 03: Search Duel ⭐⭐

**Type:** Micro-benchmark arena (Criterion-focused)

**What it does:** Provides multiple implementations of the same operations for head-to-head comparison.

**There's no single "slow" version to fix.** Instead, your job is to understand WHY each implementation wins or loses, and to write your own that beats them.

### Your mission

1. Run all the duels:
   ```bash
   cargo bench
   ```

2. Study the results. For each duel, answer:
   - Which implementation wins?
   - At what input size does the ranking change?
   - Why does the winner win?

3. Write your own implementation for at least two duels that beats all existing ones.

4. Use `cargo-show-asm` to understand what the compiler generates:
   ```bash
   cargo asm --lib searchduel::summing::sum_iterator
   cargo asm --lib searchduel::summing::sum_chunked
   ```

5. Use `perf stat` to compare hardware counters:
   ```bash
   perf stat -e cache-misses,branch-misses,instructions ./target/release/...
   ```

### Duel Guide

| Duel | Key insight |
|------|------------|
| String Search | Regex compilation cost vs. algorithmic advantage at scale |
| KV Lookup | Hash vs. tree vs. sorted array: constant factors vs. big-O |
| Sorting | When O(n+k) counting sort crushes O(n log n) comparison sort |
| Summing | Auto-vectorization, dependency chains, and loop unrolling |

### What you'll practice

- Reading and interpreting Criterion HTML reports
- Understanding scaling behavior across input sizes
- `cargo-show-asm` for assembly inspection
- `perf stat` for hardware counter analysis
- Building intuition for when to use which data structure

---

## Challenge 04: Axum Hot Path ⭐⭐⭐⭐

**Type:** HTTP server under load (load testing + profiling)

**What it does:** Product search API with text search, category filter, and price range.

**The server works.** But under 200+ concurrent users, it melts.

### Your mission

1. Start the server:
   ```bash
   cargo run --release -- 100000
   ```

2. Smoke test:
   ```bash
   curl 'http://localhost:3000/search?q=premium&category=Electronics&max_price=100'
   ```

3. Quick load test with `oha`:
   ```bash
   oha -z 30s -c 100 'http://localhost:3000/search?q=premium'
   ```

4. Full scenario load test with `k6`:
   ```bash
   cd challenges/04-axum-hotpath
   k6 run load_test.js
   ```

5. **While k6 is running**, profile the server in another terminal:
   ```bash
   samply record -p $(pgrep axum-hotpath)
   # or
   perf record -g --call-graph dwarf -p $(pgrep axum-hotpath)
   ```

6. Fix the bottlenecks, restart the server, re-run k6, compare.

### Target

- p95 latency < 50ms at 200 concurrent VUs doing text searches.
- Error rate < 0.1%.

### Hints

<details>
<summary>Hint Level 1: Categories</summary>

- Per-request computation waste
- Memory allocation patterns
- Missing precomputation/caching
- Async runtime misuse

</details>

<details>
<summary>Hint Level 2: Specific issues</summary>

1. `Regex::new()` is called inside the request handler — compiled fresh on every request, for every product.
2. The entire catalog is scanned linearly on every request (no index).
3. Each matching product is `.clone()`d into the results Vec.
4. `category.to_lowercase()` is called on every product, every request.
5. CPU-heavy search work runs directly on the Tokio async runtime (should use `spawn_blocking` or `rayon`).

</details>

<details>
<summary>Hint Level 3: Fix strategies</summary>

1. Pre-compile the regex once per request (not per product). Better: use `str::contains` for simple substring matching and avoid regex entirely.
2. Build a category index (`HashMap<String, Vec<usize>>`) at startup. For text search, consider a simple inverted index.
3. Return references or indices instead of cloning full Product structs. Or use `Arc<Product>`.
4. Pre-lowercase category names at catalog generation time.
5. Wrap CPU-heavy work in `tokio::task::spawn_blocking` or use `rayon` for parallel search.
6. BONUS: Implement pagination properly instead of collecting all results then truncating.
7. BONUS: Add an in-memory cache for frequent queries (use `moka` or a simple `DashMap`).

</details>

### What you'll practice

- k6 scenario-based load testing
- `oha` / `wrk` for quick throughput checks
- Profiling a running server under load
- Distinguishing CPU bottlenecks from async scheduling issues
- The full measure → profile → fix → re-measure cycle in a server context

---

## Performance Report Template

After completing a challenge, write a brief report:

```markdown
# Performance Report: [Challenge Name]

## Goal
[What metric you targeted and what the acceptance threshold was]

## Baseline
[Initial measurements — include exact numbers from hyperfine/criterion/k6]

## Optimizations Applied

### Optimization 1: [Name]
- **Hypothesis:** [Why you thought this would help]
- **Change:** [What you actually changed]
- **Result:** [New measurement, % improvement]

### Optimization 2: [Name]
...

## Final Result
[Final measurements vs. baseline, total improvement factor]

## What I'd do next
[Remaining bottlenecks, diminishing returns, architectural changes]
```

This template mirrors how performance work is documented in industry. Practice writing these — they're incredibly valuable for thesis work, tech blog posts, and job interviews.
