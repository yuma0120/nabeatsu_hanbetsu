use num_bigint::BigUint;
use std::io::{self, BufRead};
use std::env;
use nabeatsu_hanbetsu::{nabeatsu};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 引数あり
    let mut args = env::args().skip(1).peekable();

    if args.peek().is_some() {
        for arg in args {
            process_line(&arg)?;
        }
        return Ok(());
    }

    // 引数なしの場合、標準入力から
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = line?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        process_line(trimmed)?;
    }

    Ok(())
}

/// 1つの文字列をBigUintにパースしてアホ判定・出力する
fn process_line(input: &str) -> Result<(), Box<dyn std::error::Error>> {
    match input.parse::<BigUint>() {
        Ok(n) => {
            let result = nabeatsu(&n)?;
            println!("{}", result);
        }
        Err(_) => {
            eprintln!("Error: '{}' は有効な数値ではありません", input);
        }
    }
    Ok(())
}