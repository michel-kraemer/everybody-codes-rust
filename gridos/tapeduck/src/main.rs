use std::{fs, path::PathBuf};

use anyhow::Result;
use ariadne::{Color, Fmt as _, Label, Report, ReportKind, Source};
use chumsky::{
    Parser as _,
    error::{RichPattern, RichReason},
    input::Input,
};
use clap::Parser as _;

use crate::{
    codegen::codegen,
    intermediate::to_intermediate,
    optimize::optimize_intermediate,
    parse::{lexer, parser},
};

mod codegen;
mod intermediate;
mod optimize;
mod parse;

#[derive(clap::Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    path: String,

    #[arg(long, short = 'O', value_name = "LEVEL", value_parser = clap::value_parser!(u16).range(1..=2))]
    optimize: Option<u16>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let path = PathBuf::from(cli.path);
    let input = fs::read_to_string(&path)?;
    let filename = path.file_name().unwrap().to_string_lossy();

    let (tokens, lexer_errors) = lexer().parse(input.as_str()).into_output_errors();

    let (ast, parser_errors) = tokens
        .as_ref()
        .map(|tokens| {
            parser()
                .parse(
                    tokens
                        .as_slice()
                        .map((input.len()..input.len()).into(), |(t, s)| (t, s)),
                )
                .into_output_errors()
        })
        .unwrap_or_default();

    let mut intermediate_errors = Vec::new();
    if lexer_errors.is_empty()
        && parser_errors.is_empty()
        && let Some(ast) = ast
    {
        match to_intermediate(&ast) {
            Ok((mut vars, mut intermediate)) => {
                if let Some(level) = cli.optimize {
                    intermediate = optimize_intermediate(&mut vars, intermediate, level)?;
                }
                let result = codegen(vars, intermediate)?;
                print!("{result}");
            }

            Err(e) => intermediate_errors.push(e),
        }
    };

    let has_errors =
        !lexer_errors.is_empty() || !parser_errors.is_empty() || !intermediate_errors.is_empty();

    lexer_errors
        .into_iter()
        .map(|e| e.map_token(|t| t.to_string()))
        .chain(
            parser_errors
                .into_iter()
                .map(|e| e.map_token(|t| t.to_string())),
        )
        .chain(
            intermediate_errors
                .into_iter()
                .map(|e| e.map_token(|t| t.to_string())),
        )
        .for_each(|e| {
            let message = match e.reason() {
                RichReason::ExpectedFound { expected, found } => format!(
                    "{}, expected {}",
                    if found.is_some() {
                        "unexpected token"
                    } else {
                        "unexpected end of input"
                    },
                    if expected.is_empty() {
                        "somemething else".to_string()
                    } else {
                        expected
                            .iter()
                            .map(|expected| match expected {
                                RichPattern::Token(maybe) => format!("maybe {maybe:?}"),
                                RichPattern::Label(cow) => format!("label {cow}"),
                                RichPattern::Identifier(id) => format!("identifier {id}"),
                                RichPattern::Any => "anything".to_string(),
                                RichPattern::SomethingElse => "something else".to_string(),
                                RichPattern::EndOfInput => "end of input".to_string(),
                                _ => todo!(),
                            })
                            .collect::<Vec<_>>()
                            .join(", ")
                    }
                ),

                RichReason::Custom(msg) => msg.to_owned(),
            };

            Report::build(ReportKind::Error, (&filename, e.span().into_range()))
                .with_message(message)
                .with_label(Label::new((&filename, e.span().into_range())).with_message(
                    match e.reason() {
                        RichReason::Custom(msg) => msg.clone(),
                        _ => format!(
                                "Unexpected {}",
                                e.found()
                                    .map(|c| format!("token {}", c.fg(Color::Red)))
                                    .unwrap_or_else(|| "end of input".to_string())
                            ),
                    },
                ))
                .finish()
                .print((&filename, Source::from(&input)))
                .unwrap();
        });

    if has_errors {
        std::process::exit(1);
    }

    Ok(())
}
