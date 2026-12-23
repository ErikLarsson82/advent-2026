use std::env;

fn main() {
    let args: Vec<String> = env::args().collect();

    let puzzle_input = {
        if args.iter().any(|arg|arg==&String::from("two")) {
            INPUT
        } else {
            INPUT_MORE
        }
    };
    println!("args {:?}", args);
    println!("puzzle_input {:?}", puzzle_input);
}

static INPUT: &str = r#"
what
even
is
this
"#;

static INPUT_MORE: &str = r#"
what
daddy
"#;