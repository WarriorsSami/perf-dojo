#[cfg(feature = "dhat-heap")]
#[global_allocator]
static ALLOC: dhat::Alloc = dhat::Alloc;

fn main() {
    #[cfg(feature = "dhat-heap")]
    let _profiler = dhat::Profiler::new_heap();

    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: wordfreq <file>");
        std::process::exit(1);
    }

    let path = &args[1];
    let text = wordfreq::read_file(path).unwrap_or_else(|e| {
        eprintln!("Error reading {}: {}", path, e);
        std::process::exit(1);
    });

    let results = wordfreq::count_words(&text);

    // Print top 20 words
    for (word, count) in results.iter().take(20) {
        println!("{:>8}  {}", count, word);
    }

    eprintln!("\nTotal unique words: {}", results.len());
}
