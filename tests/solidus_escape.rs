use derivre::{JsonQuoteOptions, Regex, RegexBuilder};

fn json_string_matcher(options: JsonQuoteOptions) -> Regex {
    let mut b = RegexBuilder::new();
    let inner = b.mk_regex("(?s:.*)").unwrap();
    let quoted = b.json_quote(inner, &options).unwrap();
    b.into_regex(quoted)
}

/// `\/` is valid JSON (RFC 8259 §7); it must stay rejected unless opted in
/// via `allowed_escapes` containing `/`.
#[test]
fn solidus_escape_opt_in() {
    let mut with_solidus = JsonQuoteOptions::regular();
    with_solidus.allowed_escapes.push('/');
    let mut rx = json_string_matcher(with_solidus);
    assert!(rx.is_match("\"a\\/b\""));
    assert!(rx.is_match("\"\\/\""));
    assert!(rx.is_match("\"a/b\""));

    let mut default_rx = json_string_matcher(JsonQuoteOptions::regular());
    assert!(!default_rx.is_match("\"a\\/b\""));
    assert!(default_rx.is_match("\"a/b\""));
}
