use crate::hangul_char::{HANGUL_BASE, HANGUL_END, HangulChar};

pub enum HangulToken {
    ToneHigh,
    ToneLong,
    Hangul(HangulChar),
}

pub fn hangul_tokenize(input: &str) -> Vec<HangulToken> {
    let mut tokens = Vec::<HangulToken>::new();

    for ch in input.chars() {
        match ch {
            '.' => tokens.push(HangulToken::ToneHigh),
            ':' => tokens.push(HangulToken::ToneLong),
            _ => match ch as u32 {
                HANGUL_BASE..=HANGUL_END => {
                    tokens.push(HangulToken::Hangul(HangulChar::from(ch)));
                }
                _ => panic!("expected 중세국어 문자, got '{}'", ch),
            },
        }
    }

    tokens
}
