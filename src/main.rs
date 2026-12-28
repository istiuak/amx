use crate::lexer::Lexer;

mod lexer;

fn main() {
    let source = String::from("#:");

    let mut lexer = Lexer::new(source);
    let tokens = lexer.from(0);

    println!("{:?}", tokens)
}
