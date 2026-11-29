#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum HangulTone {
    HIGH, // 높게 말하기 (.)
    LONG, // 길게 말하기 (:)
    LOW,  // 낮게 말하기 ( )
}

pub type HangulToneData = (f32, f32);

pub const HANGUL_HIGH_TONE_DATA: HangulToneData = (1.05, 1.1);
pub const HANGUL_LONG_TONE_DATA: HangulToneData = (1.02, 0.9);
pub const HANGUL_LOW_TONE_DATA: HangulToneData = (1.00, 1.0);

impl HangulTone {
    pub fn as_data(&self) -> HangulToneData {
        match self {
            Self::HIGH => HANGUL_HIGH_TONE_DATA,
            Self::LONG => HANGUL_LONG_TONE_DATA,
            Self::LOW => HANGUL_LOW_TONE_DATA,
        }
    }
}

#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct HangulSpeekChar {
    pub tone: HangulTone, // 방점 유무와 종류
    pub pitch: f32,       // 말하기 톤
    pub rate: f32,        // 말하기 속도
    pub spell: char,      // 표기 문자
    pub speek: char,      // 발음 문자
}

impl Default for HangulSpeekChar {
    fn default() -> Self {
        Self {
            tone: HangulTone::LOW,
            pitch: 1.0,
            rate: 1.0,
            spell: '\0',
            speek: '\0',
        }
    }
}

impl HangulSpeekChar {
    pub fn from_tone(tone: HangulTone) -> Self {
        let (pitch, rate) = tone.as_data();

        Self {
            tone,
            pitch,
            rate,
            spell: '\0',
            speek: '\0',
        }
    }
}
