use std::fmt;

use logos::{Lexer, Logos};

use crate::error::{Diagnostic, Span};

#[derive(Logos, Debug, Clone, PartialEq)]
#[logos(skip r"[ \t\r\n]+")]
#[logos(skip(r"(//|#!)[^\n]*", allow_greedy = true))]
pub enum Token {
    #[token("let him cook")]
    #[token("let her cook")]
    #[token("let them cook")]
    LetHimCook,
    #[token("vibe check")]
    VibeCheck,
    #[token("ngl")]
    Ngl,
    #[token("hold up")]
    HoldUp,
    #[token("cook")]
    Cook,
    #[token("serve")]
    Serve,
    #[token("yapping")]
    #[token("yap")]
    Yapping,
    #[token("absolute cinema")]
    AbsoluteCinema,
    #[token("no cap")]
    #[token("fr")]
    #[token("bussin")]
    NoCap,
    #[token("cap")]
    #[token("sus")]
    Cap,
    #[token("ghosted")]
    #[token("npc")]
    Ghosted,

    #[token("==")]
    EqEq,
    #[token("!=")]
    BangEq,
    #[token("<=")]
    Le,
    #[token(">=")]
    Ge,
    #[token("<")]
    Lt,
    #[token(">")]
    Gt,
    #[token("=")]
    Eq,
    #[token("+")]
    Plus,
    #[token("-")]
    Minus,
    #[token("*")]
    Star,
    #[token("/")]
    Slash,
    #[token("%")]
    Percent,
    #[token("!")]
    Bang,

    #[token("(")]
    LParen,
    #[token(")")]
    RParen,
    #[token("{")]
    LBrace,
    #[token("}")]
    RBrace,
    #[token(",")]
    Comma,

    #[regex(r"[0-9]+", |lex| lex.slice().parse::<i64>().ok())]
    Int(i64),

    #[regex(r#""([^"\\]|\\.)*""#, parse_string)]
    Str(String),

    #[regex(r"[a-zA-Z_][a-zA-Z0-9_]*", |lex| lex.slice().to_string())]
    Ident(String),
}

// human-readable token names so parser errors don't leak raw rust enum variants like `RBrace`
impl fmt::Display for Token {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Token::LetHimCook => write!(f, "let him cook"),
            Token::VibeCheck => write!(f, "vibe check"),
            Token::Ngl => write!(f, "ngl"),
            Token::HoldUp => write!(f, "hold up"),
            Token::Cook => write!(f, "cook"),
            Token::Serve => write!(f, "serve"),
            Token::Yapping => write!(f, "yapping"),
            Token::AbsoluteCinema => write!(f, "absolute cinema"),
            Token::NoCap => write!(f, "no cap"),
            Token::Cap => write!(f, "cap"),
            Token::Ghosted => write!(f, "ghosted"),
            Token::EqEq => write!(f, "=="),
            Token::BangEq => write!(f, "!="),
            Token::Le => write!(f, "<="),
            Token::Ge => write!(f, ">="),
            Token::Lt => write!(f, "<"),
            Token::Gt => write!(f, ">"),
            Token::Eq => write!(f, "="),
            Token::Plus => write!(f, "+"),
            Token::Minus => write!(f, "-"),
            Token::Star => write!(f, "*"),
            Token::Slash => write!(f, "/"),
            Token::Percent => write!(f, "%"),
            Token::Bang => write!(f, "!"),
            Token::LParen => write!(f, "("),
            Token::RParen => write!(f, ")"),
            Token::LBrace => write!(f, "{{"),
            Token::RBrace => write!(f, "}}"),
            Token::Comma => write!(f, ","),
            Token::Int(n) => write!(f, "{n}"),
            Token::Str(s) => write!(f, "\"{s}\""),
            Token::Ident(name) => write!(f, "{name}"),
        }
    }
}

fn parse_string(lex: &mut Lexer<Token>) -> Option<String> {
    // strip the surrounding quotes and unescape the usual suspects
    let raw = lex.slice();
    let inner = &raw[1..raw.len() - 1];
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();

    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                '"' => out.push('"'),
                '\\' => out.push('\\'),
                other => {
                    out.push('\\');
                    out.push(other);
                }
            }
        } else {
            out.push(c);
        }
    }

    Some(out)
}

#[derive(Debug, Clone)]
pub struct SpannedToken {
    pub token: Token,
    pub span: Span,
}

pub fn tokenize(src: &str) -> Result<Vec<SpannedToken>, Diagnostic> {
    let mut tokens = Vec::new();
    let mut lexer = Token::lexer(src);

    while let Some(res) = lexer.next() {
        let span = lexer.span();
        match res {
            Ok(token) => tokens.push(SpannedToken { token, span }),
            // logos 0.16 returns Result<Token, ()> on bad bytes, map that to an error span
            Err(()) => {
                return Err(Diagnostic::new(
                    format!("ratio + L: unexpected character `{}`", &src[span.clone()]),
                    span,
                    "ts is NOT valid genz-lang syntax, touch grass",
                ));
            }
        }
    }

    Ok(tokens)
}
