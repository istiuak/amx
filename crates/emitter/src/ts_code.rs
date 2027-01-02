use parser::{
    AstBaseNode, AstChildNode, AstDeclarationNode, AstRootNode, AstTagNode, CstBaseNode,
    CstNodeKind, Meta, Prop,
};

use crate::{CodeInformation, Emitter, Mapping};

impl<'a> Emitter<'a> {
    pub(crate) const KEYWORDS: &[(&str, &str)] = &[
        (".if", "if"),
        (".elseif", "else if"),
        (".else", "else"),
        (".for", "for"),
    ];

    pub(crate) fn emit_ts_code(&mut self, root: &AstRootNode) {
        let start = &root.block_start.meta;
        let open = format!(
            "({{ toIr(): Array<ht.Node> {{ const {}: Array<ht.Node> = [];",
            self.target
        );
        self.segment(
            &open,
            start.offset,
            start.length,
            CodeInformation::VERIFICATION,
        );

        for node in &root.nodes {
            self.emit_node(node);
        }

        let end = &root.block_end.meta;
        let close = format!("return {}; }} }})", self.target);
        self.segment(
            &close,
            end.offset,
            end.length,
            CodeInformation::VERIFICATION,
        );
    }

    fn emit_node(&mut self, node: &AstChildNode) {
        match node {
            AstChildNode::TextStatic(text) => self.emit_text_static(text),
            AstChildNode::TextExpr(text) => self.emit_text_expr(text),
            AstChildNode::Declaration(declaration) => self.emit_declaration(declaration),
            AstChildNode::Tag(tag) => self.emit_tag(tag),
        }
    }

    fn emit_text_static(&mut self, node: &AstBaseNode) {
        if node.meta.content.trim().is_empty() {
            return;
        }

        self.emit_raw(&node.meta);
    }

    fn emit_declaration(&mut self, node: &AstDeclarationNode) {
        self.emit_raw(&node.meta);
    }

    fn emit_raw(&mut self, meta: &Meta) {
        let value = serde_json::to_string(&meta.content).unwrap();
        let open = format!("{}.push(", self.target);
        self.segment(
            &open,
            meta.offset,
            meta.length,
            CodeInformation::VERIFICATION,
        );
        self.segment(
            &format!("{{ html: {value} }}"),
            meta.offset,
            meta.length,
            CodeInformation::VERIFICATION,
        );
        self.segment(
            ");",
            meta.offset,
            meta.length,
            CodeInformation::VERIFICATION,
        );
    }

    fn emit_text_expr(&mut self, node: &AstBaseNode) {
        let meta = &node.meta;
        let open = format!("{}.push(", self.target);
        self.segment(
            &open,
            meta.offset,
            meta.length,
            CodeInformation::VERIFICATION,
        );
        self.emit_meta(meta);
        self.segment(
            ");",
            meta.offset,
            meta.length,
            CodeInformation::VERIFICATION,
        );
    }

    fn emit_tag(&mut self, node: &AstTagNode) {
        let less_than = &node.open[0].meta;
        let (closing_offset, closing_length) = self.closing_range(node);
        let directive = node
            .props
            .iter()
            .find(|prop| prop.key.content.starts_with('.'));

        if let Some(prop) = directive {
            self.emit_directive(prop);
            self.segment(
                "{",
                less_than.offset,
                less_than.length,
                CodeInformation::VERIFICATION,
            );
        }

        let mut children = String::new();
        let has_children = node
            .children
            .iter()
            .any(|child| !matches!(child, AstChildNode::TextStatic(text) if text.meta.content.trim().is_empty()));

        if has_children || !node.component {
            self.name_count += 1;
            children = format!("__$ht__c{}", self.name_count);
            let declare = format!("const {children}: Array<ht.Node> = [];");
            self.segment(
                &declare,
                less_than.offset,
                less_than.length,
                CodeInformation::VERIFICATION,
            );
            let parent = std::mem::replace(&mut self.target, children.clone());

            for child in &node.children {
                self.emit_node(child);
            }

            self.target = parent;
        }

        let push = format!("{}.push(", self.target);
        self.segment(
            &push,
            less_than.offset,
            less_than.length,
            CodeInformation::VERIFICATION,
        );

        if node.component {
            self.emit_component(node, &children, closing_offset, closing_length);
        } else {
            self.emit_element(node, &children, closing_offset, closing_length);
        }

        self.segment(
            ");",
            closing_offset,
            closing_length,
            CodeInformation::VERIFICATION,
        );

        if directive.is_some() {
            self.segment(
                "}",
                closing_offset,
                closing_length,
                CodeInformation::VERIFICATION,
            );
        }
    }
    fn closing_range(&self, node: &AstTagNode) -> (usize, usize) {
        let mut nodes = &node.close;
        let mut first = 0;

        if node.self_closing {
            nodes = &node.open;
            first = node.open.len() - 1;
        }

        let start = nodes[first].meta.offset;
        let last = &nodes[nodes.len() - 1].meta;
        (start, last.offset + last.length - start)
    }

    fn emit_directive(&mut self, prop: &Prop) {
        let key = prop.key.content.to_ascii_lowercase();

        for (directive, keyword) in Self::KEYWORDS {
            if key == *directive {
                self.segment(
                    keyword,
                    prop.key.offset,
                    prop.key.length,
                    CodeInformation::VERIFICATION,
                );
            }
        }

        if let Some(value) = &prop.value {
            self.emit_meta(value);
        }
    }

    fn emit_element(&mut self, node: &AstTagNode, children: &str, offset: usize, length: usize) {
        let less_than = &node.open[0].meta;
        let name = find_tag_name(&node.open);
        self.segment(
            "{",
            less_than.offset,
            less_than.length,
            CodeInformation::VERIFICATION,
        );

        if let Some(name) = name {
            let tag = format!("tag: \"{}\",", name.content);
            self.segment(
                &tag,
                name.offset,
                name.length,
                CodeInformation::VERIFICATION,
            );
        }

        self.segment(
            "attrs: {",
            less_than.offset,
            less_than.length,
            CodeInformation::VERIFICATION,
        );
        self.emit_attributes(&node.props);
        let tail = format!("}}, children: {children}");
        self.segment(&tail, offset, length, CodeInformation::VERIFICATION);
        self.segment("}", offset, length, CodeInformation::VERIFICATION);
    }

    fn emit_component(&mut self, node: &AstTagNode, children: &str, offset: usize, length: usize) {
        let less_than = &node.open[0].meta;

        if let Some(name) = find_tag_name(&node.open) {
            self.emit_meta(name);
            let generated_length = name.content.encode_utf16().count();

            if let Some(closing) = find_tag_name(&node.close) {
                self.push_mapping(
                    CodeInformation::NAVIGATION,
                    closing.offset,
                    closing.length,
                    self.position() - generated_length,
                    generated_length,
                );
            }
        }

        self.segment(
            "(",
            less_than.offset,
            less_than.length,
            CodeInformation::VERIFICATION,
        );
        self.segment(
            "{",
            less_than.offset,
            less_than.length,
            CodeInformation::VERIFICATION,
        );

        for space in &node.open {
            if space.kind == CstNodeKind::Space {
                self.segment(
                    "",
                    space.meta.offset,
                    space.meta.length,
                    CodeInformation::COMPLETION,
                );
            }
        }

        self.emit_attributes(&node.props);

        if !children.is_empty() {
            let property = format!("children: {children}");
            self.segment(&property, offset, length, CodeInformation::VERIFICATION);
        }

        self.segment("}", offset, length, CodeInformation::VERIFICATION);
        self.segment(")", offset, length, CodeInformation::VERIFICATION);
    }

    fn emit_attributes(&mut self, props: &[Prop]) {
        for prop in props {
            let key = &prop.key;

            if key.content.starts_with('.') {
                continue;
            }

            let is_identifier = key
                .content
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$');

            if is_identifier {
                self.emit_meta(key);
            } else {
                let quoted = format!("\"{}\"", key.content);
                self.segment(
                    &quoted,
                    key.offset,
                    key.length,
                    CodeInformation::VERIFICATION,
                );
            }

            self.segment(":", key.offset, key.length, CodeInformation::VERIFICATION);
            self.emit_value(prop);
            self.segment(",", key.offset, key.length, CodeInformation::VERIFICATION);
        }
    }
    fn emit_value(&mut self, prop: &Prop) {
        let Some(value) = &prop.value else {
            self.segment(
                "true",
                prop.key.offset,
                prop.key.length,
                CodeInformation::VERIFICATION,
            );
            return;
        };

        let is_static = value.content.starts_with('"') || value.content.starts_with('\'');
        let needs_escape = value.content.contains(['\n', '\r', '\\']);

        if is_static && needs_escape {
            let inner = &value.content[1..value.content.len() - 1];
            let escaped = serde_json::to_string(inner).unwrap();
            self.segment(
                &escaped,
                value.offset,
                value.length,
                CodeInformation::VERIFICATION,
            );
            return;
        }

        self.emit_meta(value);
    }

    fn emit_meta(&mut self, meta: &Meta) {
        if meta.content.is_empty() {
            return;
        }

        let original_source = self.original;
        let end = meta.offset + meta.length;
        let original = &original_source[meta.offset..end];

        if meta.length > 0 && meta.content.starts_with(original) {
            self.segment(original, meta.offset, meta.length, CodeInformation::FULL);
            let added = &meta.content[original.len()..];

            if !added.is_empty() {
                self.segment(added, end, 0, CodeInformation::VERIFICATION);
            }

            return;
        }

        self.segment(
            &meta.content,
            meta.offset,
            meta.length,
            CodeInformation::VERIFICATION,
        );
    }

    fn position(&self) -> usize {
        self.generated_offset + self.generated_length
    }

    fn segment(&mut self, text: &str, offset: usize, length: usize, data: CodeInformation) {
        let position = self.position();
        let touches = self
            .mappings
            .last()
            .is_none_or(|last| last.generated_offsets[0] + last.generated_lengths[0] == position);

        if touches {
            self.write(" ");
        }

        let generated_length = text.encode_utf16().count();
        self.push_mapping(data, offset, length, self.position(), generated_length);
        self.write(text);
    }

    fn push_mapping(
        &mut self,
        data: CodeInformation,
        offset: usize,
        length: usize,
        generated_offset: usize,
        generated_length: usize,
    ) {
        let source_offset = self.original[..offset].encode_utf16().count();
        let source_length = self.original[offset..offset + length]
            .encode_utf16()
            .count();

        self.mappings.push(Mapping {
            source_offsets: vec![source_offset],
            generated_offsets: vec![generated_offset],
            lengths: vec![source_length],
            generated_lengths: vec![generated_length],
            data,
        });
    }

    fn write(&mut self, text: &str) {
        self.generated.push_str(text);
        self.generated_length += text.encode_utf16().count();
    }
}

fn find_tag_name(nodes: &[CstBaseNode]) -> Option<&Meta> {
    nodes
        .iter()
        .find(|node| node.kind == CstNodeKind::TagName)
        .map(|node| &node.meta)
}
