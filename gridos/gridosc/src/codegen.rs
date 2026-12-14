use anyhow::{Result, bail};
use itertools::Itertools as _;
use std::{
    collections::{HashMap, HashSet},
    fmt::Write as _,
};

use crate::parse::{Instruction, Var};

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
            "{} {mask} {next_ip} {mask} {stay_mask} # next ip",
            make_ip(ip, i)
        )?;
    }

    Ok(result)
}

pub fn codegen(ast: &[Instruction]) -> Result<String> {
    let mut vars = HashMap::new();
    collect_vars(ast, &mut vars)?;

    let body = eval(ast, &mut Vec::new(), &vars, Some("STOP"), &mut Vec::new())?;

    let mut result = String::new();
    writeln!(result, "// Generated by gridosc")?;
    writeln!(
        result,
        "// https://github.com/michel-kraemer/everybody-codes-rust/tree/main/gridos/gridosc"
    )?;
    writeln!(result, "HEADS {}", "A".repeat(vars.len()))?;
    let mask = "*".repeat(vars.len());
    let stay_mask = "S".repeat(vars.len());
    writeln!(result, "START {mask} IP_0 {mask} {stay_mask}")?;
    result.push_str(&body);

    Ok(result)
}
