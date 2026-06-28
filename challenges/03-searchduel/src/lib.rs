// ============================================================================
// perf-dojo / Challenge 03: Search Duel
// ============================================================================
//
// This is a micro-benchmark arena. Multiple implementations of the same
// operations are provided. Your job is to:
//
//   1. Run the benchmarks and see which is fastest.
//   2. Understand *why* the fast one wins (use cargo-show-asm, perf stat).
//   3. Write YOUR OWN implementation that beats all of them.
//   4. Add new duels for operations you care about.
//
// This challenge is about developing intuition for algorithm and data
// structure selection, backed by measurement.
//
// ============================================================================

use std::collections::{BTreeMap, HashMap};

// ============================================================================
// Duel 1: String Search — find a needle in a haystack
// ============================================================================

pub mod string_search {
    use regex::Regex;

    /// Naive: iterate character by character
    pub fn naive_search(haystack: &str, needle: &str) -> bool {
        if needle.is_empty() { return true; }
        if needle.len() > haystack.len() { return false; }

        let hay_bytes = haystack.as_bytes();
        let needle_bytes = needle.as_bytes();

        for i in 0..=(hay_bytes.len() - needle_bytes.len()) {
            let mut found = true;
            for j in 0..needle_bytes.len() {
                if hay_bytes[i + j] != needle_bytes[j] {
                    found = false;
                    break;
                }
            }
            if found { return true; }
        }
        false
    }

    /// stdlib: str::contains (delegates to highly optimized Two-Way algorithm)
    pub fn stdlib_search(haystack: &str, needle: &str) -> bool {
        haystack.contains(needle)
    }

    /// Regex: compile a regex and match. Way overkill for literal search.
    pub fn regex_search(haystack: &str, needle: &str) -> bool {
        let re = Regex::new(&regex::escape(needle)).unwrap();
        re.is_match(haystack)
    }

    /// Regex (pre-compiled): amortize compilation cost.
    pub fn regex_precompiled_search(haystack: &str, re: &Regex) -> bool {
        re.is_match(haystack)
    }

    /// YOUR IMPLEMENTATION: beat them all!
    pub fn your_search(haystack: &str, needle: &str) -> bool {
        // TODO: implement your own fast search
        // Hint: look at memchr::memmem, or implement Rabin-Karp, or...
        haystack.contains(needle) // placeholder
    }
}

// ============================================================================
// Duel 2: Key-Value Lookup — HashMap vs BTreeMap vs sorted Vec
// ============================================================================

pub mod kv_lookup {
    use super::*;

    /// Build a HashMap and look up keys.
    pub fn hashmap_lookup(data: &[(String, u64)], queries: &[String]) -> Vec<Option<u64>> {
        let map: HashMap<&str, u64> = data.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        queries.iter().map(|q| map.get(q.as_str()).copied()).collect()
    }

    /// Build a BTreeMap and look up keys.
    pub fn btreemap_lookup(data: &[(String, u64)], queries: &[String]) -> Vec<Option<u64>> {
        let map: BTreeMap<&str, u64> = data.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        queries.iter().map(|q| map.get(q.as_str()).copied()).collect()
    }

    /// Build a sorted Vec and binary search.
    pub fn sorted_vec_lookup(data: &[(String, u64)], queries: &[String]) -> Vec<Option<u64>> {
        let mut sorted: Vec<(&str, u64)> = data.iter().map(|(k, v)| (k.as_str(), *v)).collect();
        sorted.sort_by_key(|(k, _)| *k);
        queries
            .iter()
            .map(|q| {
                sorted
                    .binary_search_by_key(&q.as_str(), |(k, _)| k)
                    .ok()
                    .map(|idx| sorted[idx].1)
            })
            .collect()
    }

    /// Linear scan (control — should be slowest for large N).
    pub fn linear_lookup(data: &[(String, u64)], queries: &[String]) -> Vec<Option<u64>> {
        queries
            .iter()
            .map(|q| {
                data.iter()
                    .find(|(k, _)| k == q)
                    .map(|(_, v)| *v)
            })
            .collect()
    }
}

// ============================================================================
// Duel 3: Sorting — different strategies for different data profiles
// ============================================================================

pub mod sorting {
    /// Standard sort (Timsort variant — great for partially sorted data).
    pub fn std_sort(data: &mut [u64]) {
        data.sort();
    }

    /// Unstable sort (often faster, doesn't preserve equal-element order).
    pub fn std_unstable_sort(data: &mut [u64]) {
        data.sort_unstable();
    }

    /// Selection sort (O(n²) — should lose badly on large inputs).
    pub fn selection_sort(data: &mut [u64]) {
        let n = data.len();
        for i in 0..n {
            let mut min_idx = i;
            for j in (i + 1)..n {
                if data[j] < data[min_idx] {
                    min_idx = j;
                }
            }
            data.swap(i, min_idx);
        }
    }

    /// Counting sort (O(n + k) — blazing fast for small value ranges).
    /// Only works for values that fit in a reasonable range.
    pub fn counting_sort(data: &mut [u64], max_val: u64) {
        let mut counts = vec![0usize; (max_val + 1) as usize];
        for &v in data.iter() {
            counts[v as usize] += 1;
        }
        let mut idx = 0;
        for (val, &count) in counts.iter().enumerate() {
            for _ in 0..count {
                data[idx] = val as u64;
                idx += 1;
            }
        }
    }
}

// ============================================================================
// Duel 4: Summing — autovectorization playground
// ============================================================================

pub mod summing {
    /// Indexed loop with bounds checks on every access.
    pub fn sum_indexed(data: &[f64]) -> f64 {
        let mut sum = 0.0;
        for i in 0..data.len() {
            sum += data[i];
        }
        sum
    }

    /// Iterator — enables auto-vectorization and elides bounds checks.
    pub fn sum_iterator(data: &[f64]) -> f64 {
        data.iter().sum()
    }

    /// Chunked — manual SIMD-friendly pattern (unroll by 4).
    pub fn sum_chunked(data: &[f64]) -> f64 {
        let mut sum0 = 0.0;
        let mut sum1 = 0.0;
        let mut sum2 = 0.0;
        let mut sum3 = 0.0;

        let chunks = data.chunks_exact(4);
        let remainder = chunks.remainder();

        for chunk in chunks {
            sum0 += chunk[0];
            sum1 += chunk[1];
            sum2 += chunk[2];
            sum3 += chunk[3];
        }

        for &v in remainder {
            sum0 += v;
        }

        sum0 + sum1 + sum2 + sum3
    }

    /// Naive fold — might prevent some auto-vectorization due to dependency chain.
    pub fn sum_fold(data: &[f64]) -> f64 {
        data.iter().fold(0.0, |acc, &x| acc + x)
    }
}

// ============================================================================
// Helpers for generating test data
// ============================================================================

pub fn generate_kv_data(n: usize) -> Vec<(String, u64)> {
    (0..n)
        .map(|i| (format!("key_{:08}", i), i as u64 * 7 + 13))
        .collect()
}

pub fn generate_queries(data: &[(String, u64)], n: usize, hit_rate: f64) -> Vec<String> {
    let mut queries = Vec::with_capacity(n);
    let mut rng_state: u64 = 12345;
    for _ in 0..n {
        rng_state = rng_state.wrapping_mul(6364136223846793005).wrapping_add(1);
        let is_hit = (rng_state % 100) < (hit_rate * 100.0) as u64;
        if is_hit && !data.is_empty() {
            let idx = (rng_state / 100) as usize % data.len();
            queries.push(data[idx].0.clone());
        } else {
            queries.push(format!("missing_{:08}", rng_state));
        }
    }
    queries
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_string_search_consistency() {
        let haystack = "the quick brown fox jumps over the lazy dog";
        let needle = "brown fox";
        assert!(string_search::naive_search(haystack, needle));
        assert!(string_search::stdlib_search(haystack, needle));
        assert!(string_search::regex_search(haystack, needle));
        assert!(string_search::your_search(haystack, needle));
    }

    #[test]
    fn test_kv_lookup_consistency() {
        let data = generate_kv_data(100);
        let queries = generate_queries(&data, 50, 0.8);
        let r1 = kv_lookup::hashmap_lookup(&data, &queries);
        let r2 = kv_lookup::btreemap_lookup(&data, &queries);
        let r3 = kv_lookup::sorted_vec_lookup(&data, &queries);
        let r4 = kv_lookup::linear_lookup(&data, &queries);
        assert_eq!(r1, r2);
        assert_eq!(r1, r3);
        assert_eq!(r1, r4);
    }

    #[test]
    fn test_sorting_consistency() {
        let mut data = vec![5, 3, 8, 1, 9, 2, 7, 4, 6, 0];
        let expected: Vec<u64> = (0..10).collect();

        let mut d1 = data.clone(); sorting::std_sort(&mut d1);
        let mut d2 = data.clone(); sorting::std_unstable_sort(&mut d2);
        let mut d3 = data.clone(); sorting::selection_sort(&mut d3);
        let mut d4 = data.clone(); sorting::counting_sort(&mut d4, 9);

        assert_eq!(d1, expected);
        assert_eq!(d2, expected);
        assert_eq!(d3, expected);
        assert_eq!(d4, expected);
    }

    #[test]
    fn test_summing_consistency() {
        let data: Vec<f64> = (0..100).map(|i| i as f64).collect();
        let expected = 4950.0;
        assert_eq!(summing::sum_indexed(&data), expected);
        assert_eq!(summing::sum_iterator(&data), expected);
        assert_eq!(summing::sum_chunked(&data), expected);
        assert_eq!(summing::sum_fold(&data), expected);
    }
}
