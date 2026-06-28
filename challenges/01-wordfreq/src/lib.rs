// ============================================================================
// perf-dojo / Challenge 01: Word Frequency Counter
// ============================================================================
//
// This module counts word frequencies in a text file. It works correctly,
// but it is **intentionally slow**. Your job is to find and fix the
// performance anti-patterns using profiling and benchmarking.
//
// RULES:
//   1. The output must remain identical (same words, same counts, same order).
//   2. Fix ONE thing at a time, re-benchmark after each change.
//   3. Document what you changed and why.
//
// There are at least 6 performance issues hiding in this code.
// Can you find them all?
//
// ============================================================================

use regex::Regex;
use std::collections::HashMap;

/// Count word frequencies in the given text.
/// Returns a Vec of (word, count) pairs sorted by count descending, then alphabetically.
pub fn count_words(text: &str) -> Vec<(String, usize)> {
    let words = extract_words(text);
    let frequencies = build_frequency_map(&words);
    let mut sorted = sort_by_frequency(frequencies);

    // De-duplicate (yes, this is intentionally redundant — it's a planted bug)
    sorted.dedup_by(|a, b| a.0 == b.0);

    sorted
}

/// Extract words from text using regex.
///
/// 🐌 ANTI-PATTERN: The regex is compiled on every call.
/// 🐌 ANTI-PATTERN: Allocates a new String for every single word.
/// 🐌 ANTI-PATTERN: Collects into a Vec<String> instead of working with iterators.
fn extract_words(text: &str) -> Vec<String> {
    let word_regex = Regex::new(r"[a-zA-Z]+").unwrap();

    let mut words = Vec::new();
    for mat in word_regex.find_iter(text) {
        let word = mat.as_str().to_string();
        let lower = word.to_lowercase();
        words.push(lower);
    }
    words
}

/// Build a frequency map from a list of words.
///
/// 🐌 ANTI-PATTERN: Takes Vec<String> by value, cloning each word into the map.
/// 🐌 ANTI-PATTERN: Uses the entry API incorrectly — clones the key even when
///    the entry already exists.
fn build_frequency_map(words: &Vec<String>) -> HashMap<String, usize> {
    let mut map = HashMap::new();

    for word in words {
        // Clone the word every time, even if it's already in the map
        let count = map.entry(word.clone()).or_insert(0);
        *count += 1;
    }

    map
}

/// Sort entries by frequency (descending), then alphabetically (ascending).
///
/// 🐌 ANTI-PATTERN: Clones the entire HashMap into a Vec of tuples.
/// 🐌 ANTI-PATTERN: Uses an O(n²) bubble sort instead of the standard library sort.
fn sort_by_frequency(map: HashMap<String, usize>) -> Vec<(String, usize)> {
    let mut entries: Vec<(String, usize)> = map.into_iter().collect();

    // "Hand-rolled" bubble sort — because someone thought it was simpler
    let n = entries.len();
    for i in 0..n {
        for j in 0..n - 1 - i {
            let should_swap = entries[j].1 < entries[j + 1].1
                || (entries[j].1 == entries[j + 1].1 && entries[j].0 > entries[j + 1].0);
            if should_swap {
                entries.swap(j, j + 1);
            }
        }
    }

    entries
}

/// Read a file and return its contents as a String.
/// (This one is fine — no planted issues here.)
pub fn read_file(path: &str) -> std::io::Result<String> {
    std::fs::read_to_string(path)
}

// ============================================================================
// For the adventurous: streaming version
// ============================================================================

/// Process a file line-by-line without loading it all into memory.
///
/// 🐌 ANTI-PATTERN: Despite being "streaming", it still allocates a fresh
///    regex and a fresh String per line.
pub fn count_words_streaming(path: &str) -> std::io::Result<Vec<(String, usize)>> {
    use std::io::{BufRead, BufReader};
    use std::fs::File;

    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut global_map: HashMap<String, usize> = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        let word_regex = Regex::new(r"[a-zA-Z]+").unwrap();
        for mat in word_regex.find_iter(&line) {
            let word = mat.as_str().to_string().to_lowercase();
            *global_map.entry(word).or_insert(0) += 1;
        }
    }

    let mut result: Vec<(String, usize)> = global_map.into_iter().collect();
    result.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_basic_counting() {
        let text = "hello world hello rust world hello";
        let result = count_words(text);
        assert_eq!(result[0], ("hello".to_string(), 3));
        assert_eq!(result[1], ("world".to_string(), 2));
        assert_eq!(result[2], ("rust".to_string(), 1));
    }

    #[test]
    fn test_case_insensitive() {
        let text = "Hello HELLO hello";
        let result = count_words(text);
        assert_eq!(result[0], ("hello".to_string(), 3));
    }

    #[test]
    fn test_empty_input() {
        let result = count_words("");
        assert!(result.is_empty());
    }

    #[test]
    fn test_alphabetical_tiebreak() {
        let text = "banana apple cherry";
        let result = count_words(text);
        // All have count 1, should be alphabetical
        assert_eq!(result[0].0, "apple");
        assert_eq!(result[1].0, "banana");
        assert_eq!(result[2].0, "cherry");
    }
}
