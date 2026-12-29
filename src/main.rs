mod find;
use find::BlockFinder;
fn main() {
    let source = r#"

    let string = " #: :# "

    // Test #:
    const data = #:
        <span></span>
    :#
    
    "#;

    let finder = BlockFinder::new(source);
    let outcome = finder.find(0);
    println!("{:?}", outcome)
}
