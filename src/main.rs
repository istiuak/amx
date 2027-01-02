use std::io;

use finder::Finder;
use lexer::{Lexer, log_tokens, write_tokens};
use parser::{Parser, log_remidations, log_tree, write_remidations, write_tree};

fn main() -> io::Result<()> {
    let source = r#"#:
        <div class="page">
            <div .if=(owner !== null)>
                Owner: (owner.name)
            </div>

            <ul>
                <li .for=(let user in users) .elseif=(test)>
                    <a href:data?$^^&sdf=(user.profile)>(user.name)</a>
                </li>
            </ul>
        </div>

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
