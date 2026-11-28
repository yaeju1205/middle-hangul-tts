use crate::{
    hangul_char::HangulChar,
    hangul_char_speek::{HangulSpeekChar, HangulTone},
    hangul_tokenize::HangulToken,
};

pub fn hangul_parse(tokens: Vec<HangulToken>) -> Result<Vec<HangulSpeekChar>, String> {
    let mut results = Vec::<HangulSpeekChar>::new();
    let mut pending_tone: Option<(HangulTone, f32, f32)> = None;

    for token in tokens {
        match token {
            HangulToken::WaitShort => {
                results.push(HangulSpeekChar {
                    pitch: 1.0,
                    rate: 1.0,
                    tone: HangulTone::LOW,
                    spell: ' ',
                    speek: ' ',
                });
            }
            HangulToken::WaitLong => {
                results.push(HangulSpeekChar {
                    pitch: 1.0,
                    rate: 1.0,
                    tone: HangulTone::LOW,
                    spell: ',',
                    speek: ',',
                });
            }
            HangulToken::ToneHigh => {
                pending_tone = Some((HangulTone::HIGH, 1.05, 1.0));
            }
            HangulToken::ToneLong => {
                pending_tone = Some((HangulTone::LONG, 1.025, 0.95));
            }
            HangulToken::Hangul(mut curr_char) => {
                let mut speek_char = if let Some((tone, pitch, speed)) = pending_tone.take() {
                    HangulSpeekChar::from_tone(tone, pitch, speed)
                } else {
                    HangulSpeekChar::default()
                };

                speek_char.spell = curr_char.to_char();

                if let Some(prev_speek) = results.last_mut()
                    && prev_speek.spell != ' '
                    && prev_speek.spell != ','
                {
                    let mut prev_char = HangulChar::from_char(prev_speek.speek)?;
                    prev_char.sori_link(&mut curr_char)?;
                    prev_speek.speek = prev_char.to_char();
                }

                speek_char.speek = curr_char.to_char();
                results.push(speek_char);
            }
        }
    }

    Ok(results)
}
