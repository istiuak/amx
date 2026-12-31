use finder::Finder;
use lexer::Lexer;
use parser::Parser;

fn main() {
    let source = r#"#:
       <span> test (expr)
       
       
        <span .when=(process.env.Show)>content</span>
       
       
        </span>
      :#
    
    "#;

    let finder = Finder::new(source);
    let position = finder.find_block_start(0);

    if let Some(position) = position {
        let start = usize::try_from(position).expect("failed To Cast");
        let mut lexer = Lexer::new(source, finder);
        let tokens = lexer.from(start);

        let parser = Parser::new(tokens);

        let (tree, remidation) = parser.generate_tree();

        println!("{:?}", tree)
    }
}
