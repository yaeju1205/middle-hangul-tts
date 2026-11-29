use crate::{
    hangul_char::HangulChar,
    hangul_char_speek::{HangulSpeekChar, HangulTone},
    hangul_tokenize::HangulToken,
};

pub fn hangul_parse(tokens: Vec<HangulToken>) -> Result<Vec<HangulSpeekChar>, String> {
    let mut results = Vec::<HangulSpeekChar>::new();
    let mut pending_tone: Option<HangulTone> = None;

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
                pending_tone = Some(HangulTone::HIGH);
            }
            HangulToken::ToneLong => {
                pending_tone = Some(HangulTone::LONG);
            }
            HangulToken::Hangul(mut curr_char) => {
                let tone = pending_tone.take().unwrap_or(HangulTone::LOW);
                let mut speek_char = HangulSpeekChar::from_tone(tone);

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
