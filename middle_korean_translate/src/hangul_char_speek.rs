#[derive(Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub enum HangulTone {
    HIGH, // 높게 말하기 (.)
    LONG, // 길게 말하기 (:)
    LOW,  // 낮게 말하기 ( )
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
            pitch: 0.9,
            rate: 1.0,
            spell: '\0',
            speek: '\0',
        }
    }
}

impl HangulSpeekChar {
    pub fn from_tone(tone: HangulTone, pitch: f32, rate: f32) -> Self {
        Self {
            tone,
            pitch,
            rate,
            spell: '\0',
            speek: '\0',
        }
    }
}
