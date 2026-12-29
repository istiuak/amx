use super::core::Finder;
use oxc_lexer::TokenKind;
impl<'a> Finder<'a> {
    fn is_hash(&self, idx: usize) -> bool {
        let kinds = self.tokens.kinds();
        let spans = self.tokens.spans();

        let start = usize::try_from(spans[idx].start).expect("Failed to Convert Span Start");
        let end = usize::try_from(spans[idx].end).expect("Failed to Convert Span End");

        kinds[idx] == TokenKind::Invalid
            && start + 1 == end
            && self.source.get(start..end) == Some("#")
    }

    fn is_colon(&self, idx: usize) -> bool {
        let kinds = self.tokens.kinds();
        let spans = self.tokens.spans();

        let start = usize::try_from(spans[idx].start).expect("Failed to Convert Span Start");
        let end = usize::try_from(spans[idx].end).expect("Failed to Convert Span End");

        kinds[idx] == TokenKind::Invalid
            && start + 1 == end
            && self.source.get(start..end) == Some(":")
    }

    pub fn find_block_start(&self, start: u32) -> Option<u32> {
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
