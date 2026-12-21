use chumsky::error::Rich;
use itertools::Itertools as _;
use std::collections::{HashMap, HashSet};

use crate::parse::{Instruction, MatchArm, Spanned};

/// A variable declaration
#[derive(Clone, Debug)]
pub struct Var {
    pub index: usize,
    pub values: String,
    pub start_at: char,
}

#[derive(Clone, PartialEq, Eq)]
pub struct Statement {
    pub state: String,
    pub read: Option<String>,
    pub next_state: String,
    pub write: Option<String>,
    pub r#move: Option<String>,
    pub comment: String,
}

type Result<R> = std::result::Result<R, Rich<'static, char>>;

fn check(ast: &[Spanned<Instruction>], vars: &mut HashMap<char, Var>) -> Result<()> {
    for i in ast {
        match &i.0 {
            Instruction::Var {
                var,
                values,
                start_at,
            } => {
                if vars.contains_key(var) {
                    return Err(Rich::custom(i.1, format!("Duplicate variable: {var}")));
                }
                let index = vars.len();
                vars.insert(
                    *var,
                    Var {
                        index,
                        values: values.to_owned(),
                        start_at: *start_at,
                    },
                );
            }

            Instruction::Left { vars: instr_vars }
            | Instruction::Right { vars: instr_vars }
            | Instruction::Up { vars: instr_vars }
            | Instruction::Down { vars: instr_vars } => {
                for v in instr_vars.chars() {
                    if !vars.contains_key(&v) {
                        return Err(Rich::custom(i.1, format!("Unknown variable: {v}")));
                    }
                }
            }

            Instruction::Break => {}
            Instruction::Continue => {}

            Instruction::Clear { var }
            | Instruction::Put { var, .. }
            | Instruction::Print { var, .. } => {
                if !vars.contains_key(var) {
                    return Err(Rich::custom(i.1, format!("Unknown variable: {var}")));
                }
            }

            Instruction::Loop { instructions }
            | Instruction::While { instructions, .. }
            | Instruction::If { instructions, .. } => check(instructions, vars)?,

            Instruction::Match { arms, .. } => {
                for a in arms {
                    check(&a.instructions, vars)?;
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

fn move_mask(move_vars: &str, dir: char, vars: &HashMap<char, Var>) -> String {
    let mut result = vec!['S'; vars.len()];
    for v in move_vars.chars() {
        result[vars[&v].index] = dir;
    }
    result.into_iter().collect()
}

fn write_mask(var: char, c: char, vars: &HashMap<char, Var>) -> String {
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

fn eval(
    ast: &[Spanned<Instruction>],
    ip: &mut Vec<usize>,
    vars: &HashMap<char, Var>,
    next_ip: Option<String>,
    loop_start_ip: &mut Vec<String>,
    loop_end_ip: &mut Vec<String>,
) -> Result<Vec<Statement>> {
    let mut result = Vec::new();

    let mut i = 0;
    for instr in ast {
        match &instr.0 {
            Instruction::Var { .. } => {}

            Instruction::Left { vars: move_vars } => {
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state: make_ip(ip, i + 1),
                    write: None,
                    r#move: Some(move_mask(move_vars, 'L', vars)),
                    comment: format!("left {move_vars}"),
                });
                i += 1;
            }

            Instruction::Right { vars: move_vars } => {
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state: make_ip(ip, i + 1),
                    write: None,
                    r#move: Some(move_mask(move_vars, 'R', vars)),
                    comment: format!("right {move_vars}"),
                });
                i += 1;
            }

            Instruction::Up { vars: move_vars } => {
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state: make_ip(ip, i + 1),
                    write: None,
                    r#move: Some(move_mask(move_vars, 'U', vars)),
                    comment: format!("up {move_vars}"),
                });
                i += 1;
            }

            Instruction::Down { vars: move_vars } => {
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state: make_ip(ip, i + 1),
                    write: None,
                    r#move: Some(move_mask(move_vars, 'D', vars)),
                    comment: format!("down {move_vars}"),
                });
                i += 1;
            }

            Instruction::Break => {
                if let Some(end_ip) = loop_end_ip.last() {
                    result.push(Statement {
                        state: make_ip(ip, i),
                        read: None,
                        next_state: end_ip.clone(),
                        write: None,
                        r#move: None,
                        comment: "break".to_string(),
                    });
                    i += 1;
                } else {
                    return Err(Rich::custom(
                        instr.1,
                        "break can only be used inside a loop",
                    ));
                }
            }

            Instruction::Continue => {
                if let Some(start_ip) = loop_start_ip.last() {
                    result.push(Statement {
                        state: make_ip(ip, i),
                        read: None,
                        next_state: start_ip.clone(),
                        write: None,
                        r#move: None,
                        comment: "continue".to_string(),
                    });
                    i += 1;
                } else {
                    return Err(Rich::custom(
                        instr.1,
                        "continue can only be used inside a loop",
                    ));
                }
            }

            Instruction::Clear { var } => {
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state: make_ip(ip, i + 1),
                    write: Some(write_mask(*var, '_', vars)),
                    r#move: None,
                    comment: format!("clear {var}"),
                });
                i += 1;
            }

            Instruction::Put { var, c } => {
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state: make_ip(ip, i + 1),
                    write: Some(write_mask(*var, *c, vars)),
                    r#move: None,
                    comment: format!("put {var} '{c}'"),
                });
                i += 1;
            }

            Instruction::Print { var, message } => {
                for c in message.chars() {
                    result.push(Statement {
                        state: make_ip(ip, i),
                        read: None,
                        next_state: make_ip(ip, i + 1),
                        write: Some(write_mask(*var, c, vars)),
                        r#move: Some(move_mask(&var.to_string(), 'R', vars)),
                        comment: format!("print {var} \"{c}\""),
                    });
                    i += 1;
                }
            }

            Instruction::Loop { instructions } => {
                let ipstart = make_ip(ip, i);
                result.push(Statement {
                    state: ipstart.clone(),
                    read: None,
                    next_state: format!("{ipstart}_0"),
                    write: None,
                    r#move: None,
                    comment: "loop".to_string(),
                });
                loop_start_ip.push(ipstart.clone());
                loop_end_ip.push(make_ip(ip, i + 1));
                ip.push(i);
                result.extend(eval(
                    instructions,
                    ip,
                    vars,
                    Some(ipstart),
                    loop_start_ip,
                    loop_end_ip,
                )?);
                ip.pop();
                loop_start_ip.pop();
                loop_end_ip.pop();
                i += 1;
            }

            Instruction::While {
                vars: match_vars,
                patterns,
                instructions,
            } => {
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state: format!("{}_0", make_ip(ip, i)),
                    write: None,
                    r#move: None,
                    comment: "while".to_string(),
                });

                let ipend = make_ip(ip, i + 1);

                ip.push(i);

                let mut body = instructions.clone();
                body.push((Instruction::Continue, instr.1));

                result.extend(eval(
                    &[(
                        Instruction::Loop {
                            instructions: vec![
                                (
                                    Instruction::If {
                                        vars: match_vars.clone(),
                                        patterns: patterns.clone(),
                                        instructions: body,
                                    },
                                    instr.1,
                                ),
                                (Instruction::Break, instr.1),
                            ],
                        },
                        instr.1,
                    )],
                    ip,
                    vars,
                    Some(ipend),
                    loop_start_ip,
                    loop_end_ip,
                )?);

                ip.pop();

                i += 1;
            }

            Instruction::If {
                vars: match_vars,
                patterns,
                instructions,
            } => {
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state: format!("{}_0", make_ip(ip, i)),
                    write: None,
                    r#move: None,
                    comment: "if".to_string(),
                });

                let ipend = make_ip(ip, i + 1);

                ip.push(i);
                result.extend(eval(
                    &[(
                        Instruction::Match {
                            vars: match_vars.to_owned(),
                            arms: vec![MatchArm {
                                patterns: patterns.clone(),
                                instructions: instructions.clone(),
                            }],
                        },
                        instr.1,
                    )],
                    ip,
                    vars,
                    Some(ipend),
                    loop_start_ip,
                    loop_end_ip,
                )?);
                ip.pop();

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

                let mut var_values = match_vars
                    .chars()
                    .map(|c| vars[&c].values.chars().collect::<Vec<_>>())
                    .collect::<Vec<_>>();

                let mut match_masks = HashSet::new();
                let mut used_values: Vec<HashSet<char>> = vec![HashSet::new(); var_values.len()];
                for (j, a) in arms.iter().enumerate() {
                    for pattern in &a.patterns {
                        if pattern.len() != match_vars.len() {
                            return Err(Rich::custom(
                                instr.1,
                                format!(
                                    "Invalid pattern length. Expected {} characters. Found {} characters.",
                                    match_vars.len(),
                                    pattern.len()
                                ),
                            ));
                        }
                        let mut match_mask = vec!['*'; vars.len()];
                        for (k, c) in pattern.chars().enumerate() {
                            match_mask[var_indexes[k]] = c;
                            used_values[k].insert(c);
                        }
                        let match_mask = String::from_iter(match_mask);
                        if !match_masks.insert(match_mask.clone()) {
                            return Err(Rich::custom(
                                instr.1,
                                format!("Duplicate match pattern: {pattern}"),
                            ));
                        }
                        result.push(Statement {
                            state: make_ip(ip, i),
                            read: Some(match_mask),
                            next_state: format!("{}_{j}_0", make_ip(ip, i)),
                            write: None,
                            r#move: None,
                            comment: format!("match {pattern}"),
                        });
                    }
                }

                let ipend = make_ip(ip, i + 1);

                // simplify var_values
                for (uv, vv) in used_values.iter().zip(var_values.iter_mut()) {
                    if uv.len() == 1 {
                        if uv.contains(&'_') {
                            vv.clear();
                            vv.push('!');
                        } else if uv.contains(&'!') {
                            vv.clear();
                            vv.push('_');
                        }
                    }
                }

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
                    result.push(Statement {
                        state: make_ip(ip, i),
                        read: Some(match_mask),
                        next_state: ipend.clone(),
                        write: None,
                        r#move: None,
                        comment: format!("match \"{}\" (else)", String::from_iter(prod)),
                    });
                }

                ip.push(i);
                for (j, a) in arms.iter().enumerate() {
                    ip.push(j);
                    result.extend(eval(
                        &a.instructions,
                        ip,
                        vars,
                        Some(ipend.clone()),
                        loop_start_ip,
                        loop_end_ip,
                    )?);
                    ip.pop();
                }
                ip.pop();

                i += 1;
            }
        }
    }

    if let Some(next_ip) = next_ip {
        result.push(Statement {
            state: make_ip(ip, i),
            read: None,
            next_state: next_ip,
            write: None,
            r#move: None,
            comment: "next ip".to_string(),
        });
    }

    Ok(result)
}

pub fn to_intermediate(
    ast: &[Spanned<Instruction>],
) -> Result<(HashMap<char, Var>, Vec<Statement>)> {
    let mut vars = HashMap::new();
    check(ast, &mut vars)?;

    let mut statements = Vec::new();
    statements.push(Statement {
        state: "START".to_string(),
        read: None,
        next_state: "IP_0".to_string(),
        write: None,
        r#move: None,
        comment: "start".to_string(),
    });
    statements.extend(eval(
        ast,
        &mut Vec::new(),
        &vars,
        Some("STOP".to_string()),
        &mut Vec::new(),
        &mut Vec::new(),
    )?);

    Ok((vars, statements))
}
