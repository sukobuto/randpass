use clap::{Parser, ValueEnum};
use randpass::{generate_passwords, GeneratorOptions, WordCase};

#[derive(Debug, Clone, ValueEnum)]
enum CaseArg {
    Lower,
    Title,
    Upper,
}

impl From<CaseArg> for WordCase {
    fn from(v: CaseArg) -> Self {
        match v {
            CaseArg::Lower => WordCase::Lower,
            CaseArg::Title => WordCase::Title,
            CaseArg::Upper => WordCase::Upper,
        }
    }
}

/// ランダムな、覚えやすいパスワードを生成する CLI
#[derive(Parser, Debug)]
#[command(name = "randpass")]
#[command(version, about = "Human-memorable random password generator")]
struct Cli {
    /// 単語数
    #[arg(short = 'w', long = "words", default_value_t = 2)]
    words: usize,

    /// 数字の桁数
    #[arg(short = 'd', long = "digits", default_value_t = 2)]
    digits: usize,

    /// 記号の候補セット
    #[arg(short = 's', long = "symbols", default_value = "!@#$%^&*")]
    symbols: String,

    /// 生成件数
    #[arg(short = 'n', long = "count", default_value_t = 1)]
    count: usize,

    /// 連結セパレータ
    #[arg(long = "sep", default_value = "")]
    sep: String,

    /// 単語の大文字小文字
    #[arg(long = "case", value_enum, default_value_t = CaseArg::Lower)]
    case_: CaseArg,

    /// 乱数シード（再現性が必要な場合）
    #[arg(long = "seed")]
    seed: Option<u64>,
}

fn main() {
    let cli = Cli::parse();
    let opts = GeneratorOptions {
        words: cli.words,
        digits: cli.digits,
        symbols: cli.symbols,
        count: cli.count,
        sep: cli.sep,
        word_case: cli.case_.into(),
        seed: cli.seed,
    };
    let passwords = generate_passwords(&opts);
    for p in passwords {
        println!("{}", p);
    }
}
