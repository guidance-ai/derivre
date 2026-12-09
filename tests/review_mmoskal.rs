use derivre::{JsonQuoteOptions, Regex, RegexBuilder};

// Клетки по ревью mmoskal (PR#32). Входы — JSON-строки целиком (с кавычками),
// т.к. regular() (raw_mode=false) оборачивает выражение в кавычки сам.
fn matcher(builder: &mut RegexBuilder, pattern: &str, options: JsonQuoteOptions) -> Regex {
    let inner = builder.mk_regex(pattern).unwrap();
    let quoted = builder.json_quote(inner, &options).unwrap();
    builder.to_regex(quoted)
}

fn with_solidus() -> JsonQuoteOptions {
    let mut o = JsonQuoteOptions::regular();
    o.allowed_escapes.push('/');
    o
}

#[test]
fn review1_negated_class_rejects_both_spellings_when_enabled() {
    // [^/] with '/' enabled: `\/` is a spelling of `/`, which the class
    // excludes, so both spellings must be rejected (no bypass via the pair).
    let mut b = RegexBuilder::new();
    let mut rx = matcher(&mut b, "[^/]", with_solidus());
    assert!(!rx.is_match("\"/\""));
    assert!(!rx.is_match("\"\\/\""));
    assert!(rx.is_match("\"x\""));
}

#[test]
fn review2_literal_accepts_both_spellings_when_enabled() {
    let mut b = RegexBuilder::new();
    let mut rx = matcher(&mut b, "a/b", with_solidus());
    assert!(rx.is_match("\"a/b\""));
    assert!(rx.is_match("\"a\\/b\""));
}

#[test]
fn review2_narrow_class_accepts_both_spellings_when_enabled() {
    let mut b = RegexBuilder::new();
    let mut rx = matcher(&mut b, "[/x]", with_solidus());
    assert!(rx.is_match("\"/\""));
    assert!(rx.is_match("\"\\/\""));
}

#[test]
fn review3_shared_builder_cache_respects_option_change_order_a() {
    // quote (?s:.*) twice on one builder: first with '/', then without
    let mut b = RegexBuilder::new();
    let mut with = matcher(&mut b, "(?s:.*)", with_solidus());
    assert!(with.is_match("\"\\/\""));
    let mut without = matcher(&mut b, "(?s:.*)", JsonQuoteOptions::regular());
    assert!(!without.is_match("\"\\/\""));
}

#[test]
fn review3_shared_builder_cache_respects_option_change_order_b() {
    // and the reverse order
    let mut b = RegexBuilder::new();
    let mut without = matcher(&mut b, "(?s:.*)", JsonQuoteOptions::regular());
    assert!(!without.is_match("\"\\/\""));
    let mut with = matcher(&mut b, "(?s:.*)", with_solidus());
    assert!(with.is_match("\"\\/\""));
}
