mod finder;
mod lexer;

use finder::Finder;
use lexer::Lexer;
fn main() {
    let source = r#"
     

     #:
     <!Render .for=(const user in users)>
     <span>test</span>
      :#
    
    "#;

    let finder = Finder::new(source);
    let position = finder.find_block_start(0);

    if let Some(position) = position {
        let start = usize::try_from(position).expect("failed To Cast");
        let mut lexer = Lexer::new(source, finder);
        let tokens = lexer.from(start);
        println!("{:?}", tokens)
    }
}
