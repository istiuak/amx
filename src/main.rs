use finder::Finder;
use lexer::Lexer;
use parser::Parser;
fn main() {
    let source = r#"#:
        Test (text)
      :#
    
    "#;

    let finder = Finder::new(source);
    let position = finder.find_block_start(0);

    if let Some(position) = position {
        let start = usize::try_from(position).expect("failed To Cast");
        let mut lexer = Lexer::new(source, finder);
        let tokens = lexer.from(start);

        let parser = Parser::new(tokens);
        let (root, remidations) = parser.generate_tree();
        println!("{:?}", root)
    }
}
