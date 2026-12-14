use std::{
    collections::{HashMap, HashSet},
    fmt::Write,
    fs,
};

use anyhow::{Result, bail};
use ariadne::{Color, Fmt as _, Label, Report, ReportKind, Source};
use chumsky::{
    error::{RichPattern, RichReason},
    prelude::*,
};
use clap::Parser as _;
use itertools::Itertools;

#[derive(clap::Parser)]
struct Cli {
    path: String,
}

#[derive(Debug)]
struct Var<'a> {
    index: usize,
    values: &'a str,
}

#[derive(Clone, Debug)]
enum Instruction {
    Comment,
    Var { var: char, values: String },
    Left { var: char },
    Right { var: char },
    Up { var: char },
    Down { var: char },
    Break,
    Clear { var: char },
    Put { var: char, c: char },
    Print { var: char, message: String },
    Loop { instructions: Vec<Instruction> },
    Match { vars: String, arms: Vec<MatchArm> },
}

#[derive(Clone, Debug)]
struct MatchArm {
    patterns: Vec<String>,
    instructions: Vec<Instruction>,
}

fn unescape_char(s: &str) -> char {
    let mut c = s.chars().next().unwrap();
    if c == '\\' {
        c = s.chars().next().unwrap();
    }
    c
}

fn unescape_str(s: &str) -> String {
    let mut result = String::new();
    let mut chars = s.chars();
    while let Some(mut c) = chars.next() {
        if c == '\\' {
            c = chars.next().unwrap();
        }
        result.push(c);
    }
    result
}

fn parser<'a>() -> impl Parser<'a, &'a str, Vec<Instruction>, extra::Err<Rich<'a, char>>> {
    let id = one_of('A'..='Z').padded().map(|c| c);
    let string = regex(r#"([^"\\]|\\.)*"#)
        .delimited_by(just("\""), just("\""))
        .map(unescape_str);
    let r#char = regex(r#"[^'\\]|\\."#)
        .delimited_by(just("'"), just("'"))
        .map(unescape_char);

    recursive(|instructions| {
        let comment = just("#")
            .then_ignore(regex(r#"[^\n]*"#))
            .padded()
            .map(|_| Instruction::Comment);

        let left = text::ascii::keyword("left")
            .ignore_then(id.clone())
            .map(|var| Instruction::Left { var });

        let right = text::ascii::keyword("right")
            .ignore_then(id.clone())
            .map(|var| Instruction::Right { var });

        let up = text::ascii::keyword("up")
            .ignore_then(id.clone())
            .map(|var| Instruction::Up { var });

        let down = text::ascii::keyword("down")
            .ignore_then(id.clone())
            .map(|var| Instruction::Down { var });

        let r#break = text::ascii::keyword("break")
            .ignored()
            .map(|_| Instruction::Break);

        let clear = text::ascii::keyword("clear")
            .ignore_then(id.clone())
            .map(|var| Instruction::Clear { var });

        let put = text::ascii::keyword("put")
            .ignore_then(id.clone())
            .then(r#char.clone().padded())
            .map(|(var, c)| Instruction::Put { var, c });

        let print = text::ascii::keyword("print")
            .ignore_then(id.clone())
            .then(string.clone().padded())
            .map(|(var, message)| Instruction::Print { var, message });

        let var = text::ascii::keyword("var")
            .ignore_then(id.clone())
            .then_ignore(just(':'))
            .then(string.clone().padded())
            .map(|(var, values)| Instruction::Var { var, values });

        let r#loop = text::ascii::keyword("loop")
            .ignore_then(just("{").padded())
            .ignore_then(instructions.clone())
            .then_ignore(just("}").padded())
            .map(|instrs| Instruction::Loop {
                instructions: instrs,
            });

        let match_arm = string
            .clone()
            .separated_by(just("|").padded())
            .collect()
            .then_ignore(just("=>").padded())
            .then_ignore(just("{").padded())
            .then(instructions.clone())
            .then_ignore(just("}").padded())
            .map(|(patterns, instrs)| MatchArm {
                patterns,
                instructions: instrs,
            });

        let r#match = text::ascii::keyword("match")
            .ignore_then(
                id.clone()
                    .repeated()
                    .at_least(1)
                    .collect::<String>()
                    .padded(),
            )
            .then_ignore(just("{").padded())
            .then(match_arm.padded().repeated().collect::<Vec<_>>())
            .then_ignore(just("}").padded())
            .map(|(vars, arms)| Instruction::Match { vars, arms });

        let instruction = var
            .or(left)
            .or(right)
            .or(up)
            .or(down)
            .or(r#break)
            .or(clear)
            .or(put)
            .or(print)
            .then_ignore(just(';'));

        comment
            .or(instruction.padded())
            .or(r#loop.padded())
            .or(r#match.padded())
            .repeated()
            .collect()
    })
}

fn collect_vars<'a>(ast: &'a [Instruction], vars: &mut HashMap<char, Var<'a>>) -> Result<()> {
    for i in ast {
        match i {
            Instruction::Comment => {}
            Instruction::Var { var, values } => {
                if vars.contains_key(var) {
                    bail!("Duplicate variable: {var}");
                }
                let index = vars.len();
                vars.insert(*var, Var { index, values });
            }
            Instruction::Left { .. } => {}
            Instruction::Right { .. } => {}
            Instruction::Up { .. } => {}
            Instruction::Down { .. } => {}
            Instruction::Break => {}
            Instruction::Clear { .. } => {}
            Instruction::Put { .. } => {}
            Instruction::Print { .. } => {}
            Instruction::Loop { instructions } => collect_vars(instructions, vars)?,
            Instruction::Match { arms, .. } => {
                for a in arms {
                    collect_vars(&a.instructions, vars)?;
                }
            }
        }
    }
    Ok(())
}

fn make_ip(ip: &[usize], i: usize) -> String {
    let mut result = "IP".to_string();
    for j in ip {
        result.push_str(&format!("_{j}"));
    }
    result.push_str(&format!("_{i}"));
    result
}

fn move_mask(var: char, dir: char, vars: &HashMap<char, Var<'_>>) -> String {
    let mut result = vec!['S'; vars.len()];
    result[vars[&var].index] = dir;
    result.into_iter().collect()
}

fn write_mask(var: char, c: char, vars: &HashMap<char, Var<'_>>) -> String {
    let mut result = vec!['*'; vars.len()];
    result[vars[&var].index] = c;
    result.into_iter().collect()
}

fn match_mask_matches(prev_mask: &str, mask: &str) -> bool {
    for (a, b) in prev_mask.chars().zip(mask.chars()) {
        if a == '*' {
            continue;
        }
        if a == '!' && b != '_' {
            continue;
        }
        if a != b {
            return false;
        }
    }
    true
}

fn eval<'a>(
    ast: &[Instruction],
    ip: &mut Vec<usize>,
    vars: &HashMap<char, Var<'a>>,
    next_ip: Option<&str>,
    loop_end_ip: &mut Vec<String>,
) -> Result<String> {
    let mut result = String::new();

    let mask = "*".repeat(vars.len());
    let stay_mask = "S".repeat(vars.len());

    let mut i = 0;
    for instr in ast {
        match instr {
            Instruction::Comment => {}
            Instruction::Var { .. } => {}

            Instruction::Left { var } => {
                writeln!(
                    result,
                    "{} {mask} {} {mask} {} # left {var}",
                    make_ip(ip, i),
                    make_ip(ip, i + 1),
                    move_mask(*var, 'L', vars)
                )?;
                i += 1;
            }
            Instruction::Right { var } => {
                writeln!(
                    result,
                    "{} {mask} {} {mask} {} # right {var}",
                    make_ip(ip, i),
                    make_ip(ip, i + 1),
                    move_mask(*var, 'R', vars)
                )?;
                i += 1;
            }
            Instruction::Up { var } => {
                writeln!(
                    result,
                    "{} {mask} {} {mask} {} # up {var}",
                    make_ip(ip, i),
                    make_ip(ip, i + 1),
                    move_mask(*var, 'U', vars)
                )?;
                i += 1;
            }
            Instruction::Down { var } => {
                writeln!(
                    result,
                    "{} {mask} {} {mask} {} # down {var}",
                    make_ip(ip, i),
                    make_ip(ip, i + 1),
                    move_mask(*var, 'D', vars)
                )?;
                i += 1;
            }

            Instruction::Break => {
                if let Some(end_ip) = loop_end_ip.last() {
                    writeln!(
                        result,
                        "{} {mask} {end_ip} {mask} {stay_mask} # break",
                        make_ip(ip, i),
                    )?;
                    i += 1;
                } else {
                    bail!("break can only be used inside a loop");
                }
            }

            Instruction::Clear { var } => {
                writeln!(
                    result,
                    "{} {mask} {} {} {stay_mask} # clear {var}",
                    make_ip(ip, i),
                    make_ip(ip, i + 1),
                    write_mask(*var, '_', vars)
                )?;
                i += 1;
            }

            Instruction::Put { var, c } => {
                writeln!(
                    result,
                    "{} {mask} {} {} {stay_mask} # put {var} {c}",
                    make_ip(ip, i),
                    make_ip(ip, i + 1),
                    write_mask(*var, *c, vars),
                )?;
                i += 1;
            }

            Instruction::Print { var, message } => {
                for c in message.chars() {
                    writeln!(
                        result,
                        "{} {mask} {} {} {} # print {var} {c}",
                        make_ip(ip, i),
                        make_ip(ip, i + 1),
                        write_mask(*var, c, vars),
                        move_mask(*var, 'R', vars),
                    )?;
                    i += 1;
                }
            }

            Instruction::Loop { instructions } => {
                let ipstart = make_ip(ip, i);
                writeln!(
                    result,
                    "{ipstart} {mask} {ipstart}_0 {mask} {stay_mask} # loop"
                )?;
                loop_end_ip.push(make_ip(ip, i + 1));
                ip.push(i);
                write!(
                    result,
                    "{}",
                    eval(instructions, ip, vars, Some(&ipstart), loop_end_ip)?
                )?;
                ip.pop();
                loop_end_ip.pop();
                i += 1;
            }

            Instruction::Match {
                vars: match_vars,
                arms,
            } => {
                let var_indexes = match_vars
                    .chars()
                    .map(|c| vars[&c].index)
                    .collect::<Vec<_>>();

                let var_values = match_vars
                    .chars()
                    .map(|c| vars[&c].values.chars().collect::<Vec<_>>())
                    .collect::<Vec<_>>();

                let mut match_masks = HashSet::new();
                for (j, a) in arms.iter().enumerate() {
                    for pattern in &a.patterns {
                        if pattern.len() != match_vars.len() {
                            bail!(
                                "Invalid pattern length. Expected {} characters. Found {} characters.",
                                match_vars.len(),
                                pattern.len()
                            );
                        }
                        let mut match_mask = vec!['*'; vars.len()];
                        for (k, c) in pattern.chars().enumerate() {
                            match_mask[var_indexes[k]] = c;
                        }
                        let match_mask = String::from_iter(match_mask);
                        if !match_masks.insert(match_mask.clone()) {
                            bail!("Duplicate match pattern: {pattern}");
                        }
                        writeln!(
                            result,
                            "{} {match_mask} {}_{j}_0 {mask} {stay_mask} # match {pattern}",
                            make_ip(ip, i),
                            make_ip(ip, i)
                        )?;
                    }
                }

                let ipend = make_ip(ip, i + 1);

                for prod in var_values.into_iter().multi_cartesian_product() {
                    let mut match_mask = vec!['*'; vars.len()];
                    for (k, c) in prod.iter().enumerate() {
                        match_mask[var_indexes[k]] = *c;
                    }
                    let match_mask = String::from_iter(match_mask);
                    if match_masks
                        .iter()
                        .any(|mm| match_mask_matches(mm, &match_mask))
                    {
                        continue;
                    }
                    writeln!(
                        result,
                        "{} {match_mask} {ipend} {mask} {stay_mask} # match {} (else)",
                        make_ip(ip, i),
                        String::from_iter(prod)
                    )?;
                }

                ip.push(i);
                for (j, a) in arms.iter().enumerate() {
                    ip.push(j);
                    write!(
                        result,
                        "{}",
                        eval(&a.instructions, ip, vars, Some(&ipend), loop_end_ip)?
                    )?;
                    ip.pop();
                }
                ip.pop();

                i += 1;
            }
        }
    }

    if let Some(next_ip) = next_ip {
        writeln!(
            result,
            "{} {mask} {next_ip} {mask} {stay_mask}",
            make_ip(ip, i)
        )?;
    }

    Ok(result)
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    let input = fs::read_to_string(cli.path)?;

    match parser().parse(&input).into_result() {
        Ok(ast) => {
            let mut vars = HashMap::new();
            collect_vars(&ast, &mut vars)?;

            let result = eval(&ast, &mut Vec::new(), &vars, Some("STOP"), &mut Vec::new())?;

            println!("// Generated by gridosc");
            println!(
                "// https://github.com/michel-kraemer/everybody-codes-rust/tree/main/gridos/gridosc"
            );
            println!("HEADS {}", "A".repeat(vars.len()));
            let mask = "*".repeat(vars.len());
            let stay_mask = "S".repeat(vars.len());
            println!("START {mask} IP_0 {mask} {stay_mask}");
            print!("{result}");
        }

        Err(errs) => {
            for e in errs {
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

                    RichReason::Custom(_) => todo!(),
                };

                Report::build(ReportKind::Error, e.span().into_range())
                    .with_message(message)
                    .with_label(
                        Label::new(e.span().into_range()).with_message(match e.reason() {
                            RichReason::Custom(msg) => msg.clone(),
                            _ => format!(
                                "Unexpected {}",
                                e.found()
                                    .map(|c| format!("token {}", c.fg(Color::Red)))
                                    .unwrap_or_else(|| "end of input".to_string())
                            ),
                        }),
                    )
                    .finish()
                    .print(Source::from(&input))
                    .unwrap();
            }
        }
    };

    Ok(())
}
