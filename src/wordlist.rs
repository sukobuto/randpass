// 簡易ワードリスト（後続で拡充可能）
pub static WORDS: &[&str] = &[
    "random", "word", "alpha", "beta", "gamma", "delta", "omega", "pixel", "river", "stone",
    "light", "shadow", "cloud", "ocean", "forest", "mountain", "autumn", "winter", "spring",
    "summer", "coffee", "tea", "honey", "sugar", "lemon", "mint", "chili", "cocoa", "pearl",
    "amber", "ivory", "silver", "gold", "sun", "moon", "star", "nova", "comet", "orbit",
];

use rand::seq::SliceRandom;
use rand::Rng;

/// ランダムに単語を1つ取得
pub fn random_word<R: Rng + ?Sized>(rng: &mut R) -> &'static str {
    WORDS
        .choose(rng)
        .copied()
        .unwrap_or("word")
}


