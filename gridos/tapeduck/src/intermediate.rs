use chumsky::error::Rich;
use itertools::Itertools as _;
use std::collections::{HashMap, HashSet};

use crate::parse::{IfArm, Instruction, MatchArm, Spanned};

/// A variable declaration
#[derive(Clone, Debug)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Var {
    pub index: usize,
    pub values: String,
    pub start_at: char,
}

/// A GridOS statement
#[derive(Clone, PartialEq, Eq)]
#[cfg_attr(test, derive(serde::Serialize))]
pub struct Statement {
    /// The name of the current state
    pub state: String,

    /// The READ pattern
    pub read: Option<String>,

    /// The name of the state to transition to
    pub next_state: String,

    /// The WRITE pattern
    pub write: Option<String>,

    /// The MOVE pattern
    pub r#move: Option<String>,

    /// A comment, typically specifying the original Tapeduck instruction
    pub comment: String,
}

type Result<R> = std::result::Result<R, Rich<'static, char>>;

/// Check the given AST for semantic errors and collect all variables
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

            Instruction::Break { .. } | Instruction::Continue { .. } => {}

            Instruction::Clear { var }
            | Instruction::Put { var, .. }
            | Instruction::Print { var, .. } => {
                if !vars.contains_key(var) {
                    return Err(Rich::custom(i.1, format!("Unknown variable: {var}")));
                }
            }

            Instruction::Loop { instructions, .. } => {
                check(instructions, vars)?;
            }

            Instruction::While {
                vars: instr_vars,
                instructions,
                ..
            } => {
                for var in instr_vars.chars() {
                    if !vars.contains_key(&var) {
                        return Err(Rich::custom(i.1, format!("Unknown variable: {var}")));
                    }
                }
                check(instructions, vars)?;
            }

            Instruction::If {
                arms,
                else_instructions,
                ..
            } => {
                for a in arms {
                    for var in a.vars.chars() {
                        if !vars.contains_key(&var) {
                            return Err(Rich::custom(i.1, format!("Unknown variable: {var}")));
                        }
                    }
                    check(&a.instructions, vars)?;
                }
                check(else_instructions, vars)?;
            }

            Instruction::Match {
                vars: instr_vars,
                arms,
                ..
            } => {
                for var in instr_vars.chars() {
                    if !vars.contains_key(&var) {
                        return Err(Rich::custom(i.1, format!("Unknown variable: {var}")));
                    }
                }
                for a in arms {
                    check(&a.instructions, vars)?;
                }
            }
        }
    }
    Ok(())
}

/// Make a new instruction pointer (IP) from the current parent IPs and a
/// counter
fn make_ip(ip: &[usize], i: usize) -> String {
    let mut result = "IP".to_string();
    for j in ip {
        result.push_str(&format!("_{j}"));
    }
    result.push_str(&format!("_{i}"));
    result
}

/// Create a GridOS MOVE mask
fn move_mask(move_vars: &str, dir: char, vars: &HashMap<char, Var>) -> String {
    let mut result = vec!['S'; vars.len()];
    for v in move_vars.chars() {
        result[vars[&v].index] = dir;
    }
    result.into_iter().collect()
}

/// Create a GridOS WRITE mask
fn write_mask(var: char, c: char, vars: &HashMap<char, Var>) -> String {
    let mut result = vec!['*'; vars.len()];
    result[vars[&var].index] = c;
    result.into_iter().collect()
}

/// Check if the READ mask `mask` matches the READ mask `prev_mask`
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

/// Evaluate the given AST (or sub-AST) and generate GridOS statements
fn eval(
    ast: &[Spanned<Instruction>],
    ip: &mut Vec<usize>,
    vars: &HashMap<char, Var>,
    next_ip: Option<String>,
    loop_start_ip: &mut Vec<String>,
    loop_end_ip: &mut Vec<String>,
    loop_labels: &mut HashMap<String, usize>,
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

            Instruction::Break { label_ref } => {
                let next_state = loop_end_ip[loop_labels[label_ref]].clone();
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state,
                    write: None,
                    r#move: None,
                    comment: format!("break '{label_ref}"),
                });
                i += 1;
            }

            Instruction::Continue { label_ref } => {
                let next_state = loop_start_ip[loop_labels[label_ref]].clone();
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state,
                    write: None,
                    r#move: None,
                    comment: format!("continue '{label_ref}"),
                });
                i += 1;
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

            Instruction::Loop {
                instructions,
                label,
            } => {
                // add an empty instruction that marks the start of the loop
                let ipstart = make_ip(ip, i);
                result.push(Statement {
                    state: ipstart.clone(),
                    read: None,
                    next_state: format!("{ipstart}_0"),
                    write: None,
                    r#move: None,
                    comment: format!("'{label}: loop"),
                });
                loop_start_ip.push(ipstart.clone());

                // add an empty statement to jump to after 'break'
                loop_end_ip.push(make_ip(ip, i + 1));

                // save index of label on stack
                loop_labels.insert(label.clone(), loop_start_ip.len() - 1);

                ip.push(i);

                // generate statements for the loop's instructions
                result.extend(eval(
                    instructions,
                    ip,
                    vars,
                    Some(ipstart),
                    loop_start_ip,
                    loop_end_ip,
                    loop_labels,
                )?);

                ip.pop();
                loop_start_ip.pop();
                loop_end_ip.pop();

                loop_labels.remove(label.as_str());

                i += 1;
            }

            Instruction::While {
                vars: match_vars,
                patterns,
                instructions,
                label,
            } => {
                // add an empty instruction that marks the start of the while loop
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state: format!("{}_0", make_ip(ip, i)),
                    write: None,
                    r#move: None,
                    comment: format!("'{label}: while"),
                });

                // add an empty statement to return to when the condition does
                // not match anymore
                let ipend = make_ip(ip, i + 1);

                ip.push(i);

                let mut body = instructions.clone();
                body.push((
                    Instruction::Continue {
                        label_ref: label.clone(),
                    },
                    instr.1,
                ));

                // convert while to loop with nested if and then evaluate it
                result.extend(eval(
                    &[(
                        Instruction::Loop {
                            instructions: vec![
                                (
                                    Instruction::If {
                                        arms: vec![IfArm {
                                            vars: match_vars.clone(),
                                            patterns: patterns.clone(),
                                            instructions: body,
                                        }],
                                        else_instructions: Vec::new(),
                                        // artificial labels must contain a `$`,
                                        // because this character cannot be used
                                        // in user-defined labels
                                        label: format!("{label}$if"),
                                    },
                                    instr.1,
                                ),
                                (
                                    Instruction::Break {
                                        label_ref: label.clone(),
                                    },
                                    instr.1,
                                ),
                            ],
                            label: label.clone(),
                        },
                        instr.1,
                    )],
                    ip,
                    vars,
                    Some(ipend),
                    loop_start_ip,
                    loop_end_ip,
                    loop_labels,
                )?);

                ip.pop();

                i += 1;
            }

            Instruction::If {
                arms,
                else_instructions,
                label,
            } => {
                // add an empty instruction that marks the start of the if statement
                result.push(Statement {
                    state: make_ip(ip, i),
                    read: None,
                    next_state: format!("{}_0", make_ip(ip, i)),
                    write: None,
                    r#move: None,
                    comment: "if".to_string(),
                });

                // add an empty statement to return to
                let ipend = make_ip(ip, i + 1);

                ip.push(i);

                // Generate instructions for all arms. Group by consecutive arms
                // with the same vars to reduce the number of match statements
                // and thus the number of else branches. Don't group arms that
                // are not consecutive even if they use the same vars because
                // this might break the program flow.
                let mut instructions = Vec::new();
                for group in arms.chunk_by(|a, b| a.vars == b.vars) {
                    let mut seen_patterns = HashSet::new();
                    let ma = group
                        .iter()
                        .filter_map(|a| {
                            let mut body = a.instructions.clone();
                            body.push((
                                Instruction::Break {
                                    label_ref: label.clone(),
                                },
                                instr.1,
                            ));

                            let patterns = a
                                .patterns
                                .iter()
                                .filter(|&p| seen_patterns.insert(p))
                                .cloned()
                                .collect::<Vec<_>>();
                            if patterns.is_empty() {
                                None
                            } else {
                                Some(MatchArm {
                                    patterns,
                                    instructions: body,
                                })
                            }
                        })
                        .collect::<Vec<_>>();

                    instructions.push((
                        Instruction::Match {
                            vars: group[0].vars.clone(),
                            arms: ma,
                        },
                        instr.1,
                    ));
                }

                // add else arm
                instructions.extend(else_instructions.clone());
                instructions.push((
                    Instruction::Break {
                        label_ref: label.clone(),
                    },
                    instr.1,
                ));

                result.extend(eval(
                    &[(
                        Instruction::Loop {
                            instructions,
                            label: label.clone(),
                        },
                        instr.1,
                    )],
                    ip,
                    vars,
                    Some(ipend),
                    loop_start_ip,
                    loop_end_ip,
                    loop_labels,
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

                // create statements for all conditions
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

                // add an empty statement to return to
                let ipend = make_ip(ip, i + 1);

                // simplify var_values
                for (uv, vv) in used_values.iter().zip(var_values.iter_mut()) {
                    if uv.len() == 1 && (uv.contains(&'_') || uv.contains(&'!')) {
                        vv.clear();
                        vv.push('!');
                        vv.push('_');
                    }
                }

                // generate all else branches (one branch for each combination
                // of symbols that was not matched yet)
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

                // generate statements for match arm instructions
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
                        loop_labels,
                    )?);
                    ip.pop();
                }
                ip.pop();

                i += 1;
            }
        }
    }

    if let Some(next_ip) = next_ip {
        // add return statement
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

/// Convert an AST to an intermediate representation of a GridOS program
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
        &mut HashMap::new(),
    )?);

    Ok((vars, statements))
}

#[cfg(test)]
mod tests {
    use insta::assert_yaml_snapshot;

    use crate::{
        intermediate::{Statement, Var, to_intermediate},
        parse::tests::parse_str,
    };

    use super::Result;

    #[allow(clippy::type_complexity)]
    fn to_intermediate_testable(program: &str) -> Result<(Vec<(char, Var)>, Vec<Statement>)> {
        let ast = parse_str(program).unwrap();
        let (vars, statements) = to_intermediate(&ast)?;
        let mut vars = vars.into_iter().collect::<Vec<_>>();
        vars.sort_unstable_by_key(|v| v.0);
        Ok((vars, statements))
    }

    #[test]
    fn dirs() {
        let (vars, statements) =
            to_intermediate_testable(r#"var A: "_"; left A; right A; up A; down A;"#).unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn dirs_multihead() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "_"; var B: "_" @ B; left AB; right AB; up AB; down AB;"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn write() {
        let (vars, statements) =
            to_intermediate_testable(r#"var A: "O12_"; put A 'O'; clear A; print A "12";"#)
                .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn r#if() {
        let (vars, statements) =
            to_intermediate_testable(r#"var A: "O_"; if A == "O" { clear A; }"#).unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn if_empty() {
        let (vars, statements) =
            to_intermediate_testable(r#"var A: "O_"; if A == "O" {}"#).unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn if_multihead() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "PO_"; var B: "PO_" @ B; if AB == "OP" { put A 'P'; put B 'O'; }
            if BA == "OP" { put A 'O'; put B 'P'; } "#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn if_else() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "O_"; if A == "O" { clear A; } else { put A 'O'; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn if_else_coverage() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "_a"; var B: "_a";
            if AB == "a_" { up A; } else { down A; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn if_else_if() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "+."; var B: "+."; if A == "!" { put A '+'; }
            else if B == "!" { put B '+'; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn if_else_if_overlapping_patterns() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "ab"; if A == "a" { right A; } else if A == "a" | "b" { left A; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn if_else_if_twice() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "+."; var B: "+."; var C: "+.";
            if A == "!" { put A '+'; } else if B == "!" { put B '+'; }
            else if C == "!" { put C '+'; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn if_else_else() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "+."; var B: "+."; var C: "+.";
            if A == "!" { put A '+'; } else if B == "!" { put B '+'; }
            else { put C '+'; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn if_else_if_twice_else() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "+."; var B: "+."; var C: "+."; var D: "+.";
            if A == "!" { put A '+'; } else if B == "!" { put B '+'; }
            else if C == "!" { put C '+'; } else { put D '+'; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn loop_if_break() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "O_"; loop { if A == "O" { break; }
            right A; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn loop_if_break_label() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "O_"; 'l: loop { loop { if A == "O" { break 'l; }
            right A; } left A; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn loop_multiple_same_label() {
        let (vars, statements) = to_intermediate_testable(
            r#"'l: loop { break 'l; }
            'l: loop { break 'l; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn while_continue() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "OP_"; while A == "!" { if A == "O" { right A; continue; }
            clear A; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn while_continue_label() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "OP_"; 'm: while A == "!" { while A == "*" { if A == "O" { right A; continue 'm; } }
            clear A; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn while_multihead() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "OP_"; var B: "1_" @ B; while AB == "!1" { if A == "O" {
            right A; continue; } clear A; }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn match_simple() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "O_"; match A { "O" => { clear A; } "_" => { right A; } }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn match_multihead_else() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "abc_"; var B: "abc_"; match AB { "aa" => { clear A; }
            "bb" => { right A; } }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn match_simplification() {
        let (vars, statements) = to_intermediate_testable(
            r#"var A: "abc_"; var B: "abc_"; match AB { "_!" => { clear A; } }"#,
        )
        .unwrap();
        assert_yaml_snapshot!((vars, statements));
    }

    #[test]
    fn duplicate_var() {
        let Err(e) = to_intermediate_testable(r#"var A: "abc_"; var A: "def_";"#) else {
            panic!("error expected")
        };
        assert_eq!(e.to_string(), "Duplicate variable: A");
    }

    #[test]
    fn unknown_var() {
        for src in [
            "left A;",
            "right A;",
            "up A;",
            "down A;",
            "put A '_';",
            r#"print A "_";"#,
            "clear A;",
            r#"if A == "_" {}"#,
            r#"while A == "_" {}"#,
            r#"match A {}"#,
        ] {
            let Err(e) = to_intermediate_testable(src) else {
                panic!("error expected")
            };
            assert_eq!(e.to_string(), "Unknown variable: A");
        }
    }

    #[test]
    fn invalid_match_arm() {
        let Err(e) = to_intermediate_testable(r#"var A: "P_"; match A { "__" => { clear A; } }"#)
        else {
            panic!("error expected")
        };
        assert_eq!(
            e.to_string(),
            "Invalid pattern length. Expected 1 characters. Found 2 characters."
        );

        let Err(e) = to_intermediate_testable(
            r#"var A: "P_"; match A { "_" => { clear A; } "_" => { put A 'P'; } }"#,
        ) else {
            panic!("error expected")
        };
        assert_eq!(e.to_string(), "Duplicate match pattern: _");
    }
}
