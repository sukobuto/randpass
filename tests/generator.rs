use std::collections::HashSet;
use randpass::{generate_passwords, GeneratorOptions, WordCase};

#[test]
fn compile_smoke() {
    let opts = GeneratorOptions {
        words: 2,
        digits: 2,
        symbols: "!@#$%^&*".to_string(),
        count: 1,
        sep: "".to_string(),
        word_case: WordCase::Lower,
        seed: None,
    };
    let _ = generate_passwords(&opts);
}

#[test]
fn generates_requested_count() {
    let opts = GeneratorOptions {
        count: 5,
        ..Default::default()
    };
    let out = generate_passwords(&opts);
    assert_eq!(out.len(), 5);
}

#[test]
fn embeds_digits_with_correct_length() {
    let opts = GeneratorOptions {
        words: 2,
        digits: 3,
        symbols: "!".to_string(),
        count: 10,
        sep: "".to_string(),
        word_case: WordCase::Lower,
        seed: Some(42),
    };
    let out = generate_passwords(&opts);
    for s in out {
        let mut best_run = 0usize;
        let mut current = 0usize;
        for ch in s.chars() {
            if ch.is_ascii_digit() {
                current += 1;
                if current > best_run {
                    best_run = current;
                }
            } else {
                current = 0;
            }
        }
        assert_eq!(best_run, 3);
    }
}

#[test]
fn contains_exactly_one_symbol_from_set() {
    let symbols = "@$".to_string();
    let opts = GeneratorOptions {
        words: 2,
        digits: 2,
        symbols: symbols.clone(),
        count: 10,
        sep: "".to_string(),
        word_case: WordCase::Lower,
        seed: Some(7),
    };
    let out = generate_passwords(&opts);
    for s in out {
        let mut cnt = 0usize;
        for ch in s.chars() {
            if symbols.contains(ch) {
                cnt += 1;
            }
        }
        assert_eq!(cnt, 1);
    }
}

#[test]
fn varies_positions_with_different_seeds() {
    let mut set = HashSet::new();
    for seed in 0u64..50 {
        let opts = GeneratorOptions {
            words: 2,
            digits: 2,
            symbols: "!".to_string(),
            count: 1,
            sep: "".to_string(),
            word_case: WordCase::Lower,
            seed: Some(seed),
        };
        let s = generate_passwords(&opts).pop().unwrap();
        set.insert(s);
    }
    assert!(set.len() >= 2, "should produce at least 2 distinct outputs across seeds");
}


