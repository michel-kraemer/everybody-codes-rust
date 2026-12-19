use chumsky::prelude::*;

#[derive(Clone, Debug)]
pub struct Var {
    pub index: usize,
    pub values: String,
    pub start_at: char,
}

#[derive(Clone, Debug)]
pub enum Instruction {
    Var {
        var: char,
        values: String,
        start_at: char,
    },
    Left {
        vars: String,
    },
    Right {
        vars: String,
    },
    Up {
        vars: String,
    },
    Down {
        vars: String,
    },
    Break,
    Continue,
    Clear {
        var: char,
    },
    Put {
        var: char,
        c: char,
    },
    Print {
        var: char,
        message: String,
    },
    Loop {
        instructions: Vec<Spanned<Instruction>>,
    },
    While {
        vars: String,
        patterns: Vec<String>,
        instructions: Vec<Spanned<Instruction>>,
    },
    If {
        vars: String,
        patterns: Vec<String>,
        instructions: Vec<Spanned<Instruction>>,
    },
    Match {
        vars: String,
        arms: Vec<MatchArm>,
    },
}

#[derive(Clone, Debug)]
pub struct MatchArm {
    pub patterns: Vec<String>,
    pub instructions: Vec<Spanned<Instruction>>,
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

pub fn parser<'a>()
-> impl Parser<'a, &'a str, Vec<Spanned<Instruction>>, extra::Err<Rich<'a, char>>> {
    let id = one_of('A'..='Z').padded().map(|c| c);
    let string = regex(r#"([^"\\]|\\.)*"#)
        .delimited_by(just("\""), just("\""))
        .map(unescape_str);
    let r#char = regex(r#"[^'\\]|\\."#)
        .delimited_by(just("'"), just("'"))
        .map(unescape_char);

    let comment = just("#").then_ignore(regex(r#"[^\n]*"#)).padded();

    let var = text::ascii::keyword("var")
        .ignore_then(id.clone())
        .then_ignore(just(':'))
        .then(string.clone().padded())
        .then(just("@").ignore_then(id.clone()).or_not())
        .then_ignore(just(';'))
        .map(|((var, values), start_at)| Instruction::Var {
            var,
            values,
            start_at: start_at.unwrap_or('A'),
        });

    let top_level_instruction = recursive(|instruction| {
        let block = instruction
            .or(var.clone().validate(|v, e, emitter| {
                emitter.emit(Rich::custom(
                    e.span(),
                    "Variable declarations are only allowed at top level",
                ));
                v
            }))
            .spanned()
            .repeated()
            .collect();

        let left = text::ascii::keyword("left")
            .ignore_then(
                id.clone()
                    .repeated()
                    .at_least(1)
                    .collect::<String>()
                    .padded(),
            )
            .map(|vars| Instruction::Left { vars });

        let right = text::ascii::keyword("right")
            .ignore_then(
                id.clone()
                    .repeated()
                    .at_least(1)
                    .collect::<String>()
                    .padded(),
            )
            .map(|vars| Instruction::Right { vars });

        let up = text::ascii::keyword("up")
            .ignore_then(
                id.clone()
                    .repeated()
                    .at_least(1)
                    .collect::<String>()
                    .padded(),
            )
            .map(|vars| Instruction::Up { vars });

        let down = text::ascii::keyword("down")
            .ignore_then(
                id.clone()
                    .repeated()
                    .at_least(1)
                    .collect::<String>()
                    .padded(),
            )
            .map(|vars| Instruction::Down { vars });

        let r#break = text::ascii::keyword("break")
            .ignored()
            .map(|_| Instruction::Break);

        let r#continue = text::ascii::keyword("continue")
            .ignored()
            .map(|_| Instruction::Continue);

        let clear = text::ascii::keyword("clear")
            .ignore_then(id.clone())
            .map(|var| Instruction::Clear { var });

        let put = text::ascii::keyword("put")
            .ignore_then(id.clone())
            .then(r#char.clone().padded().validate(|c, e, emitter| {
                if c.is_whitespace() {
                    emitter.emit(Rich::custom(
                        e.span(),
                        "Space characters cannot be put. Use '_' instead.",
                    ));
                }
                if c == '*' || c == '!' {
                    emitter.emit(Rich::custom(
                        e.span(),
                        "Wildcard characters ('*' or '!') cannot be put.",
                    ));
                }
                c
            }))
            .map(|(var, c)| Instruction::Put { var, c });

        let print = text::ascii::keyword("print")
            .ignore_then(id.clone())
            .then(string.clone().padded().validate(|s, e, emitter| {
                if s.chars().any(|c| c.is_whitespace()) {
                    emitter.emit(Rich::custom(
                        e.span(),
                        "Space characters cannot be printed. Use '_' instead.",
                    ));
                }
                if s.contains('*') || s.contains('!') {
                    emitter.emit(Rich::custom(
                        e.span(),
                        "Wildcard characters ('*' or '!') cannot be printed.",
                    ));
                }
                s
            }))
            .map(|(var, message)| Instruction::Print { var, message });

        let r#loop = text::ascii::keyword("loop")
            .ignore_then(just("{").padded())
            .ignore_then(block.clone())
            .then_ignore(just("}").padded())
            .map(|instrs| Instruction::Loop {
                instructions: instrs,
            });

        let patterns = string.clone().separated_by(just("|").padded()).collect();

        let r#while = text::ascii::keyword("while")
            .ignore_then(
                id.clone()
                    .repeated()
                    .at_least(1)
                    .collect::<String>()
                    .padded(),
            )
            .then_ignore(just("==").padded())
            .then(patterns.clone())
            .padded()
            .then_ignore(just("{").padded())
            .then(block.clone())
            .then_ignore(just("}").padded())
            .map(|((vars, patterns), instrs)| Instruction::While {
                vars,
                patterns,
                instructions: instrs,
            });

        let r#if = text::ascii::keyword("if")
            .ignore_then(
                id.clone()
                    .repeated()
                    .at_least(1)
                    .collect::<String>()
                    .padded(),
            )
            .then_ignore(just("==").padded())
            .then(patterns.clone())
            .padded()
            .then_ignore(just("{").padded())
            .then(block.clone())
            .then_ignore(just("}").padded())
            .map(|((vars, patterns), instrs)| Instruction::If {
                vars,
                patterns,
                instructions: instrs,
            });

        let match_arm = patterns
            .then_ignore(just("=>").padded())
            .then(
                just("{")
                    .padded()
                    .ignore_then(block.clone())
                    .then_ignore(just("}").padded()),
            )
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
            .then(
                match_arm
                    .padded()
                    .padded_by(comment.clone().repeated())
                    .repeated()
                    .collect::<Vec<_>>(),
            )
            .then_ignore(just("}").padded())
            .map(|(vars, arms)| Instruction::Match { vars, arms });

        let plain_instruction = left
            .or(right)
            .or(up)
            .or(down)
            .or(r#break)
            .or(r#continue)
            .or(clear)
            .or(put)
            .or(print)
            .then_ignore(just(';'));

        plain_instruction
            .padded()
            .or(r#loop.padded())
            .or(r#while.padded())
            .or(r#if.padded())
            .or(r#match.padded())
            .padded_by(comment.clone().repeated())
    });

    var.spanned()
        .padded()
        .padded_by(comment.repeated())
        .or(top_level_instruction.spanned())
        .repeated()
        .collect()
}
