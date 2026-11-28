use middle_korean_translate::{hangul_parse::hangul_parse, hangul_tokenize::hangul_tokenize};

fn main() {
    println!("{:?}", hangul_parse(hangul_tokenize("감아:서")));
}
