use oxc_lexer::TokenKind;

use super::core::Finder;

impl<'a> Finder<'a> {
    pub fn find_expr_end(&self, start: u32) -> u32 {
        let kinds = self.tokens.kinds();
        let spans = self.tokens.spans();
        let count = self.tokens.token_count();

        let mut cursor = 0;
        while cursor < count && spans[cursor].start < start {
            cursor += 1;
        }

        let mut depth = 0;
        let mut end = start;

        while cursor < count {
            let kind = kinds[cursor];
            if kind == TokenKind::Eof {
                break;
            }
            end = spans[cursor].end;

            if kind == TokenKind::LParen {
                depth += 1;
            }

            if kind == TokenKind::RParen {
                depth -= 1;
            }

            if depth == 0 {
                return end;
            }

            cursor += 1;
        }

        end
    }
}
