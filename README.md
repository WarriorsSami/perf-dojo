# 🥋 perf-dojo

**A hands-on Rust performance analysis training ground.**

Each challenge is a *working* Rust program with **intentional performance anti-patterns** planted in it. Your mission: measure, profile, diagnose, fix, and prove the improvement — following the disciplined loop:

```
  Define goal → Benchmark baseline → Profile → Hypothesize → Fix → Re-benchmark → Repeat
```

## Structure

```
perf-dojo/
├── challenges/
│   ├── 01-wordfreq/       CLI tool: word frequency counter (CPU + allocation sins)
│   ├── 02-allocmania/     Data pipeline: parse → transform → aggregate (death by 1000 allocs)
│   ├── 03-searchduel/     Micro-bench arena: compare search/sort/hash strategies
│   └── 04-axum-hotpath/   HTTP server: find the hot path under load (load testing + profiling)
├── CHALLENGES.md           Detailed challenge descriptions, hints, and rubrics
├── Cargo.toml              Workspace config (release profile pre-configured for profiling)
└── README.md               You are here
```

## Prerequisites

### Tools you'll need

| Tool | Install | Used for |
|------|---------|----------|
| `hyperfine` | `cargo install hyperfine` | CLI macro-benchmarks |
| `samply` | `cargo install samply` | Sampling profiler (Linux + macOS) |
| `cargo-flamegraph` | `cargo install flamegraph` | Flame graph generation |
| `criterion` | (included as dev-dependency) | Micro-benchmarks |
| `k6` | `brew install k6` / `apt install k6` | HTTP load testing |
| `oha` | `cargo install oha` | Quick HTTP load testing |

### Optional but recommended

| Tool | Install | Used for |
|------|---------|----------|
| `cargo-show-asm` | `cargo install cargo-show-asm` | Inspect generated assembly |
| `cargo-bloat` | `cargo install cargo-bloat` | Binary size analysis |
| `dhat` | (included as optional dep) | Allocation profiling |
| `heaptrack` | `apt install heaptrack` (Linux) | Heap profiling |

## How to use this dojo

### 1. Read the challenge description in `CHALLENGES.md`
### 2. Run the existing benchmarks to establish a baseline
```bash
cd challenges/01-wordfreq
cargo bench                          # Criterion micro-benchmarks
hyperfine './target/release/wordfreq data/war_and_peace.txt'  # Macro-benchmark
```
### 3. Profile the slow version
```bash
cargo flamegraph --bin wordfreq -- data/war_and_peace.txt
# or
samply record ./target/release/wordfreq data/war_and_peace.txt
```
### 4. Find the bottleneck(s), form a hypothesis, fix ONE thing
### 5. Re-benchmark and compare
```bash
cargo bench -- --baseline before_fix
hyperfine './target/release/wordfreq data/war_and_peace.txt'  # Compare
```
### 6. Repeat until you hit the target or run out of bottlenecks
### 7. Write a brief performance report (see CHALLENGES.md for the template)

## Design philosophy

- **Every program works correctly.** The bugs are performance bugs, not logic bugs.
- **Anti-patterns are realistic.** These are mistakes real Rust developers make, not strawmen.
- **Benchmarks are pre-wired.** You should spend time profiling, not configuring.
- **Hints are progressive.** Each challenge has 3 hint levels. Try without hints first.
- **No single "right answer."** Multiple optimization paths exist. The journey matters.

## Difficulty progression

| Challenge | Focus | Difficulty | Tools practiced |
|-----------|-------|------------|----------------|
| 01-wordfreq | CPU + allocations | ⭐⭐ | hyperfine, samply, criterion, cargo-flamegraph |
| 02-allocmania | Allocation patterns | ⭐⭐⭐ | dhat, criterion, heaptrack |
| 03-searchduel | Algorithm/data structure selection | ⭐⭐ | criterion, cargo-show-asm |
| 04-axum-hotpath | Server under load | ⭐⭐⭐⭐ | k6, samply, criterion, tokio-console |

---

*Happy profiling. May your flame graphs be narrow and your p99 latencies low.* 🔥
