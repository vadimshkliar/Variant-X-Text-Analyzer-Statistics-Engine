use std::collections::HashMap;

fn main() {
    let text = "
        Rust is a fast and reliable systems programming language.
        Rust empowers developers to build safe and efficient software.
        This text analyzer demonstrates Rust string processing.
    ";

    println!("=== TEXT ANALYZER ===\n");
    analyze_text(text);
}

fn analyze_text(text: &str) {
    let cleaned = clean_text(text);
    let words: Vec<&str> = cleaned.split_whitespace().collect();

    let mut freq = HashMap::new();
    for w in &words {
        *freq.entry(w.to_string()).or_insert(0) += 1;
    }

    let sentences = text.matches('.').count();

    println!("Characters: {}", text.len());
    println!("Words: {}", words.len());
    println!("Unique words: {}", freq.len());
    println!("Sentences: {}\n", sentences);

    let mut freq_vec: Vec<(String, i32)> =
        freq.into_iter().collect();
    freq_vec.sort_by(|a, b| b.1.cmp(&a.1));

    println!("Top 10 words:");
    for (word, count) in freq_vec.iter().take(10) {
        println!("  {} — {}", word, count);
    }

    println!("\nWords ≥ 5 letters:");
    for (word, count) in freq_vec.iter() {
        if word.len() >= 5 {
            println!("  {} — {}", word, count);
        }
    }
}

fn clean_text(text: &str) -> String {
    text.to_lowercase()
        .replace(",", "")
        .replace(".", "")
        .replace("!", "")
        .replace("?", "")
        .replace("–", "")
        .replace("—", "")
}
