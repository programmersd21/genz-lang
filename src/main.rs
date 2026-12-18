mod ast;
mod error;
mod interpreter;
mod lexer;
mod parser;

use std::fs;
use std::path::PathBuf;
use std::process;

use clap::Parser as ClapParser;

use crate::interpreter::Interpreter;
use crate::parser::Parser;

// cli arguments parsed by clap; nothing fancy, just a file path and two debug flags
#[derive(ClapParser)]
#[command(name = "genz-lang", version, about = "Execute .bruh scripts")]
struct Cli {
    file: PathBuf,

    #[arg(long, help = "Print lexer tokens and exit")]
    tokens: bool,

    #[arg(long, help = "Print parsed AST and exit")]
    ast: bool,
}

// entrypoint: read file -> lex -> parse -> interpret, bailing with exit(1) on any skill issue
fn main() {
    let cli = Cli::parse();
    let filename = cli.file.to_string_lossy();

    // read the entire .bruh file into memory; if you're writing a 4gb .bruh script, seek help
    let src = match fs::read_to_string(&cli.file) {
        Ok(s) => s,
        Err(err) => {
            eprintln!("💀 SKILL ISSUE: failed to read `{filename}`: {err}");
            process::exit(1);
        }
    };

    let tokens = match lexer::tokenize(&src) {
        Ok(t) => t,
        Err(diag) => {
            // lexing failed, roast the user and bail
            diag.render(&filename, &src);
            process::exit(1);
        }
    };

    if cli.tokens {
        for tok in &tokens {
            println!("{:?} @ {:?}", tok.token, tok.span);
        }
        return;
    }

    let mut parser = Parser::new(tokens, src.len());
    let program = match parser.parse() {
        Ok(p) => p,
        Err(diag) => {
            diag.render(&filename, &src);
            process::exit(1);
        }
    };

    if cli.ast {
        println!("{program:#?}");
        return;
    }

    let mut interpreter = Interpreter::new();
    // if anything blows up here, it's a skill issue
    if let Err(diag) = interpreter.run(&program) {
        diag.render(&filename, &src);
        process::exit(1);
    }
}
