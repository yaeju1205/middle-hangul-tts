use middle_korean_translate::{hangul_parse::hangul_parse, hangul_tokenize::hangul_tokenize};

fn main() {
    println!(
        "{:?}",
        hangul_parse(
            hangul_tokenize("나랏.말:ᄊᆞ.미 듀ᇰ귁.에 달.아 ᄆᆞㅿᆞᆯ 사.ᄅᆞᆷ.이 호ᇙ 배 이.셔.도").unwrap()
        )
        .unwrap()
    );
}
