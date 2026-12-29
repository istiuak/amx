use oxc_lexer::{LexOptions, Lexer, PAD, TokenKind, Tokens};

pub struct BlockFinder<'a> {
    source: &'a str,
    tokens: Tokens,
}

impl<'a> BlockFinder<'a> {
    pub fn new(source: &'a str) -> Self {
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

        Self { tokens, source }
    }

    fn is_hash(&self, idx: usize) -> bool {
        let kind = self.tokens.kinds()[idx];
        let span = self.tokens.spans()[idx];

        let start = usize::try_from(span.start).expect("Failed to Convert Span Start");
        let end = usize::try_from(span.end).expect("Failed to Convert Span End");

        kind == TokenKind::Invalid && start + 1 == end && self.source.get(start..end) == Some("#")
    }

    fn is_colon(&self, idx: usize) -> bool {
        let kind = self.tokens.kinds()[idx];
        let span = self.tokens.spans()[idx];

        let start = usize::try_from(span.start).expect("Failed to Convert Span Start");
        let end = usize::try_from(span.end).expect("Failed to Convert Span End");

        kind == TokenKind::Colon && start + 1 == end && self.source.get(start..end) == Some(":")
    }

    pub fn find(&self, start: u32) -> Option<u32> {
        let spans = self.tokens.spans();

        for idx in 0..self.tokens.token_count() {
            if spans[idx].start < start {
                continue;
            }

            if idx + 1 < self.tokens.token_count() && self.is_hash(idx) && self.is_colon(idx + 1) {
                return Some(spans[idx].start);
            }
        }

        None
    }
}
