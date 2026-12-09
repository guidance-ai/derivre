use derivre::{JsonQuoteOptions, RegexBuilder, RegexAst};
fn main() {
    let mut b = RegexBuilder::new();
    let inner = b.mk_regex("(?s:.*)").unwrap();
    println!("inner expr ref: {:?}", inner);
    let mut o = JsonQuoteOptions::regular();
    o.allowed_escapes.push('/');
    let quoted = b.json_quote(inner, &o).unwrap();
    let mut s = String::new();
    RegexAst::ExprRef(quoted).write_to_str(&mut s, 400, None);
    println!("ast: {}", s);
}
