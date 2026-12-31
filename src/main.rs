use std::io;

use finder::Finder;
use lexer::{Lexer, log_tokens, write_tokens};
use parser::{Parser, log_remidations, log_tree, write_remidations, write_tree};

fn main() -> io::Result<()> {
    let source = r#"#:
    <!Doctype>
        <div class="page" id="home">
            <header class="top">
                <h1>Welcome (user.name)</h1>
                <img src="logo.png" alt="Logo" />
            </header>

            <main>
                <span .when=(process.env.Show)>content</span>

                <Card title="Profile" count=(items.length)>
                    <p>You have (items.length) items</p>
                    <input type="text" value=(user.email) disabled />
                </Card>

                <ul>
                    <li>First</li>
                    <li>Second</li>
                    <li>(third.label)</li>
                </ul>
            </main>

            <footer>
                <a href="/about">About</a>
                <br />
            </footer>

    :#
    "#;

    let finder = Finder::new(source);

    let Some(position) = finder.find_block_start(0) else {
        println!("No block found");
        return Ok(());
    };

    let start = usize::try_from(position).expect("failed To Cast");
    let mut lexer = Lexer::new(source, finder);
    let tokens = lexer.from(start);

    log_tokens(&tokens);
    write_tokens(&tokens, "tokens.json");

    let parser = Parser::new(tokens);
    let (tree, remidations) = parser.generate_tree();

    log_tree(&tree);
    log_remidations(&remidations);

    write_tree(&tree, "tree.json")?;
    write_remidations(&remidations, "remidations.json")?;

    Ok(())
}
