use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use rand::RngExt;

fn generate_text(word_count: usize) -> String {
    let vocabulary = [
        "the", "be", "to", "of", "and", "a", "in", "that", "have", "I",
        "it", "for", "not", "on", "with", "he", "as", "you", "do", "at",
        "this", "but", "his", "by", "from", "they", "we", "say", "her", "she",
        "or", "an", "will", "my", "one", "all", "would", "there", "their", "what",
        "so", "up", "out", "if", "about", "who", "get", "which", "go", "me",
        "when", "make", "can", "like", "time", "no", "just", "him", "know", "take",
        "people", "into", "year", "your", "good", "some", "could", "them", "see",
        "other", "than", "then", "now", "look", "only", "come", "its", "over",
        "think", "also", "back", "after", "use", "two", "how", "our", "work",
        "first", "well", "way", "even", "new", "want", "because", "any", "these",
        "give", "day", "most", "us", "great", "between", "need", "large",
        "system", "program", "performance", "optimization", "benchmark", "profile",
        "memory", "allocation", "cache", "throughput", "latency", "concurrent",
    ];
    let mut rng = rand::rng();
    let mut words = Vec::with_capacity(word_count);
    for _ in 0..word_count {
        let idx = rng.random_range(0..vocabulary.len());
        words.push(vocabulary[idx]);
    }
    words.join(" ")
}

fn bench_count_words(c: &mut Criterion) {
    let mut group = c.benchmark_group("count_words_scaling");

    for size in [1_000, 10_000, 50_000, 100_000] {
        let text = generate_text(size);
        group.bench_with_input(
            BenchmarkId::from_parameter(size),
            &text,
            |b, text| b.iter(|| wordfreq::count_words(std::hint::black_box(text))),
        );
    }

    group.finish();
}

fn bench_extract_vs_full(c: &mut Criterion) {
    let text = generate_text(10_000);

    c.bench_function("count_words_10k", |b| {
        b.iter(|| wordfreq::count_words(std::hint::black_box(&text)))
    });
}

criterion_group!(benches, bench_count_words, bench_extract_vs_full);
criterion_main!(benches);
