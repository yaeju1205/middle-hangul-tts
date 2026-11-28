//! 한글을 분해하고 조합하는 모듈입니다
//!
//! 컴퓨터에서는 한글 1자를 utf8 같은 방식 기준으로
//! 초성 중성 종성을 분리하지 않고 총 1자로 보게됩니다
//!
//! 이 모듈은 그러한 저장 방식의 데이터를 초성 중성 종성으로 분리합니다

use crate::hangul_common::jong_to_cho;

/// 한글을 저장하는 하나의 구조입니다
///
/// rust 의 char 과는 다른 저장방식입니다
#[derive(Clone, Copy)]
pub struct HangulChar {
    pub cho: u32,
    pub jung: u32,
    pub jong: u32,
}

/// 한글의 유니코드중 '가' 의 유니코드 입니다
/// 한글 유니코드중 가장 앞에 위치합니다
/// 예외처리를 위해 사용합니다
pub const HANGUL_BASE: u32 = 0xAC00;

/// 한글의 유니코드중 '힣' 의 유니코드 입니다
/// 한글 유니코드중 가장 앞에 위치합니다
/// 예외처리를 위해 사용합니다
pub const HANGUL_END: u32 = 0xD7A3;

/// 한글의 중성의 개수입니다
pub const HANGUL_JUNG_COUNT: u32 = 21;

/// 한글의 종성의 개수입니다
pub const HANGUL_JONG_COUNT: u32 = 28;

impl HangulChar {
    pub fn new(cho: u32, jung: u32, jong: u32) -> Self {
        Self { cho, jung, jong }
    }

    pub fn to_char(&self) -> char {
        let code = HANGUL_BASE
            + (self.cho * HANGUL_JUNG_COUNT * HANGUL_JONG_COUNT)
            + (self.jung * HANGUL_JONG_COUNT)
            + self.jong;
        char::from_u32(code).unwrap_or_default()
    }

    pub fn sori_link(&mut self, other: &mut Self) {
        if self.jong != 0 && other.cho == 11 {
            other.cho = jong_to_cho(self.jong);
            self.jong = 0;
        }
    }
}

impl From<char> for HangulChar {
    fn from(value: char) -> Self {
        let code = value as u32;

        if !(HANGUL_BASE..=HANGUL_END).contains(&code) {
            panic!("expected 한글, but got '{}'", value);
        }

        let hangul_offset = code - HANGUL_BASE;

        let cho = hangul_offset / (HANGUL_JUNG_COUNT * HANGUL_JONG_COUNT);
        let jung = (hangul_offset % (HANGUL_JUNG_COUNT * HANGUL_JONG_COUNT)) / HANGUL_JONG_COUNT;
        let jong = hangul_offset % HANGUL_JONG_COUNT;

        Self { cho, jung, jong }
    }
}
