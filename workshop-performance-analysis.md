# Performance Analysis Workshop
## Benchmarking · Profiling · Load Testing — With a Rust Focus

---

## Part 0 — Why Performance Analysis Matters

Performance is a feature. Users abandon CLIs that feel sluggish, servers that time out under moderate load, and libraries that bottleneck the caller's hot path. But "make it faster" is not engineering — it's a wish. Performance *analysis* turns that wish into a disciplined, evidence-based process.

### The Three Pillars

| Concern | Core Question | Typical Output |
|---------|--------------|----------------|
| **Benchmarking** | "How fast is this *specific operation* under controlled conditions?" | Wall-clock time, throughput (ops/sec), statistical distribution |
| **Profiling** | "Where is time (or memory, or I/O) actually being spent?" | Flame graphs, call trees, allocation histograms |
| **Load Testing** | "How does the *whole system* behave under realistic or extreme concurrent traffic?" | Latency percentiles (p50/p95/p99), error rates, saturation points |

These three are complementary, not interchangeable:

- **Benchmarking without profiling** tells you *that* something is slow, but not *why*.
- **Profiling without benchmarking** tells you *where* time goes, but not whether the total time is acceptable.
- **Load testing without either** tells you the system breaks at 5,000 RPS, but not which component to fix first.

### The Cardinal Rule

> **Measure first. Hypothesize second. Optimize third. Measure again.**

Premature optimization is the root of all evil (Knuth), but *premature measurement* is the root of all misleading conclusions. A good performance initiative follows this loop:

```
  ┌─────────────────────────────────────────────┐
  │  1. Define the goal (latency target, etc.)  │
  │  2. Benchmark the current state             │
  │  3. Profile to find the bottleneck          │
  │  4. Hypothesize a fix                       │
  │  5. Implement the fix                       │
  │  6. Re-benchmark to validate                │
  │  7. If goal not met → go to 3               │
  └─────────────────────────────────────────────┘
```

This loop prevents the classic trap: spending a week hand-optimizing a function that accounts for 2% of total runtime.

---

## Part 1 — Benchmarking

### 1.1 What Benchmarking Is (and Isn't)

Benchmarking measures the performance of an **isolated unit** under **controlled conditions**. The goal is *reproducibility* and *comparability* — you want to answer: "Is version B faster than version A?"

Benchmarking is **not** a simulation of production. It strips away noise (network jitter, OS scheduling, disk contention) to isolate signal. That's its strength *and* its limitation.

### 1.2 Micro-benchmarks vs. Macro-benchmarks

**Micro-benchmarks** measure a single function or a tight code path — hashing 1 KB of data, parsing a single JSON document, sorting a 10,000-element vector.

**Macro-benchmarks** measure a larger workflow — cloning a repository end-to-end, running a full CLI command, processing an entire dataset.

**Pros of micro-benchmarks:**
- Extremely precise, low variance.
- Easy to write, fast to run.
- Great for comparing algorithm choices.

**Cons of micro-benchmarks:**
- Can mislead: the function you're optimizing may not be the bottleneck in context.
- Cache effects, branch prediction, and inlining can make isolated measurements unrealistic.
- "Death by a thousand cuts" issues (many small allocations) are invisible.

**Pros of macro-benchmarks:**
- Reflect real-world behavior more closely.
- Catch integration-level performance issues (serialization overhead, I/O interplay).

**Cons of macro-benchmarks:**
- Higher variance, harder to attribute improvements.
- Slower feedback loop.

**Practical advice:** use micro-benchmarks for algorithm/data-structure selection; use macro-benchmarks for end-to-end regression tracking.

### 1.3 Tooling: Criterion.rs (Micro-benchmarks in Rust)

Criterion is the gold standard for Rust micro-benchmarks. It provides statistical rigor out of the box: warm-up, iterative sampling, outlier detection, and automatic comparison against a saved baseline.

#### Setup

```toml
# Cargo.toml
[dev-dependencies]
criterion = { version = "0.5", features = ["html_reports"] }

[[bench]]
name = "my_benchmarks"
harness = false
```

#### Anatomy of a Criterion Benchmark

```rust
// benches/my_benchmarks.rs
use criterion::{std::hint::black_box, criterion_group, criterion_main, Criterion, BenchmarkId};

fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}

fn bench_fibonacci(c: &mut Criterion) {
    // Simple benchmark
    c.bench_function("fib_20", |b| {
        b.iter(|| fibonacci(std::hint::black_box(20)))
    });

    // Parameterized benchmark group — great for scaling analysis
    let mut group = c.benchmark_group("fibonacci_scaling");
    for n in [10, 15, 20, 25].iter() {
        group.bench_with_input(
            BenchmarkId::from_parameter(n),
            n,
            |b, &n| b.iter(|| fibonacci(std::hint::black_box(n))),
        );
    }
    group.finish();
}

criterion_group!(benches, bench_fibonacci);
criterion_main!(benches);
```

#### Key Concepts

- **`std::hint::black_box()`** — Prevents the compiler from optimizing away the computation. Essential; without it, LLVM can (and will) constant-fold your entire benchmark to a no-op.
- **Baseline comparison** — Criterion saves results in `target/criterion/`. On subsequent runs it tells you: "Performance has improved by 12.4% ± 2.1%." This is what makes it invaluable for regression tracking.
- **`BenchmarkGroup`** — Groups related benchmarks and generates comparison plots (HTML reports in `target/criterion/reports/`).
- **`measurement_time()`** — Override the default 5-second measurement window for very fast or very slow operations.
- **`sample_size()`** — Override the default 100 samples when you need more statistical power.

#### Running

```bash
cargo bench                    # Run all benchmarks
cargo bench -- fib_20          # Filter by name
cargo bench -- --save-baseline before_optimization
# ... make changes ...
cargo bench -- --baseline before_optimization
```

#### When Criterion Shines and When It Doesn't

**Shines:** comparing two implementations of the same trait, evaluating data structure choices, tracking regressions in CI.

**Doesn't shine:** benchmarking anything involving I/O, network calls, or complex system state. For those, reach for macro-benchmarks or load tests.

### 1.4 Tooling: `cargo bench` (Built-in, Nightly)

Rust's built-in `#[bench]` attribute is nightly-only and provides basic micro-benchmarking. It lacks Criterion's statistical analysis but is useful for quick one-off checks.

```rust
#![feature(test)]
extern crate test;

use test::Bencher;

#[bench]
fn bench_sort(b: &mut Bencher) {
    let mut data: Vec<u32> = (0..1000).rev().collect();
    b.iter(|| {
        let mut d = data.clone();
        d.sort();
        test::std::hint::black_box(d);
    });
}
```

**Pros:** zero setup, built into the language.
**Cons:** nightly-only, no statistical rigor, no baseline comparison, no HTML reports.

**Verdict:** use Criterion for anything serious. The built-in bench is fine for "I just want a quick number right now."

### 1.5 Tooling: Hyperfine (CLI / Macro-benchmarks)

Hyperfine benchmarks *entire commands* — perfect for CLI tools, scripts, or any process you invoke from a shell.

```bash
# Basic usage
hyperfine 'bit status'

# Compare two implementations
hyperfine 'git log --oneline -100' 'bit log --oneline -100'

# Warm-up runs, minimum runs, preparation commands
hyperfine --warmup 3 --min-runs 20 \
  --prepare 'sync; echo 3 | sudo tee /proc/sys/vm/drop_caches' \
  'bit clone https://example.com/repo.git /tmp/test_repo' \
  --cleanup 'rm -rf /tmp/test_repo'

# Export results for analysis
hyperfine --export-json results.json --export-markdown results.md \
  'bit status' 'git status'

# Parameterized benchmarks
hyperfine --parameter-list depth 1,5,10,50 \
  'bit log --oneline -{depth}'
```

#### Key Features

- **Statistical output** — mean, stddev, min, max, median, plus outlier warnings.
- **Warm-up runs** — `--warmup N` discards the first N runs (cache warming, JIT, etc.).
- **Preparation/cleanup** — `--prepare` runs before *each* timed run (drop caches, reset state). `--cleanup` runs after each.
- **Shell selection** — `--shell none` for zero shell overhead (useful for very fast commands).
- **Parameter sweeps** — `--parameter-list`, `--parameter-scan` for scaling analysis.
- **Export** — JSON, CSV, Markdown, AsciiDoc.

#### Hyperfine Best Practices

1. Always use `--warmup` (at least 3) to avoid cold-start bias.
2. For I/O-bound benchmarks, consider dropping OS caches in `--prepare`.
3. Use `--shell none` when benchmarking sub-millisecond commands to avoid shell startup overhead.
4. Run on a quiet machine (no browser, no Spotify, no Docker builds in the background).
5. Pin CPU frequency if possible (`cpupower frequency-set -g performance` on Linux).

### 1.6 Tooling: Divan (Newer Alternative to Criterion)

[Divan](https://github.com/nvzqz/divan) is a newer Rust benchmarking framework — simpler API, faster compilation, allocation counting built-in.

```rust
fn main() {
    divan::main();
}

#[divan::bench(args = [10, 20, 30])]
fn fibonacci(n: u64) -> u64 {
    match n {
        0 => 0,
        1 => 1,
        _ => fibonacci(n - 1) + fibonacci(n - 2),
    }
}
```

**Pros:** cleaner attribute-based API, faster to compile than Criterion, built-in `#[divan::bench(allocs)]` for allocation tracking.
**Cons:** newer ecosystem, fewer integrations, less battle-tested.

**Verdict:** worth evaluating for new projects; Criterion remains the safer default for mature codebases.

### 1.7 Common Benchmarking Pitfalls

1. **Dead code elimination** — always use `std::hint::black_box()` or consume the result.
2. **Constant folding** — if inputs are compile-time constants, the compiler may precompute the answer.
3. **Benchmark is too fast** — if your operation takes < 1 ns, you're measuring loop overhead, not your code.
4. **Benchmark is too slow** — if each iteration takes 30 seconds, you'll wait forever for statistical significance. Reduce input size or scope.
5. **Cache effects** — running the same small dataset repeatedly keeps it in L1. Real workloads may not.
6. **Allocator effects** — `jemalloc` vs. system allocator can swing results by 20%+. Be aware of and document which allocator is in play.
7. **Profile-guided optimization (PGO) and LTO** — benchmarks run in `release` mode, but your `release` profile may differ from production. Document your `Cargo.toml` `[profile.bench]` settings.

---

## Part 2 — Profiling

### 2.1 What Profiling Is

Profiling answers: *"Where is the time going?"* — or more broadly, where are *resources* (CPU cycles, memory allocations, cache misses, I/O waits) being consumed?

Profiling is the **diagnostic** complement to benchmarking's **measurement**. If benchmarking is the thermometer, profiling is the MRI.

### 2.2 Sampling vs. Instrumentation Profiling

**Sampling profilers** periodically interrupt the program and record the current call stack. They're low-overhead (1-5%) and great for finding hot spots.

**Instrumentation profilers** inject measurement code at every function entry/exit. They're precise but high-overhead (10-100x slowdown), which can distort the results they're measuring.

| Aspect | Sampling | Instrumentation |
|--------|----------|-----------------|
| Overhead | Low (1–5%) | High (10–100×) |
| Precision | Statistical (can miss short functions) | Exact call counts |
| Best for | Finding hot spots in CPU-bound code | Understanding call structure, coverage |
| Examples | `perf`, `samply`, Instruments | `callgrind`, `tracing` spans |

**Practical advice:** start with sampling profilers. Only reach for instrumentation when you need exact call counts or when the hot spot is too short for sampling to catch.

### 2.3 Tooling: `perf` (Linux)

`perf` is the Swiss Army knife of Linux performance analysis. It's a sampling profiler that uses hardware performance counters.

#### Basic CPU Profiling

```bash
# Record a profile (sampling call stacks at ~99 Hz)
perf record -g --call-graph dwarf ./target/release/my_binary

# Display the results as a TUI
perf report

# Common useful events
perf stat ./target/release/my_binary
# → Shows: cycles, instructions, cache-misses, branch-misses, IPC, etc.
```

#### Generating Flame Graphs with `perf`

```bash
# Record
perf record -g --call-graph dwarf -F 99 ./target/release/my_binary

# Convert to flame graph (using Brendan Gregg's scripts)
perf script | stackcollapse-perf.pl | flamegraph.pl > flamegraph.svg

# Or use inferno (Rust rewrite, recommended)
perf script | inferno-collapse-perf | inferno-flamegraph > flamegraph.svg
```

#### Tips for Rust + `perf`

- Compile with `debug = true` in your release profile to get symbol names:
  ```toml
  [profile.release]
  debug = true       # DWARF symbols, minimal perf impact
  ```
- Use `--call-graph dwarf` (not `fp`) because Rust doesn't maintain frame pointers by default.
- Alternatively, compile with `-C force-frame-pointers=yes` and use `--call-graph fp` for lower overhead.

### 2.4 Tooling: `samply` (Cross-platform, Rust-friendly)

[samply](https://github.com/mstange/samply) is a sampling profiler that outputs Firefox Profiler–compatible profiles. It works on Linux and macOS and has excellent Rust symbol demangling.

```bash
cargo install samply

# Profile a release binary
samply record ./target/release/my_binary

# Opens Firefox Profiler in your browser automatically
# Flame graphs, timeline, markers, call trees — all interactive.
```

**Pros:** cross-platform (Linux + macOS), beautiful interactive UI via Firefox Profiler, zero-config Rust support.
**Cons:** less granular hardware counter access than `perf`.

**Verdict:** this is often the fastest path from "I wonder why it's slow" to "oh, *that's* why." Highly recommended as your default profiler.

### 2.5 Tooling: Instruments (macOS)

If you're on your M1 MacBook Air, Xcode's Instruments is the native profiling tool. It provides Time Profiler, Allocations, Leaks, System Trace, and more.

```bash
# From the command line (after installing Xcode CLI tools)
xcrun xctrace record --template 'Time Profiler' \
  --launch ./target/release/my_binary

# Or open Instruments.app → choose template → target your binary
```

**Pros:** deep macOS/ARM integration, excellent memory profiling, native GUI.
**Cons:** macOS only, can be overwhelming.

### 2.6 Tooling: `cargo-flamegraph`

A convenience wrapper that combines `perf`/`dtrace` + inferno into a single Cargo command.

```bash
cargo install flamegraph

# Profile the binary
cargo flamegraph --bin my_binary -- [args]

# Profile a specific benchmark
cargo flamegraph --bench my_benchmarks -- --bench fib_20

# Profile tests
cargo flamegraph --test integration_tests
```

Generates `flamegraph.svg` in the project root. Simple, fast, effective.

### 2.7 Tooling: Valgrind / Cachegrind / Callgrind / DHAT

Valgrind's tool suite provides instrumentation-based analysis. Heavy, but thorough.

```bash
# Callgrind — instruction-level profiling (very slow, very precise)
valgrind --tool=callgrind ./target/release/my_binary
kcachegrind callgrind.out.*    # Interactive viewer

# Cachegrind — cache and branch prediction simulation
valgrind --tool=cachegrind ./target/release/my_binary

# DHAT — heap allocation profiling
valgrind --tool=dhat ./target/release/my_binary
# Opens an interactive HTML viewer
```

**Rust-specific alternative for DHAT:**

```toml
[dependencies]
dhat = "0.3"
```

```rust
#[cfg(feature = "dhat")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn main() {
    #[cfg(feature = "dhat")]
    let _profiler = dhat::Profiler::new_heap();

    // ... your code ...
}
```

This gives you allocation profiling with zero Valgrind overhead — extremely useful for finding "death by a thousand allocations."

### 2.8 Tooling: `cargo-instruments` and `cargo-profiler`

```bash
# cargo-instruments (macOS only, wraps Xcode Instruments)
cargo install cargo-instruments
cargo instruments --bin my_binary --template time

# cargo-profiler (wraps callgrind/cachegrind)
cargo install cargo-profiler
cargo profiler callgrind --bin my_binary
```

### 2.9 Tooling: Tracy (Real-time Frame Profiler)

[Tracy](https://github.com/wolfpld/tracy) is a real-time profiler designed for games and frame-based applications, but it's equally powerful for any Rust application with the `tracing-tracy` crate.

```toml
[dependencies]
tracing = "0.1"
tracing-tracy = "0.11"
tracing-subscriber = "0.3"
```

```rust
use tracing_subscriber::layer::SubscriberExt;

fn main() {
    tracing::subscriber::set_global_default(
        tracing_subscriber::registry()
            .with(tracing_tracy::TracyLayer::default()),
    ).unwrap();

    // Any #[tracing::instrument] or tracing::info_span! will appear in Tracy
}
```

**Pros:** real-time visualization, nanosecond precision, memory tracking, lock contention, GPU profiling.
**Cons:** requires running the Tracy viewer application, more setup.

### 2.10 How to Read a Flame Graph

Flame graphs are the single most useful profiling visualization. Here's how to read them:

```
              ┌───────────────────────┐
              │     do_work (70%)     │  ← Wide = lots of time
              ├───────────┬───────────┤
              │ parse(40%)│ emit(30%) │  ← Children = callees
              ├─────┬─────┤           │
              │alloc│regex│           │  ← Narrow = less time
              │(15%)│(25%)│           │
              └─────┴─────┴───────────┘
```

- **X-axis** — width represents proportion of total samples (time), NOT chronological order.
- **Y-axis** — stack depth. Bottom is `main()`, top is leaf functions.
- **Hot spots** — look for wide plateaus at the *top* of the graph. Those are leaf functions consuming lots of time.
- **Actionable insight** — if `regex::find` is 25% of your time, that's your target. Can you compile the regex once? Cache results? Use a simpler pattern?

### 2.11 Memory Profiling Specifically

Beyond CPU, memory profiling is critical for Rust applications — even though Rust prevents leaks at the language level, you can still have:

- **Excessive allocations** — creating and dropping thousands of small `Vec`s or `String`s in a loop.
- **Peak memory** — holding too much data in memory simultaneously.
- **Fragmentation** — pathological allocation patterns that waste virtual address space.

Tools for memory profiling in Rust:

| Tool | What It Measures | Platform |
|------|-----------------|----------|
| `dhat` (crate) | Allocation count, size, lifetime | All |
| `jemalloc-ctl` | Allocator stats, fragmentation | Linux, macOS |
| Valgrind DHAT | Heap analysis | Linux |
| Instruments (Allocations) | Live allocation tracking | macOS |
| `bytehound` | Heap profiler with timeline | Linux |
| `heaptrack` | Allocation tracking + flamegraphs | Linux |

### 2.12 Profiling Pitfalls

1. **Release mode** — always profile release builds. Debug builds have wildly different performance characteristics (no inlining, bounds checks everywhere, different codegen).
2. **Debug symbols** — keep `debug = true` in your release profile for profiling. It doesn't affect runtime performance meaningfully but gives you readable stack traces.
3. **Observer effect** — instrumentation profilers slow the program, which can change the bottleneck. A function that's I/O-bound in production may appear CPU-bound under Callgrind.
4. **Inlining** — LLVM aggressively inlines small functions. Your flame graph may attribute time to the *caller*, not the actual hot function. Use `#[inline(never)]` temporarily to get clearer attribution.
5. **Async code** — profiling async Rust is harder because `tokio::spawn` and `.await` points break the call stack. Use `tokio-console` or `tracing` spans for async profiling.

---

## Part 3 — Load Testing

### 3.1 What Load Testing Is

Load testing measures how a **system** (not a function, not a binary — a running *system*) behaves under concurrent traffic. It answers questions like:

- What's the p99 latency at 1,000 concurrent users?
- At what RPS does the error rate exceed 1%?
- Does memory grow linearly with connections, or is there a leak?
- What happens when a downstream dependency is slow?

### 3.2 Types of Load Tests

| Type | Goal | Duration | Traffic Pattern |
|------|------|----------|-----------------|
| **Smoke test** | Basic sanity | 1–2 min | Minimal (5–10 VUs) |
| **Load test** | Expected traffic | 10–30 min | Ramp to expected peak |
| **Stress test** | Find breaking point | 15–45 min | Ramp beyond expected peak |
| **Spike test** | Sudden burst | 5–15 min | Sudden 10× surge |
| **Soak test** | Long-term stability | 1–8 hours | Steady moderate load |
| **Breakpoint test** | Find absolute max | Variable | Incrementally increase until failure |

### 3.3 Key Metrics

- **Throughput** — requests per second (RPS) the system can sustain.
- **Latency percentiles** — p50 (median), p95, p99, p99.9. Averages lie; percentiles tell the truth. If your p50 is 20 ms but your p99 is 2,000 ms, one in a hundred users is having a terrible time.
- **Error rate** — percentage of requests returning 4xx/5xx or timing out.
- **Saturation** — CPU, memory, file descriptors, connection pool utilization. When any resource hits ~80%, you're approaching the ceiling.

### 3.4 Tooling: k6 (by Grafana Labs)

k6 is the modern standard for load testing HTTP services. It's written in Go, scripted in JavaScript, and outputs beautiful real-time metrics.

#### Installation

```bash
# macOS
brew install k6

# Linux (Debian/Ubuntu)
sudo apt install k6

# Or from GitHub releases
```

#### Basic k6 Script

```javascript
// load_test.js
import http from 'k6/http';
import { check, sleep } from 'k6';

export const options = {
  stages: [
    { duration: '30s', target: 20 },   // Ramp up to 20 VUs
    { duration: '1m',  target: 20 },   // Hold at 20 VUs
    { duration: '10s', target: 0 },    // Ramp down
  ],
  thresholds: {
    http_req_duration: ['p(95)<200'],   // 95% of requests under 200ms
    http_req_failed:   ['rate<0.01'],   // Error rate under 1%
  },
};

export default function () {
  const res = http.get('http://localhost:8080/api/status');

  check(res, {
    'status is 200':       (r) => r.status === 200,
    'body is not empty':   (r) => r.body.length > 0,
    'latency < 200ms':     (r) => r.timings.duration < 200,
  });

  sleep(1); // Think time — simulates real user pacing
}
```

#### Running

```bash
k6 run load_test.js

# With more options
k6 run --vus 50 --duration 5m load_test.js

# Output to JSON for analysis
k6 run --out json=results.json load_test.js
```

#### Advanced k6 Patterns

```javascript
// Scenario-based testing (multiple user behaviors)
export const options = {
  scenarios: {
    browse: {
      executor: 'constant-vus',
      vus: 50,
      duration: '5m',
      exec: 'browseProducts',
    },
    purchase: {
      executor: 'ramping-vus',
      startVUs: 0,
      stages: [{ duration: '5m', target: 10 }],
      exec: 'purchaseFlow',
    },
  },
};

export function browseProducts() {
  http.get('http://localhost:8080/api/products');
  sleep(Math.random() * 3);
}

export function purchaseFlow() {
  http.post('http://localhost:8080/api/cart', JSON.stringify({
    product_id: Math.floor(Math.random() * 100),
  }), { headers: { 'Content-Type': 'application/json' } });
  sleep(1);
  http.post('http://localhost:8080/api/checkout');
  sleep(2);
}
```

#### k6 + Grafana Integration

k6 can stream real-time metrics to Grafana via InfluxDB or Prometheus:

```bash
k6 run --out influxdb=http://localhost:8086/k6 load_test.js
```

This gives you live dashboards with latency distributions, error rates, and resource saturation — invaluable for soak tests.

### 3.5 Tooling: `wrk` and `wrk2`

Lightweight HTTP benchmarking tools — great for quick "what's the ceiling?" tests.

```bash
# wrk — maximum throughput test
wrk -t4 -c100 -d30s http://localhost:8080/api/status
# 4 threads, 100 connections, 30 seconds

# wrk2 — constant-rate testing (more realistic)
wrk2 -t4 -c100 -R2000 -d30s http://localhost:8080/api/status
# Same, but at a fixed 2000 RPS — measures latency under constant load
```

**`wrk` vs `wrk2`:** `wrk` measures throughput (how fast can the server go?). `wrk2` measures latency at a fixed rate (how does latency behave at 2K RPS?). For latency analysis, `wrk2` is more meaningful because `wrk` suffers from "coordinated omission" — it doesn't account for queuing delays.

**Pros:** blazing fast, minimal resource usage, great for quick ceiling tests.
**Cons:** limited scripting, no scenario modeling, no built-in thresholds.

### 3.6 Tooling: `drill`

[drill](https://github.com/fcsonline/drill) is a Rust-native load testing tool, configured via YAML.

```yaml
# benchmark.yml
concurrency: 20
base: "http://localhost:8080"
iterations: 1000

plan:
  - name: Fetch status
    request:
      url: /api/status

  - name: Create item
    request:
      url: /api/items
      method: POST
      headers:
        Content-Type: application/json
      body: '{"name": "test"}'
```

```bash
drill --benchmark benchmark.yml --stats
```

**Pros:** Rust-native, simple YAML config, good defaults.
**Cons:** less feature-rich than k6, smaller community.

### 3.7 Tooling: `oha`

[oha](https://github.com/hatoo/oha) is another Rust-native HTTP load generator — think of it as a modern, TUI-enhanced `wrk`.

```bash
# Simple load test with real-time TUI
oha -z 30s -c 100 http://localhost:8080/api/status

# With rate limiting
oha -z 30s -c 100 -q 500 http://localhost:8080/api/status
```

**Pros:** beautiful terminal UI with real-time histograms, Rust-native, HTTP/2 support.
**Cons:** less scriptable than k6.

### 3.8 Load Testing a Rust Server (Practical Example)

Suppose you have an Actix-Web or Axum server. Here's a pragmatic load testing workflow:

```
  1. Smoke test (k6, 5 VUs, 1 min) → "Does it even work?"
  2. Baseline load test (k6, 50 VUs, 10 min) → "What are normal numbers?"
  3. Stress test (k6, ramp to 500 VUs) → "Where does it break?"
  4. Profile under load (samply/perf on the server while k6 runs) → "Why does it break?"
  5. Fix → re-run baseline → compare
```

Step 4 is the critical insight: **profile the server while it's under load.** A flame graph taken during a k6 stress test shows you exactly where the server spends time under pressure — often very different from an idle profile.

### 3.9 Load Testing CLIs? (Benchmarking Overlap)

CLIs aren't "load tested" in the traditional sense (no concurrent connections), but you can stress-test them with:

- **Hyperfine** — parallel invocations via shell:
  ```bash
  hyperfine --runs 100 'bit status'
  ```
- **GNU Parallel** + timing — invoke hundreds of CLI instances and measure aggregate behavior.
- **Custom harness** — write a Rust program that spawns N processes and measures throughput/latency.

For CLI tools, the interesting load question is usually: "How does performance scale with input size?" — answered by parameterized hyperfine benchmarks.

---

## Part 4 — Cargo's Built-in Performance Tooling

### 4.1 Compilation Profiles

```toml
[profile.release]
opt-level = 3          # Max optimization
lto = "fat"            # Link-time optimization (slower build, faster binary)
codegen-units = 1      # Single codegen unit (better optimization, slower build)
panic = "abort"        # Smaller binary, no unwinding overhead
strip = true           # Strip symbols (smaller binary, but no profiling)

[profile.bench]
inherits = "release"
debug = true           # Keep debug info for profiling benchmarks
strip = false          # Don't strip — need symbols for flame graphs
```

### 4.2 `cargo build --timings`

Profiles *compilation* time, not runtime. Useful for optimizing CI build times.

```bash
cargo build --timings --release
# Generates cargo-timing.html with a waterfall chart of crate compilation
```

### 4.3 `cargo-bloat`

Analyzes binary size — which crates and functions contribute the most to your binary.

```bash
cargo install cargo-bloat

cargo bloat --release -n 20          # Top 20 functions by size
cargo bloat --release --crates       # Size contribution per crate
```

### 4.4 `cargo-expand`

Not a performance tool per se, but essential for understanding what macros expand to — which can reveal hidden allocations or expensive operations.

```bash
cargo install cargo-expand
cargo expand --lib some_module
```

### 4.5 `cargo-asm`

Inspect the generated assembly for a specific function — useful for verifying that the compiler is doing what you expect (auto-vectorization, eliding bounds checks, etc.).

```bash
cargo install cargo-show-asm

cargo asm --lib my_crate::hot_function
```

---

## Part 5 — The Performance Improvement Playbook

### 5.1 Phase 1: Define the Goal

Before touching any code, answer:

- **What metric matters?** (Latency? Throughput? Memory? Binary size? Startup time?)
- **What's the target?** ("p99 under 50ms at 10K RPS" — not "make it faster.")
- **What's the current baseline?** (Measure it!)

### 5.2 Phase 2: Macro-benchmark the Status Quo

Use hyperfine (CLI) or k6 (server) to establish a reproducible, documented baseline. Save results to files. Commit the benchmark scripts to your repo.

### 5.3 Phase 3: Profile to Find the Bottleneck

Don't guess. Profile.

```
  Is it CPU-bound? → samply / perf → flame graph
  Is it memory-bound? → dhat / heaptrack → allocation hotspots
  Is it I/O-bound? → strace / tokio-console → syscall / await analysis
  Is it contention? → tokio-console / Tracy → lock/channel analysis
```

### 5.4 Phase 4: Form a Hypothesis

"The regex compilation in `parse_header` is called 10,000 times per request. If I compile it once with `lazy_static!` or `std::sync::LazyLock`, it should eliminate 40% of CPU time in that function."

### 5.5 Phase 5: Implement the Fix

One change at a time. If you change three things, you won't know which one helped (or if they cancelled each other out).

### 5.6 Phase 6: Re-benchmark

Run the exact same macro-benchmark from Phase 2. Compare. Did you hit the target?

- **Yes →** document the improvement, move to the next bottleneck if needed.
- **No →** go back to Phase 3. The bottleneck may have shifted.

### 5.7 Common Rust-Specific Optimizations

Here's a quick reference of frequently effective optimizations in Rust:

1. **Avoid unnecessary allocations** — reuse `Vec`s, use `&str` instead of `String` where possible, prefer stack allocation.
2. **Use `Cow<str>`** — for data that's *usually* borrowed but *sometimes* owned.
3. **Compile regexes once** — `std::sync::LazyLock` or `once_cell::sync::Lazy`.
4. **Choose the right allocator** — `jemalloc` or `mimalloc` can be 10-30% faster than the system allocator for allocation-heavy workloads.
   ```toml
   [dependencies]
   tikv-jemallocator = "0.5"
   ```
   ```rust
   #[global_allocator]
   static GLOBAL: tikv_jemallocator::Jemalloc = tikv_jemallocator::Jemalloc;
   ```
5. **Use `SmallVec` / `ArrayVec`** — for vectors that are usually short (< 8 elements), avoid heap allocation entirely.
6. **Reduce monomorphization bloat** — excessive generics can blow up binary size and instruction cache pressure. Use trait objects (`dyn Trait`) for cold paths.
7. **Prefer iterators over indexed loops** — iterators enable the compiler to elide bounds checks and auto-vectorize.
8. **Use `rayon` for data parallelism** — drop-in parallelism for iterator-heavy code:
   ```rust
   use rayon::prelude::*;
   data.par_iter().map(|x| expensive(x)).collect()
   ```
9. **Profile-guided optimization (PGO)** — for maximum performance in production:
   ```bash
   # Step 1: Build instrumented binary
   RUSTFLAGS="-Cprofile-generate=/tmp/pgo-data" cargo build --release
   # Step 2: Run representative workload
   ./target/release/my_binary < representative_input.txt
   # Step 3: Merge profile data
   llvm-profdata merge -o merged.profdata /tmp/pgo-data
   # Step 4: Build optimized binary
   RUSTFLAGS="-Cprofile-use=$(pwd)/merged.profdata" cargo build --release
   ```

---

## Part 6 — Cheat Sheet: Tool Selection Matrix

```
┌──────────────────────────┬────────────────────────────────────┐
│ "I want to..."           │ Use this                           │
├──────────────────────────┼────────────────────────────────────┤
│ Compare two functions    │ Criterion (micro)                  │
│ Compare two CLI commands │ Hyperfine (macro)                  │
│ Find CPU hot spots       │ samply, perf + flamegraph          │
│ Find allocation hot spots│ dhat crate, heaptrack, bytehound   │
│ Profile on macOS         │ samply, Instruments                │
│ See generated assembly   │ cargo-asm / cargo-show-asm         │
│ Find binary bloat        │ cargo-bloat                        │
│ Load test an HTTP server │ k6 (full), wrk/wrk2 (quick), oha   │
│ Load test a gRPC server  │ ghz                                │
│ Profile under load       │ samply on server + k6 on client    │
│ Profile async Rust       │ tokio-console, tracing + Tracy     │
│ Track perf regressions   │ Criterion baselines in CI          │
│ Optimize compile times   │ cargo build --timings, cargo-bloat │
│ Understand macro output  │ cargo-expand                       │
│ Cache/branch profiling   │ perf stat, Cachegrind              │
└──────────────────────────┴────────────────────────────────────┘
```

---

## Part 7 — References and Further Reading

### Books and Long-form Resources

- **"The Rust Performance Book"** — [nnethercote.github.io/perf-book](https://nnethercote.github.io/perf-book/) — The definitive free guide to Rust-specific performance. Start here.
- **"Systems Performance" by Brendan Gregg** — The Bible of systems profiling. Covers `perf`, flame graphs, and methodology from the inventor himself.
- **"Performance Analysis and Tuning on Modern CPUs" by Denis Bakhvalov** — Deep hardware-aware optimization. Free draft at [book.easyperf.net](https://book.easyperf.net/perf_book).

### Articles and Talks

- **Brendan Gregg's Flame Graph page** — [brendangregg.com/flamegraphs.html](https://www.brendangregg.com/flamegraphs.html) — origin story, methodology, tools.
- **"How to Write Fast Rust Code"** — [likebike.com/posts/How_To_Write_Fast_Rust_Code.html](https://likebike.com/posts/How_To_Write_Fast_Rust_Code.html)
- **Nicholas Nethercote's blog** — Author of the Rust Performance Book, frequent posts on optimizing `rustc` itself. [nnethercote.github.io](https://nnethercote.github.io/)
- **"Profiling Rust Programs with perf"** — [jvns.ca/blog/2016/09/17/profiling-rust-programs-the-collatz-conjecture/](https://jvns.ca/blog/2016/09/17/profiling-rust-programs-the-collatz-conjecture/) — Julia Evans walkthrough.

### Tool Documentation

| Tool | Repository / Docs |
|------|-------------------|
| Criterion.rs | [bheisler.github.io/criterion.rs](https://bheisler.github.io/criterion.rs/book/) |
| Divan | [github.com/nvzqz/divan](https://github.com/nvzqz/divan) |
| Hyperfine | [github.com/sharkdp/hyperfine](https://github.com/sharkdp/hyperfine) |
| samply | [github.com/mstange/samply](https://github.com/mstange/samply) |
| cargo-flamegraph | [github.com/flamegraph-rs/flamegraph](https://github.com/flamegraph-rs/flamegraph) |
| Inferno | [github.com/jonhoo/inferno](https://github.com/jonhoo/inferno) |
| dhat (crate) | [docs.rs/dhat](https://docs.rs/dhat) |
| Tracy | [github.com/wolfpld/tracy](https://github.com/wolfpld/tracy) |
| tokio-console | [github.com/tokio-rs/console](https://github.com/tokio-rs/console) |
| k6 | [k6.io/docs](https://k6.io/docs/) |
| wrk2 | [github.com/giltene/wrk2](https://github.com/giltene/wrk2) |
| oha | [github.com/hatoo/oha](https://github.com/hatoo/oha) |
| drill | [github.com/fcsonline/drill](https://github.com/fcsonline/drill) |
| cargo-bloat | [github.com/nickel-org/nickel.rs](https://github.com/RazrFalcon/cargo-bloat) |
| heaptrack | [github.com/KDE/heaptrack](https://github.com/KDE/heaptrack) |
| bytehound | [github.com/koute/bytehound](https://github.com/koute/bytehound) |

*(Note: always check crates.io for the latest versions of Rust-specific tools.)*

### Community Resources

- **r/rust** — performance discussions are frequent and high quality.
- **This Week in Rust** — [this-week-in-rust.org](https://this-week-in-rust.org/) — often features performance-related crates and blog posts.
- **Rust Users Forum** — [users.rust-lang.org](https://users.rust-lang.org/) — good for "how do I profile X?" questions.

---

## Appendix A — Workshop Exercises

### Exercise 1: Criterion Micro-benchmark

Write a Criterion benchmark comparing three string search strategies:
1. `str::contains()`
2. `regex::Regex::is_match()`  
3. `memchr::memmem::find()`

Benchmark across input sizes: 1 KB, 10 KB, 100 KB, 1 MB. Generate HTML reports. Analyze which strategy wins at each size and why.

### Exercise 2: Profile and Optimize a CLI

Take a simple CLI that processes a file (e.g., word frequency counter). Profile it with `samply` or `cargo flamegraph`. Find the bottleneck. Optimize it. Re-benchmark with hyperfine to validate.

### Exercise 3: Load Test an Axum Server

Build a minimal Axum server with a `/search` endpoint that does some CPU work (e.g., regex matching against an in-memory dataset). Write a k6 script that:
1. Ramps from 0 to 100 VUs over 2 minutes.
2. Holds at 100 VUs for 5 minutes.
3. Ramps down over 30 seconds.

Set thresholds for p95 latency and error rate. While k6 runs, profile the server with `samply`. Generate a flame graph. Find the bottleneck.

### Exercise 4: Allocation Profiling

Use the `dhat` crate to profile a program that builds a large in-memory data structure (e.g., a trie or a hash map from a word list). Identify the allocation hotspots. Optimize by pre-allocating, using `SmallVec`, or restructuring the data layout. Re-run DHAT to validate.

### Exercise 5: End-to-End Performance Initiative

Combine everything into a realistic scenario:
1. Define a performance SLA for a Rust CLI or server.
2. Macro-benchmark the current state.
3. Profile to find bottlenecks.
4. Apply three targeted optimizations (one at a time, re-measuring each time).
5. Write a brief performance report documenting: baseline, each optimization, final result, and what you'd do next.

---

*Workshop authored for hands-on learning. Best experienced with a terminal open and `cargo` ready.*
