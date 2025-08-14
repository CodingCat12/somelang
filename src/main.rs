mod cli;

use anyhow::Result;

use clap::Parser as ClapParser;

use pest::iterators::Pair;

use pest::Parser;
use pest_derive::Parser;

#[derive(Parser)]
#[grammar = "grammar.pest"]
struct MyParser;

#[derive(Debug)]
enum Expression {
    Integer(i32),
    Float(f64),
    String(String),
    Char(char),
    Boolean(bool),
    Struct {
        name: Option<String>,
        fields: Vec<(String, Box<Expression>)>,
    },
    Tuple {
        name: Option<String>,
        elements: Vec<Expression>,
    },
    FunctionCall {
        name: String,
        argument: Box<Expression>,
    },
}

#[derive(Debug)]
enum Statement {
    Expression(Expression),
    Declaration {
        mutable: bool,
        name: String,
        type_annotation: Option<String>,
        value: Expression,
    },
}

#[derive(Debug)]
struct File {
    statements: Vec<Statement>,
}

fn parse_file(file: &str) -> Result<File> {
    fn parse_value(pair: Pair<Rule>) -> Expression {
        match pair.as_rule() {
            Rule::integer => Expression::Integer(pair.as_str().parse().unwrap()),
            Rule::float => Expression::Float(pair.as_str().parse().unwrap()),
            _ => unreachable!(),
        }
    }

    todo!()
}

fn main() -> Result<()> {
    let path = cli::Args::try_parse()?.file;
    let file = std::fs::read(path)?;
    let source = String::from_utf8_lossy(&file);

    Ok(())
}
