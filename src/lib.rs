use num_bigint::BigUint;
use num_traits::Zero;
use std::fmt;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NabeatsuError {
    OutOfRange,
}

impl fmt::Display for NabeatsuError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            NabeatsuError::OutOfRange => {
                write!(f, "Out of range!? (無量大数までにしやがれください)")
            }
        }
    }
}

impl std::error::Error for NabeatsuError {}


/// 各大数単位の半角カナテーブル (無量大数 = 10^68まで)
const LARGE_UNITS: &[&str] = &[
    "",             // 10^0
    "ﾏﾝ",           // 10^4
    "ｵｸ",           // 10^8
    "ﾁｮｰ",          // 10^12
    "ｹｲ",           // 10^16
    "ｶﾞｲ",          // 10^20
    "ｼﾞｮ",          // 10^24 (𥝱)
    "ｼﾞｮｰ",         // 10^28 (穣)
    "ｺｰ",           // 10^32 (溝)
    "ｶﾝ",           // 10^36 (澗)
    "ｾｲ",           // 10^40 (正)
    "ｻｲ",           // 10^44 (載)
    "ｺﾞｸ",          // 10^48 (極)
    "ｺｰｶﾞｼｬ",       // 10^52 (恒河沙)
    "ｱｿｰｷﾞ",        // 10^56 (阿僧祇)
    "ﾅﾕﾀ",          // 10^60 (那由他)
    "ﾌｶｼｷﾞ",        // 10^64 (不可思議)
    "ﾑﾘｮｰﾀｲｽｰ",     // 10^68 (無量大数)
];

/// 1つの文字列スライスから、アホ判定用の情報を返す
fn analyze_string(s: &str) -> (bool, bool) {
    let mut digit_sum = 0;
    let mut has_three = false;

    for c in s.chars() {
        if let Some(digit) = c.to_digit(10) {
            digit_sum += digit;
            if digit == 3 {
                has_three = true;
            }
        }
    }

    let is_3_multiple = digit_sum % 3 == 0;
    (has_three || is_3_multiple, is_3_multiple)
}

/// (<=9999)をアホな半角カナ読みへ変換する
fn bakaify_four_digits(n: u32, is_last_block: bool) -> String {
    if n == 0 {
        return String::new();
    }

    let thousands = n / 1000;
    let hundreds = (n % 1000) / 100;
    let tens = (n % 100) / 10;
    let ones = n % 10;

    // 半角カナのバッファサイズを事前に適量確保
    let mut result = String::with_capacity(32);

    // 千の位
    match thousands {
        0 => {}
        1 => result.push_str("ｾﾝ"),
        2 => result.push_str("ﾆｾﾝ"),
        3 => result.push_str("ｻﾝｾﾞﾝ"),
        4 => result.push_str("ﾖﾝｾﾝ"),
        5 => result.push_str("ｺﾞｾﾝ"),
        6 => result.push_str("ﾛｸｾﾝ"),
        7 => result.push_str("ﾅﾅｾﾝ"),
        8 => result.push_str("ﾊｯｾﾝ"),
        9 => result.push_str("ｷｭｰｾﾝ"),
        _ => {}
    }

    // 百の位
    match hundreds {
        0 => {}
        1 => result.push_str("ﾋｬｸ"),
        2 => result.push_str("ﾆﾋｬｸ"),
        3 => result.push_str("ｻﾝﾋﾞｬｸ"),
        4 => result.push_str("ﾖﾝﾋｬｸ"),
        5 => result.push_str("ｺﾞﾋｬｸ"),
        6 => result.push_str("ﾛｯﾋﾟｬｸ"),
        7 => result.push_str("ﾅﾅﾋｬｸ"),
        8 => result.push_str("ﾊｯﾋﾟｬｸ"),
        9 => result.push_str("ｷｭｰﾋｬｸ"),
        _ => {}
    }

    // 十の位
    match tens {
        0 => {}
        1 => result.push_str("ｼﾞｭｰ"),
        2 => result.push_str("ﾆｼﾞｭｰ"),
        3 => result.push_str("ｻﾝｼﾞｭｰ"),
        4 => result.push_str("ﾖﾝｼﾞｭｰ"),
        5 => result.push_str("ｺﾞｼﾞｭｰ"),
        6 => result.push_str("ﾛｸｼﾞｭｰ"),
        7 => result.push_str("ﾅﾅｼﾞｭｰ"),
        8 => result.push_str("ﾊﾁｼﾞｭｰ"),
        9 => result.push_str("ｷｭｰｼﾞｭｰ"),
        _ => {}
    }

    // 一の位
    if ones > 0 {
        let is_special_three = is_last_block && (ones == 3);
        result.push_str(match_ones(ones, is_special_three));
    }

    result
}

/// 1桁分の読み上げマッピング
fn match_ones(digit: u32, is_special_three: bool) -> &'static str {
    match digit {
        1 => "ｲﾁ",
        2 => "ﾆ",
        3 => {
            if is_special_three {
                "ｻｧﾝ"
            } else {
                "ｻﾝ"
            }
        }
        4 => "ﾖﾝ",
        5 => "ｺﾞ",
        6 => "ﾛｸ",
        7 => "ﾅﾅ",
        8 => "ﾊﾁ",
        9 => "ｷｭｰ",
        _ => "",
    }
}

/// 文字列スライスを受け取り、変換する
fn bakaify_str(s: &str) -> Result<String, NabeatsuError> {
    // 境界チェック: 4桁ごとのブロック数が LARGE_UNITS の上限を超えないか
    let len = s.len();
    let num_blocks = len.div_ceil(4);
    
    if num_blocks > LARGE_UNITS.len() {
        return Err(NabeatsuError::OutOfRange);
    }

    // 文字列のパース
    let mut blocks = Vec::with_capacity(num_blocks);
    let mut temp = s;
    while !temp.is_empty() {
        let temp_len = temp.len();
        let split_pos = temp_len.saturating_sub(4);
        blocks.push(&temp[split_pos..]);
        temp = &temp[..split_pos];
    }

    // 適切な初期バッファ量を確保 (1ブロックあたり約15-20バイト想定)
    let mut result = String::with_capacity(num_blocks * 20 + 2);

    for (i, block_str) in blocks.iter().rev().enumerate() {
        let block_val: u32 = block_str.parse().unwrap_or(0);
        if block_val == 0 {
            continue;
        }

        let is_last_block = (num_blocks - 1 - i) == 0;
        let block_kana = bakaify_four_digits(block_val, is_last_block);
        result.push_str(&block_kana);

        let unit_idx = num_blocks - 1 - i;
        if let Some(unit) = LARGE_UNITS.get(unit_idx) {
            result.push_str(unit);
        }
    }

    result.push_str("!?");
    Ok(result)
}

/// メインエントリポイント
pub fn nabeatsu(n: &BigUint) -> Result<String, NabeatsuError> {
    if n.is_zero() {
        return Ok("ｾﾞﾛ!?".to_string());
    }

    let s = n.to_string();

    let (baka, _) = analyze_string(&s);
    if baka {
        bakaify_str(&s)
    } else {
        Ok(s)
    }
}

/// 外部用アホ判定窓口
pub fn is_baka(n: &BigUint) -> bool {
    if n.is_zero() {
        return true;
    }
    let (baka, _) = analyze_string(&n.to_string());
    baka
}

/// 外部用変換窓口
pub fn bakaify(n: &BigUint) -> Result<String, NabeatsuError> {
    if n.is_zero() {
        return Ok("ｾﾞﾛ!?".to_string());
    }
    bakaify_str(&n.to_string())
}