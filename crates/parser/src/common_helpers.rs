use crate::{
    AstChildNode, AstTagNode, CstBaseNode, CstNodeKind, InsertMode, Meta, Parser, Remidation, Span,
};
use lexer::{Token, TokenKind};

impl Parser {
    pub(crate) fn inbound(&self) -> bool {
        self.cursor < self.length
    }

    pub(crate) fn peek(&self, offset: usize) -> &Token {
        &self.tokens[self.cursor + offset]
    }

    pub(crate) fn advance(&mut self, offset: usize) {
        self.cursor = self.cursor + offset
    }

    pub(crate) fn span(&self) -> Span {
        Span {
            start: self.track,
            end: self.cursor,
        }
    }

    pub(crate) fn span_from(&self, start: usize) -> Span {
        Span {
            start,
            end: self.cursor,
        }
    }

    pub(crate) fn meta(&self) -> Meta {
        if self.length == 0 {
            return Meta {
                offset: 0,
                length: 0,
                content: String::new(),
            };
        }

        let slice = &self.tokens[self.track..self.cursor];
        let mut length = 0;
        let mut content = String::new();

        for token in slice {
            length += token.content.len();
            content.push_str(&token.content);
        }

        Meta {
            offset: slice[0].start,
            length,
            content,
        }
    }

    pub(crate) fn sync(&mut self) {
        self.track = self.cursor;
    }

    pub(crate) fn set_mode(&mut self) {
        if self.inbound() {
            let token = self.peek(0);
            if token.kind == TokenKind::BlockStart {
                self.mode = InsertMode::BlockStart
            } else if token.kind == TokenKind::TextStatic {
                self.mode = InsertMode::TextStatic
            } else if token.kind == TokenKind::TextExpr {
                self.mode = InsertMode::TextExpr
            } else if token.kind == TokenKind::DeclarationStart {
                self.mode = InsertMode::Declaration
            } else if token.kind == TokenKind::OpeningTagStart {
                self.mode = InsertMode::OpenTag
            } else if token.kind == TokenKind::ClosingTagStart {
                self.mode = InsertMode::CloseTag
            } else if token.kind == TokenKind::BlockEnd {
                self.mode = InsertMode::BlockEnd
            }
        } else {
            self.mode = InsertMode::Complete
        }
    }

    pub(crate) fn create_cst_node(&mut self, kind: CstNodeKind) -> CstBaseNode {
        self.advance(1);
        CstBaseNode {
            kind: kind,
            meta: self.meta(),
            span: self.span(),
        }
    }

    pub(crate) fn is_component(&self, name: &str) -> bool {
        let first = name
            .chars()
            .next()
            .expect("Impossible:: TagName Is Empty. Its Not a Valid Token");

        first.is_ascii_uppercase() || first == '_' || first == '$' || name.contains('.')
    }

    pub(crate) fn append_child(&mut self, node: AstChildNode) {
        match self.stack.last_mut() {
            Some(parent) => parent.children.push(node),
            None => self.root.nodes.push(node),
        }
    }

    pub(crate) fn previous_element(&self) -> Option<&AstTagNode> {
        let siblings = match self.stack.last() {
            Some(parent) => &parent.children,
            None => &self.root.nodes,
        };

        let previous = siblings
            .iter()
            .rev()
            .find(|child| !child.content().trim().is_empty());

        let Some(AstChildNode::Tag(tag)) = previous else {
            return None;
        };

        Some(tag)
    }

    pub(crate) fn append_remidation(&mut self, remidation: Remidation) {
        self.remidations.push(remidation);
    }

    pub(crate) fn empty_cst_nodes_content(&mut self, nodes: &mut [CstBaseNode]) {
        for node in nodes {
            node.meta.content = String::from("");
        }
    }

    pub(crate) fn computed_meta(
        &self,
        open: &[CstBaseNode],
        children: &[AstChildNode],
        close: &[CstBaseNode],
    ) -> Meta {
        let mut content = String::new();

        for node in open {
            content.push_str(&node.meta.content);
        }

        for child in children {
            content.push_str(child.content());
        }

        for node in close {
            content.push_str(&node.meta.content);
        }

        let previous = &self.tokens[self.cursor - 1];
        let source_end = previous.start + previous.content.len();
        let offset = open[0].meta.offset;

        Meta {
            offset,
            length: source_end - offset,
            content,
        }
    }

    pub(crate) fn close_unclosed_tags(&mut self) {
        while !self.stack.is_empty() {
            let mut node = self.stack.pop().unwrap();
            self.repair_unclosed_tag(&mut node);
            node.span = self.span_from(node.span.start);
            node.meta = self.computed_meta(&node.open, &node.children, &node.close);
            let tag = AstChildNode::Tag(node);
            self.append_child(tag);
        }
    }
}
