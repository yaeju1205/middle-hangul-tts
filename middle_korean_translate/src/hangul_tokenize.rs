use crate::{
    hangul_char::{
        HANGUL_BASE, HANGUL_CHOSEONG_BASE, HANGUL_CHOSEONG_END, HANGUL_COMPAT_JAMO_BASE,
        HANGUL_COMPAT_JAMO_END, HANGUL_END, HANGUL_JONGSEONG_BASE, HANGUL_JONGSEONG_END,
        HANGUL_JUNGSEONG_BASE, HANGUL_JUNGSEONG_END, HangulChar,
    },
    hangul_common::jong_from_archaic,
};

#[derive(Debug)]
pub enum HangulToken {
    ToneHigh,
    ToneLong,
    WaitShort,
    WaitLong,
    Hangul(HangulChar),
}

pub fn hangul_tokenize(input: &str) -> Result<Vec<HangulToken>, String> {
    let mut chars = input.chars().peekable();
    let mut tokens = Vec::<HangulToken>::new();

    while let Some(ch) = chars.next() {
        match ch {
            '\n' | '\r' => continue,
            ' ' => tokens.push(HangulToken::WaitShort),
            ',' => tokens.push(HangulToken::WaitLong),
            '.' => tokens.push(HangulToken::ToneHigh),
            ':' => tokens.push(HangulToken::ToneLong),
            _ => match ch as u32 {
                HANGUL_BASE..=HANGUL_END => {
                    let mut hangul = HangulChar::from_char(ch)?;
                    if hangul.jong == 0
                        && let Some(jong) = chars.next_if(|&c| {
                            (HANGUL_JONGSEONG_BASE..=HANGUL_JONGSEONG_END).contains(&(c as u32))
                        })
                    {
                        hangul.jong = jong_from_archaic(jong);
                    }
                    tokens.push(HangulToken::Hangul(hangul));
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
                            "중성을 예상하였지만 다른문자 '{}' 이 입력되었습니다",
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
                _ => {
                    return Err(format!(
                        "중세국어 문자를 예상하였지만 다른문자 '{}' 가 입력되었습니다",
                        ch
                    ));
                }
            },
        }
    }

    Ok(tokens)
}
