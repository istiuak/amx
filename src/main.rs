mod finder;
mod lexer;
fn main() {
    let source = r#"
1.5
    "#;

    let finder = finder::Finder::new(source);
    finder.log_tokens();
    let outcome = finder.find_block_start(0);
}
