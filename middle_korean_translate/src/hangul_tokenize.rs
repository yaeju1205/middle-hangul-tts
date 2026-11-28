use crate::hangul_char::{
    HANGUL_BASE, HANGUL_CHOSEONG_BASE, HANGUL_CHOSEONG_END, HANGUL_COMPAT_JAMO_BASE,
    HANGUL_COMPAT_JAMO_END, HANGUL_END, HANGUL_JONGSEONG_BASE, HANGUL_JONGSEONG_END,
    HANGUL_JUNGSEONG_BASE, HANGUL_JUNGSEONG_END, HangulChar,
};

#[derive(Debug)]
pub enum HangulToken {
    ToneHigh,
    ToneLong,
    Hangul(HangulChar),
}

pub fn hangul_tokenize(input: &str) -> Result<Vec<HangulToken>, String> {
    let mut chars = input.chars().peekable();
    let mut tokens = Vec::<HangulToken>::new();

    while let Some(ch) = chars.next() {
        match ch {
            ' ' | '\n' | '\r' => continue,
            '.' => tokens.push(HangulToken::ToneHigh),
            ':' => tokens.push(HangulToken::ToneLong),
            _ => match ch as u32 {
                HANGUL_BASE..=HANGUL_END => {
                    tokens.push(HangulToken::Hangul(HangulChar::from_char(ch)?));
                }
                HANGUL_CHOSEONG_BASE..=HANGUL_CHOSEONG_END
                | HANGUL_COMPAT_JAMO_BASE..=HANGUL_COMPAT_JAMO_END => {
                    let cho = ch;
                    let jung = if let Some(&next_ch) = chars.peek()
                        && (HANGUL_JUNGSEONG_BASE..=HANGUL_JUNGSEONG_END)
                            .contains(&(next_ch as u32))
                    {
                        chars.next().unwrap()
                    } else {
                        return Err(format!(
                            "expected 중성, got {}",
                            chars.peek().unwrap_or(&'\0')
                        ));
                    };
                    let jong = if let Some(&next_ch) = chars.peek()
                        && (HANGUL_JONGSEONG_BASE..=HANGUL_JONGSEONG_END)
                            .contains(&(next_ch as u32))
                    {
                        Some(chars.next().unwrap())
                    } else {
                        None
                    };

                    tokens.push(HangulToken::Hangul(HangulChar::from_archaic(
                        cho, jung, jong,
                    )));
                }
                _ => return Err(format!("expected 중세국어 문자, got '{}'", ch)),
            },
        }
    }

    Ok(tokens)
}
