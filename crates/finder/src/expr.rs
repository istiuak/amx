use crate::core::Finder;
use oxc_lexer::TokenKind;

impl<'a> Finder<'a> {
    pub fn find_expr_end(&self, start: u32) -> u32 {
        let offset = usize::try_from(start).expect("Failed to Convert Expr Start");
        let tokens = Self::lex(&self.source[offset..]);
        let kinds = tokens.kinds();
        let spans = tokens.spans();

        let mut depth = 0;
        let mut end = start;

        for cursor in 0..tokens.token_count() {
            let kind = kinds[cursor];
            if kind == TokenKind::Eof {
                break;
            }
            end = start + spans[cursor].end;

            if kind == TokenKind::LParen {
                depth += 1;
            }

            if kind == TokenKind::RParen {
                depth -= 1;
            }

            if depth == 0 {
                return end;
            }
        }

        end
    }
}
