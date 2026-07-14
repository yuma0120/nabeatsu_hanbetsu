use num_bigint::BigUint;
use nabeatsu_hanbetsu::{bakaify, is_baka, nabeatsu};

fn n(n: u64) -> BigUint {
    BigUint::from(n)
}

#[test]
fn smoke_test() {
    let cases = [
        (1, "1"),
        (2, "2"),
        (3, "ｻｧﾝ!?"),
        (4, "4"),
        (13, "ｼﾞｭｰｻｧﾝ!?"),
        (20, "20"),
        (30, "ｻﾝｼﾞｭｰ!?"),
        (33, "ｻﾝｼﾞｭｰｻｧﾝ!?"),
        (123, "ﾋｬｸﾆｼﾞｭｰｻｧﾝ!?"),
        (10003, "ｲﾁﾏﾝｻｧﾝ!?"),
    ];

    for (input, expected) in cases {
        let result = nabeatsu(&n(input)).unwrap();

        assert_eq!(
            result,
            expected,
            "{} の結果が違うんじゃない？",
            input
        );
    }
}


#[test]
fn sound_change_test() {
    let cases = [
        (3000, "ｻﾝｾﾞﾝ!?"),
        (600, "ﾛｯﾋﾟｬｸ!?"),
        (800, "ﾊｯﾋﾟｬｸ!?"),
        (8000, "ﾊｯｾﾝ!?"),
    ];

    for (input, expected) in cases {
        assert_eq!(
            bakaify(&n(input)).unwrap(),
            expected
        );
    }
}


#[test]
fn man_system_test() {
    let cases = [
        (10000, "ｲﾁﾏﾝ!?"),
        (300019, "ｻﾝｼﾞｭｰﾏﾝｼﾞｭｰｷｭｰ!?"),
        (
            123456,
            "ｼﾞｭｰﾆﾏﾝｻﾝｾﾞﾝﾖﾝﾋｬｸｺﾞｼﾞｭｰﾛｸ!?"
        ),
    ];

    for (input, expected) in cases {
        assert_eq!(
            bakaify(&n(input)).unwrap(),
            expected
        );
    }
}


#[test]
fn baka_judgement_test() {
    let baka_numbers = [
        3,
        6,
        13,
        21,
        31,
        123456,
    ];

    for x in baka_numbers {
        assert!(
            is_baka(&n(x)),
            "{} はアホ判定なんだよ",
            x
        );
    }


    let normal_numbers = [
        1,
        2,
        4,
        5,
        7,
        8,
        20,
    ];

    for x in normal_numbers {
        assert!(
            !is_baka(&n(x)),
            "{} はアホではないかも",
            x
        );
    }
}


#[test]
fn zero_test() {
    assert_eq!(
        bakaify(&BigUint::from(0u32)).unwrap(),
        "ｾﾞﾛ!?"
    );
}


#[test]
fn boundary_test() {
    // 72桁チェック
    let ok = BigUint::parse_bytes(
        b"999999999999999999999999999999999999999999999999999999999999999999999999",
        10
    ).unwrap();

    assert!(bakaify(&ok).is_ok());


    // 73桁以上
    let ng = BigUint::parse_bytes(
        b"1000000000000000000000000000000000000000000000000000000000000000000000000",
        10
    ).unwrap();

    assert!(bakaify(&ng).is_err());
}