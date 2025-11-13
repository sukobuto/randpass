pub mod wordlist;

#[derive(Clone, Copy, Debug)]
pub enum WordCase {
    Lower,
    Title,
    Upper,
}

impl WordCase {
    pub fn apply(&self, word: &str) -> String {
        match self {
            WordCase::Lower => word.to_lowercase(),
            WordCase::Title => {
                let mut chars = word.chars();
                match chars.next() {
                    Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                    None => String::new(),
                }
            }
            WordCase::Upper => word.to_uppercase(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct GeneratorOptions {
    pub words: usize,
    pub digits: usize,
    pub symbols: String,
    pub count: usize,
    pub sep: String,
    pub word_case: WordCase,
    pub seed: Option<u64>,
}

impl Default for GeneratorOptions {
    fn default() -> Self {
        Self {
            words: 2,
            digits: 2,
            symbols: "!@#$%^&*".to_string(),
            count: 1,
            sep: String::new(),
            word_case: WordCase::Lower,
            seed: None,
        }
    }
}

use rand::distributions::Uniform;
use rand::rngs::StdRng;
use rand::seq::index::sample;
use rand::seq::SliceRandom;
use rand::{Rng, SeedableRng};

/// パスワードを生成する
/// - 英単語 `words` 個
/// - 数字列 `digits` 桁
/// - 記号セット `symbols` から1文字
/// - 数字と記号の挿入位置は毎回ランダム（非重複）
pub fn generate_passwords(options: &GeneratorOptions) -> Vec<String> {
    let mut rng: StdRng = match options.seed {
        Some(seed) => StdRng::seed_from_u64(seed),
        None => {
            // 乱数が不要な場面でも API を揃えるため、時間由来のシードは使わず StdRng を都度生成
            // StdRng は OS のランダムソースから自動初期化される
            StdRng::from_rng(rand::thread_rng()).expect("seed from thread rng")
        }
    };

    let mut results = Vec::with_capacity(options.count);
    for _ in 0..options.count {
        // 1) 単語列を準備
        let words: Vec<String> = (0..options.words)
            .map(|_| {
                let w = crate::wordlist::random_word(&mut rng);
                options.word_case.apply(w)
            })
            .collect();

        // 2) 数字列（必要なら）
        let digits_token = if options.digits > 0 {
            let dist = Uniform::from(0..10);
            let mut s = String::with_capacity(options.digits);
            for _ in 0..options.digits {
                let d: u8 = rng.sample(dist);
                s.push(char::from(b'0' + d));
            }
            Some(s)
        } else {
            None
        };

        // 3) 記号（必要なら）
        let symbol_token = if !options.symbols.is_empty() {
            let ch = options
                .symbols
                .chars()
                .collect::<Vec<char>>()
                .choose(&mut rng)
                .copied();
            ch.map(|c| c.to_string())
        } else {
            None
        };

        // 4) 挿入トークンをリスト化
        let mut tokens: Vec<String> = Vec::new();
        if let Some(d) = digits_token {
            tokens.push(d);
        }
        if let Some(s) = symbol_token {
            tokens.push(s);
        }

        // tokens が 0 の場合はそのまま
        if tokens.is_empty() {
            let out = if options.sep.is_empty() {
                words.join("")
            } else {
                words.join(&options.sep)
            };
            results.push(out);
            continue;
        }

        // 5) 挿入スロットを決める（0..=words_len の indices）
        let slot_count = words.len() + 1;
        let k = tokens.len().min(slot_count);
        let sampled = sample(&mut rng, slot_count, k);
        let mut slots: Vec<usize> = sampled.into_iter().collect();
        slots.sort_unstable();

        // 6) トークン順序をランダムシャッフル
        tokens.shuffle(&mut rng);

        // 7) ストリームを構築（slot i -> tokens, then word i）
        let mut parts: Vec<String> = Vec::with_capacity(words.len() + tokens.len());
        let mut token_iter = tokens.into_iter();
        let mut next_slot_idx = 0usize;
        for i in 0..=words.len() {
            // 先にスロット i のトークンを挿入（複数スロットのうち一致するもの）
            while next_slot_idx < slots.len() && slots[next_slot_idx] == i {
                if let Some(t) = token_iter.next() {
                    parts.push(t);
                }
                next_slot_idx += 1;
            }
            // 末尾スロットの場合は単語が無い
            if i < words.len() {
                parts.push(words[i].clone());
            }
        }

        // 8) 結合
        let out = if options.sep.is_empty() {
            parts.join("")
        } else {
            parts.join(&options.sep)
        };
        results.push(out);
    }
    results
}


