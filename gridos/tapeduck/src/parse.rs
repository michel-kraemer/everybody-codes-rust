use std::{
    cell::Cell,
    fmt::{Display, Formatter},
    rc::Rc,
};

use chumsky::{
    input::{MapExtra, ValueInput},
    prelude::*,
};

pub type Span = SimpleSpan;
pub type Spanned<T> = (T, Span);

#[derive(Default)]
pub struct Context {
    loop_labels: Vec<String>,
}

type Extra<'a> = extra::Full<Rich<'a, Token>, (), Context>;

/// An operator token
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(serde::Serialize))]
pub enum Operator {
    Equals,
    MatchArrow,
    Or,
}

/// A lexer token
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(serde::Serialize))]
pub enum Token {
    Var,
    Left,
    Right,
    Up,
    Down,
    Break,
    Continue,
    Clear,
    Put,
    Print,
    Loop,
    While,
    If,
    Else,
    Match,
    Id(char),
    Str(String),
    Char(char),
    Op(Operator),
    Punct(char),
    Label(String),
    LabelRef(String),
}

impl Display for Token {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Token::Var => write!(f, "var"),
            Token::Left => write!(f, "left"),
            Token::Right => write!(f, "right"),
            Token::Up => write!(f, "up"),
            Token::Down => write!(f, "down"),
            Token::Break => write!(f, "break"),
            Token::Continue => write!(f, "continue"),
            Token::Clear => write!(f, "clear"),
            Token::Put => write!(f, "put"),
            Token::Print => write!(f, "print"),
            Token::Loop => write!(f, "loop"),
            Token::While => write!(f, "while"),
            Token::If => write!(f, "if"),
            Token::Else => write!(f, "else"),
            Token::Match => write!(f, "match"),
            Token::Id(id) => write!(f, "{id}"),
            Token::Str(str) => write!(f, "{str}"),
            Token::Char(c) => write!(f, "{c}"),
            Token::Op(operator) => match operator {
                Operator::Equals => write!(f, "=="),
                Operator::MatchArrow => write!(f, "=>"),
                Operator::Or => write!(f, "|"),
            },
            Token::Punct(p) => write!(f, "{p}"),
            Token::Label(str) => write!(f, "'{str}:"),
            Token::LabelRef(str) => write!(f, "'{str}"),
        }
    }
}

/// An instruction from the Tapeduck language
#[derive(Clone, Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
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
    Break {
        label_ref: String,
    },
    Continue {
        label_ref: String,
    },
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
        label: String,
    },
    While {
        vars: String,
        patterns: Vec<String>,
        instructions: Vec<Spanned<Instruction>>,
        label: String,
    },
    If {
        arms: Vec<IfArm>,
        else_instructions: Vec<Spanned<Instruction>>,
        label: String,
    },
    Match {
        vars: String,
        arms: Vec<MatchArm>,
    },
}

/// An arm of an `if` statement
#[derive(Clone, Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct IfArm {
    /// The variables to compare
    pub vars: String,

    /// The patterns to match against
    pub patterns: Vec<String>,

    /// The instructions to execute if the patterns match
    pub instructions: Vec<Spanned<Instruction>>,
}

/// An arm of a `match` statement
#[derive(Clone, Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct MatchArm {
    /// The patterns to match against
    pub patterns: Vec<String>,

    /// The instructions to execute if the patterns match
    pub instructions: Vec<Spanned<Instruction>>,
}

/// Parse a possibly escaped character in the given string
fn unescape_char(s: &str) -> char {
    let mut i = s.chars();
    let mut c = i.next().unwrap();
    if c == '\\' {
        c = i.next().unwrap();
    }
    c
}

/// Convert escape characters in the given string to actual characters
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

pub fn lexer<'a>() -> impl Parser<'a, &'a str, Vec<Spanned<Token>>, extra::Err<Rich<'a, char>>> {
    let id = one_of('A'..='Z').map(Token::Id);

    let string = regex(r#"([^"\\]|\\.)*"#)
        .delimited_by(just("\""), just("\""))
        .map(unescape_str)
        .map(Token::Str);

    let r#char = regex(r#"[^'\\]|\\."#)
        .delimited_by(just("'"), just("'"))
        .map(unescape_char)
        .map(Token::Char);

    let operator = choice((
        just("==").to(Token::Op(Operator::Equals)),
        just("=>").to(Token::Op(Operator::MatchArrow)),
        just("|").to(Token::Op(Operator::Or)),
    ));

    let punct = one_of("{};:@").map(Token::Punct);

    let label = just("'")
        .ignore_then(text::ascii::ident())
        .then_ignore(just(':').padded())
        .map(|s: &str| s.to_string())
        .map(Token::Label);

    let label_ref = just("'")
        .ignore_then(text::ascii::ident())
        .map(|s: &str| s.to_string())
        .map(Token::LabelRef);

    let keyword = choice((
        text::ascii::keyword("var").to(Token::Var),
        text::ascii::keyword("left").to(Token::Left),
        text::ascii::keyword("right").to(Token::Right),
        text::ascii::keyword("up").to(Token::Up),
        text::ascii::keyword("down").to(Token::Down),
        text::ascii::keyword("break").to(Token::Break),
        text::ascii::keyword("continue").to(Token::Continue),
        text::ascii::keyword("clear").to(Token::Clear),
        text::ascii::keyword("put").to(Token::Put),
        text::ascii::keyword("print").to(Token::Print),
        text::ascii::keyword("loop").to(Token::Loop),
        text::ascii::keyword("while").to(Token::While),
        text::ascii::keyword("if").to(Token::If),
        text::ascii::keyword("else").to(Token::Else),
        text::ascii::keyword("match").to(Token::Match),
    ));

    let token = id
        .or(string)
        .or(r#char)
        .or(operator)
        .or(punct)
        .or(label)
        .or(label_ref)
        .or(keyword);

    let comment = just("#")
        .then(any().and_is(just('\n').not()).repeated())
        .ignored();

    let skip = comment
        .or(text::whitespace().at_least(1).ignored())
        .repeated();

    token
        .map_with(|tok, e| (tok, e.span()))
        .padded_by(skip)
        .padded()
        // if we encounter an error, skip and attempt to lex the next character
        // as a token instead
        .recover_with(skip_then_retry_until(any().ignored(), end()))
        .repeated()
        .collect()
        .padded_by(skip)
}

fn new_label<'a, I>(
    label: Option<String>,
    next_loop_label: &Rc<Cell<u64>>,
    e: &mut MapExtra<'a, '_, I, extra::Full<Rich<'a, Token>, (), Context>>,
) -> Result<Vec<String>, <Extra<'a> as extra::ParserExtra<'a, I>>::Error>
where
    I: ValueInput<'a, Token = Token, Span = Span>,
{
    let new_label = label.unwrap_or_else(|| {
        let l = next_loop_label.get();
        // artificial labels must contain a `$`, because this character cannot
        // be used in user-defined labels
        let r = format!("${l}");
        next_loop_label.set(l + 1);
        r
    });

    if e.ctx().loop_labels.contains(&new_label) {
        return Err(Rich::custom(
            e.span(),
            format!("Duplicate label: '{new_label}"),
        ));
    }

    let mut new_loop_labels = e.ctx().loop_labels.clone();
    new_loop_labels.push(new_label);
    Ok(new_loop_labels)
}

fn check_label<'a, I>(
    label_ref: Option<String>,
    e: &mut MapExtra<'a, '_, I, extra::Full<Rich<'a, Token>, (), Context>>,
    token_name: &str,
) -> Result<String, <Extra<'a> as extra::ParserExtra<'a, I>>::Error>
where
    I: ValueInput<'a, Token = Token, Span = Span>,
{
    Ok(match label_ref {
        Some(lr) => {
            if !e.ctx().loop_labels.contains(&lr) {
                return Err(Rich::custom(
                    e.span(),
                    format!("Label '{lr} does not exist or is not reachable"),
                ));
            }
            lr
        }
        None => match e.ctx().loop_labels.last() {
            Some(last) => last.clone(),
            None => {
                return Err(Rich::custom(
                    e.span(),
                    format!("{token_name} can only be used inside a loop"),
                ));
            }
        },
    })
}

pub fn parser<'a, I>() -> impl Parser<'a, I, Vec<Spanned<Instruction>>, Extra<'a>>
where
    I: ValueInput<'a, Token = Token, Span = Span>,
{
    let next_loop_label: Rc<Cell<u64>> = Rc::new(Cell::new(0));

    let id = select! { Token::Id(v) => v };
    let string = select! { Token::Str(s) => s };
    let char_ = select! { Token::Char(c) => c };
    let label = select! { Token::Label(s) => s };
    let label_ref = select! { Token::LabelRef(s) => s };
    let semicolon = just(Token::Punct(';'));

    let var = just(Token::Var)
        .ignore_then(id)
        .then_ignore(just(Token::Punct(':')))
        .then(string)
        .then(just(Token::Punct('@')).ignore_then(id).or_not())
        .map_with(|((var, values), start_at), e| {
            (
                Instruction::Var {
                    var,
                    values,
                    start_at: start_at.unwrap_or('A'),
                },
                e.span(),
            )
        });

    let left = just(Token::Left)
        .ignore_then(id.repeated().at_least(1).collect::<String>())
        .map_with(|vars, e| (Instruction::Left { vars }, e.span()));

    let right = just(Token::Right)
        .ignore_then(id.repeated().at_least(1).collect::<String>())
        .map_with(|vars, e| (Instruction::Right { vars }, e.span()));

    let up = just(Token::Up)
        .ignore_then(id.repeated().at_least(1).collect::<String>())
        .map_with(|vars, e| (Instruction::Up { vars }, e.span()));

    let down = just(Token::Down)
        .ignore_then(id.repeated().at_least(1).collect::<String>())
        .map_with(|vars, e| (Instruction::Down { vars }, e.span()));

    let break_ = just(Token::Break)
        .ignored()
        .then(label_ref.or_not())
        .try_map_with(|(_, label_ref), e| {
            let label_ref = check_label(label_ref, e, "break")?;
            Ok((Instruction::Break { label_ref }, e.span()))
        });

    let continue_ = just(Token::Continue)
        .ignored()
        .then(label_ref.or_not())
        .try_map_with(|(_, label_ref), e| {
            let label_ref = check_label(label_ref, e, "continue")?;
            Ok((Instruction::Continue { label_ref }, e.span()))
        });

    let clear = just(Token::Clear)
        .ignore_then(id)
        .map_with(|var, e| (Instruction::Clear { var }, e.span()));

    let put = just(Token::Put)
        .ignore_then(id)
        .then(char_.validate(|c, e, emitter| {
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
        .map_with(|(var, c), e| (Instruction::Put { var, c }, e.span()));

    let print = just(Token::Print)
        .ignore_then(id)
        .then(string.validate(|s, e, emitter| {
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
        .map_with(|(var, message), e| (Instruction::Print { var, message }, e.span()));

    let top_level_instruction = recursive(|instruction| {
        let plain_instruction =
            choice((left, right, up, down, break_, continue_, clear, put, print))
                .then_ignore(semicolon.clone());

        let block = instruction
            .or(var
                .clone()
                .then_ignore(semicolon.clone())
                .validate(|v, e, emitter| {
                    emitter.emit(Rich::custom(
                        e.span(),
                        "Variable declarations are only allowed at top level",
                    ));
                    v
                }))
            .repeated()
            .collect();

        let loop_next_loop_label = Rc::clone(&next_loop_label);
        let loop_ = label
            .or_not()
            .try_map_with(move |label, e| new_label(label, &loop_next_loop_label, e))
            .then_ignore(just(Token::Loop))
            .then_ignore(just(Token::Punct('{')))
            .then_with_ctx(map_ctx(
                |loop_labels: &Vec<String>| Context {
                    loop_labels: loop_labels.clone(),
                },
                block.clone(),
            ))
            .then_ignore(just(Token::Punct('}')))
            .map_with(|(mut loop_labels, instrs), e| {
                (
                    Instruction::Loop {
                        instructions: instrs,
                        label: loop_labels.pop().unwrap(),
                    },
                    e.span(),
                )
            });

        let patterns = string.separated_by(just(Token::Op(Operator::Or))).collect();

        let while_next_loop_label = Rc::clone(&next_loop_label);
        let while_ = label
            .or_not()
            .try_map_with(move |label, e| new_label(label, &while_next_loop_label, e))
            .then_ignore(just(Token::While))
            .then(id.repeated().at_least(1).collect::<String>())
            .then_ignore(just(Token::Op(Operator::Equals)))
            .then(patterns.clone())
            .then_ignore(just(Token::Punct('{')))
            .then_with_ctx(map_ctx(
                |((loop_labels, _), _): &((Vec<String>, String), Vec<String>)| Context {
                    loop_labels: loop_labels.clone(),
                },
                block.clone(),
            ))
            .then_ignore(just(Token::Punct('}')))
            .map_with(|(((mut loop_labels, vars), patterns), instrs), e| {
                (
                    Instruction::While {
                        vars,
                        patterns,
                        instructions: instrs,
                        label: loop_labels.pop().unwrap(),
                    },
                    e.span(),
                )
            });

        let if_next_loop_label = Rc::clone(&next_loop_label);
        let if_ = just(Token::If)
            .ignore_then(id.repeated().at_least(1).collect::<String>())
            .then_ignore(just(Token::Op(Operator::Equals)))
            .then(patterns.clone())
            .then_ignore(just(Token::Punct('{')))
            .then(block.clone())
            .then_ignore(just(Token::Punct('}')))
            .map(|((vars, patterns), instrs)| IfArm {
                vars,
                patterns,
                instructions: instrs,
            })
            .separated_by(just(Token::Else))
            .at_least(1)
            .collect::<Vec<_>>()
            .then(
                just(Token::Else)
                    .ignore_then(just(Token::Punct('{')))
                    .ignore_then(block.clone())
                    .then_ignore(just(Token::Punct('}')))
                    .or_not(),
            )
            .try_map_with(move |(arms, else_instructions), e| {
                let l = if_next_loop_label.get();
                // artificial labels must contain a `$`, because this character
                // cannot be used in user-defined labels
                let label = format!("${l}");
                if_next_loop_label.set(l + 1);
                Ok((
                    Instruction::If {
                        arms,
                        else_instructions: else_instructions.unwrap_or_default(),
                        label,
                    },
                    e.span(),
                ))
            });

        let match_arm = patterns
            .then_ignore(just(Token::Op(Operator::MatchArrow)))
            .then(
                just(Token::Punct('{'))
                    .ignore_then(block)
                    .then_ignore(just(Token::Punct('}'))),
            )
            .map(|(patterns, instrs)| MatchArm {
                patterns,
                instructions: instrs,
            });

        let match_ = just(Token::Match)
            .ignore_then(id.repeated().at_least(1).collect::<String>())
            .then_ignore(just(Token::Punct('{')))
            .then(match_arm.repeated().collect::<Vec<_>>())
            .then_ignore(just(Token::Punct('}')))
            .map_with(|(vars, arms), e| (Instruction::Match { vars, arms }, e.span()));

        choice((plain_instruction, loop_, while_, if_, match_))
    });

    choice((var.then_ignore(semicolon), top_level_instruction))
        .repeated()
        .collect()
}

#[cfg(test)]
pub mod tests {
    use chumsky::{Parser as _, error::Rich, input::Input};
    use insta::assert_yaml_snapshot;

    use super::{Instruction, Span, Token, lexer, parser};

    #[test]
    fn lexer_empty() {
        let tokens = lexer().parse("").unwrap();
        assert_eq!(tokens, Vec::new());

        let tokens = lexer().parse("\n\n  \n").unwrap();
        assert_eq!(tokens, Vec::new());
    }

    #[test]
    fn lexer_comment() {
        let src = "# this is a comment";
        let tokens = lexer().parse(src).unwrap();
        assert_eq!(tokens, Vec::new());

        let src = "# this is\n# a comment\n\n  \n";
        let tokens = lexer().parse(src).unwrap();
        assert_eq!(tokens, Vec::new());
    }

    #[test]
    fn lexer_id() {
        let src = "A";
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_string() {
        let src = r#""hello world""#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_string_escape() {
        let src = r#""hello \"world\"""#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_string_with_comment() {
        let src = r#""hello world" # this comment will be ignored\n"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_char() {
        let src = "'!'";
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_char_escape() {
        let src = r#"'\''"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_operator() {
        let src = "== =>";
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_punct() {
        let src = "{};:@";
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_label() {
        let src = "'my_label:";
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_label_with_space() {
        let src = "'my_label  :";
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_label_ref() {
        let src = "'my_label";
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_invalid_keyword() {
        let src = "vara";
        assert!(lexer().parse(src).has_errors());
    }

    #[test]
    fn lexer_var() {
        let src = r#"var A: "!_";"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_var_with_location() {
        let src = r#"var A: "!_" @ B;"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_var_with_location_no_whitespace() {
        let src = r#"var A:"!_"@B;"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_move() {
        let src = "left A; right B; up C; down D;";
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_loop() {
        let src = "loop{break;}";
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_if() {
        let src = r#"if A == "!" { put A '+'; }"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_if_multiple_vars() {
        let src = r#"if AB == "!_" { put A '+'; }"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_if_or() {
        let src = r#"if A == "!" | "_" | "*" { put A '+'; }"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_else() {
        let src = r#"if A == "!" { put A '+'; } else { put A '.'; }"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_loop_if_continue() {
        let src = r#"loop{ if A == "_" { continue; } down A; break;}"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_loop_write() {
        let src = r#"put A '_'; clear A; print A "_";"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_while() {
        let src = r#"while A == "_" { down A; }"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_while_multiple_vars() {
        let src = r#"while AB == "_!" { down A; }"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    #[test]
    fn lexer_match() {
        let src = r#"match A { "_" => { put A '+'; } "+" => { put A '_'; }}"#;
        let tokens = lexer().parse(src).unwrap();
        assert_yaml_snapshot!(tokens);
    }

    /// Quickly parse a Tapeduck program to an AST
    pub fn parse_str(src: &str) -> Result<Vec<(Instruction, Span)>, Vec<Rich<'_, Token>>> {
        let tokens = lexer().parse(src).unwrap();
        parser()
            .parse(
                tokens
                    .as_slice()
                    .map((src.len()..src.len()).into(), |(t, s)| (t, s)),
            )
            .into_result()
            .map_err(|errs| errs.into_iter().map(|e| e.into_owned()).collect())
    }

    #[test]
    fn parser_instructions() {
        let src = r#"var A: "+_"; left A; right A; up A; down A; clear A; put A '_'; print A "+";"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_instructions_multiple() {
        let src = r#"var A: "+_"; var B: "+_"; left AB; right AB; up AB; down AB;"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_loop() {
        let src = r#"var A: "+_"; loop { put A '_'; break; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_loop_with_label() {
        let src = r#"var A: "+_"; 'my_label: loop { put A '_'; break 'my_label; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_loop_multiple_same_label() {
        let src = r#"'l: loop { break 'l; } 'l: loop { break 'l; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_while() {
        let src = r#"var A: "+_"; while A == "+" { clear A; up A; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_while_multiple_patterns() {
        let src = r#"var A: "+_@"; while A == "+" | "@" { clear A; up A; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_while_with_label() {
        let src =
            r#"var A: "+_"; 'my_label: while A == "+" { clear A; up A; continue 'my_label; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_if() {
        let src = r#"var A: "+_@"; if A == "+" | "@" { clear A; up A; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_if_else() {
        let src = r#"var A: "+."; if A == "!" { put A '+'; } else { put A '.'; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_if_else_if() {
        let src = r#"var A: "+."; var B: "+."; if A == "!" { put A '+'; }
        else if B == "!" { put B '+'; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_if_else_if_twice() {
        let src = r#"var A: "+."; var B: "+."; var C: "+.";
        if A == "!" { put A '+'; } else if B == "!" { put B '+'; }
        else if C == "!" { put C '+'; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_if_else_else() {
        let src = r#"var A: "+."; var B: "+."; var C: "+.";
        if A == "!" { put A '+'; } else if B == "!" { put B '+'; }
        else { put C '+'; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_if_else_if_twice_else() {
        let src = r#"var A: "+."; var B: "+."; var C: "+."; var D: "+.";
        if A == "!" { put A '+'; } else if B == "!" { put B '+'; }
        else if C == "!" { put C '+'; } else { put D '+'; }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn parser_match() {
        let src = r#"var A: "+_@"; match A { "+" | "@" => { clear A; up A; } }"#;
        let instructions = parse_str(src).unwrap();
        assert_yaml_snapshot!(instructions);
    }

    #[test]
    fn nested_var_decl() {
        let src = r#"loop { var A: "+_@"; }"#;
        let Err(e) = parse_str(src) else {
            panic!("error expected")
        };
        assert_eq!(e.len(), 1);
        assert_eq!(
            e[0].to_string(),
            "Variable declarations are only allowed at top level"
        );
    }

    #[test]
    fn space_in_put() {
        let src = r#"put A ' ';"#;
        let Err(e) = parse_str(src) else {
            panic!("error expected")
        };
        assert_eq!(e.len(), 1);
        assert_eq!(
            e[0].to_string(),
            "Space characters cannot be put. Use '_' instead."
        );
    }

    #[test]
    fn wildcard_in_put() {
        for src in [r#"put A '!';"#, r#"put A '*';"#] {
            let Err(e) = parse_str(src) else {
                panic!("error expected")
            };
            assert_eq!(e.len(), 1);
            assert_eq!(
                e[0].to_string(),
                "Wildcard characters ('*' or '!') cannot be put."
            );
        }
    }

    #[test]
    fn space_in_print() {
        let src = r#"print A " ";"#;
        let Err(e) = parse_str(src) else {
            panic!("error expected")
        };
        assert_eq!(e.len(), 1);
        assert_eq!(
            e[0].to_string(),
            "Space characters cannot be printed. Use '_' instead."
        );
    }

    #[test]
    fn wildcard_in_print() {
        for src in [r#"print A "!";"#, r#"print A "*";"#] {
            let Err(e) = parse_str(src) else {
                panic!("error expected")
            };
            assert_eq!(e.len(), 1);
            assert_eq!(
                e[0].to_string(),
                "Wildcard characters ('*' or '!') cannot be printed."
            );
        }
    }

    #[test]
    fn duplicate_label() {
        let Err(e) = parse_str("'m: loop { 'm: loop { break 'm; } }") else {
            panic!("error expected")
        };
        assert_eq!(e[0].to_string(), "Duplicate label: 'm");
    }

    #[test]
    fn toplevel_break_continue() {
        let Err(e) = parse_str("break;") else {
            panic!("error expected")
        };
        assert_eq!(e[0].to_string(), "break can only be used inside a loop");

        let Err(e) = parse_str("continue;") else {
            panic!("error expected")
        };
        assert_eq!(e[0].to_string(), "continue can only be used inside a loop");

        let Err(e) = parse_str(r#"var A: "P_"; if A == "_" { continue; }"#) else {
            panic!("error expected")
        };
        assert_eq!(e[0].to_string(), "continue can only be used inside a loop");
    }

    #[test]
    fn unknown_label() {
        let Err(e) = parse_str("loop { break 'm; }") else {
            panic!("error expected")
        };
        assert_eq!(
            e[0].to_string(),
            "Label 'm does not exist or is not reachable"
        );

        let Err(e) = parse_str("'m: loop { break; } loop { break 'm; }") else {
            panic!("error expected")
        };
        assert_eq!(
            e[0].to_string(),
            "Label 'm does not exist or is not reachable"
        );
    }
}
