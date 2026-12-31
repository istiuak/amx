use oxc_lexer::{LexOptions, Lexer, PAD, Tokens};

pub struct Finder<'a> {
    pub(crate) source: &'a str,
    pub(crate) tokens: Tokens,
}

impl<'a> Finder<'a> {
    pub fn new(source: &'a str) -> Self {
        let tokens = Self::lex(source);

        Self { tokens, source }
    }

    pub(crate) fn lex(source: &str) -> Tokens {
        let len = source.len();
        let mut src = source.as_bytes().to_vec();
        src.resize(len + PAD, 0);
        let options = LexOptions {
            source_type_module: true,
            jsx: false,
            ts: true,
            validate_regexp_literals: false,
            emit_comments: false,
            emit_whitespace: true,
            collect_line_table: false,
            tolerate_hashbang: false,
            validate_utf8: false,
            strip_utf8_bom: true,
            max_oracle_depth: 65536,
            max_token_count: 0,
        };
        let mut tokens = Tokens::new();
        Lexer::new().lex(&src, len, options, &mut tokens);
        tokens
    }

    pub fn log_tokens(&self) {
        for i in 0..self.tokens.token_count() {
            let kinds = self.tokens.kinds();
            let spans = self.tokens.spans();

            let start = usize::try_from(spans[i].start).expect("Fail To Convert Into usize");
            let end = usize::try_from(spans[i].end).expect("Fail To Convert Into usize");
            let text = &self.source[start..end];

            println!(
                "--- Token #{} ---\n  Kind  : {:?}\n  Span  : {}..{}\n  Text  : {:?}",
                i, kinds[i], start, end, text
            );
        }
    }
}
