use std::collections::{HashMap, VecDeque};

use anyhow::{Result, bail};

use crate::intermediate::{Statement, Var};

fn can_merge_write(
    from: &Option<String>,
    into_write: &Option<String>,
    into_move: &Option<String>,
) -> bool {
    match (from, into_write) {
        (Some(from), Some(into)) => {
            from.chars()
                .zip(into.chars())
                .enumerate()
                .all(|(i, (a, b))| {
                    a == '*'
                        || (b == '*'
                        // only if the predecessor (i.e. into) didn't move the
                        // head at position i
                        && into_move
                            .as_ref()
                            .is_none_or(|m| m.chars().nth(i).unwrap() == 'S'))
                })
        }
        (Some(from), None) => match into_move {
            // only if we didn't move the head at position i
            Some(im) => from
                .chars()
                .zip(im.chars())
                .all(|(c, m)| c == '*' || m == 'S'),
            None => true,
        },
        _ => true,
    }
}

fn merge_write(from: Option<String>, into: &mut Option<String>) {
    match (from, into.as_mut()) {
        (None, _) => {}
        (Some(from), None) => *into = Some(from),
        (Some(from), Some(into)) => {
            *into = from
                .chars()
                .zip(into.chars())
                .map(|(a, b)| if a == '*' { b } else { a })
                .collect();
        }
    }
}

fn can_merge_move(from: &Option<String>, into: &Option<String>) -> bool {
    match (from, into) {
        (Some(from), Some(into)) => from
            .chars()
            .zip(into.chars())
            .all(|(a, b)| a == 'S' || b == 'S'),
        _ => true,
    }
}

fn merge_move(from: Option<String>, into: &mut Option<String>) {
    match (from, into.as_mut()) {
        (None, _) => {}
        (Some(from), None) => *into = Some(from),
        (Some(from), Some(into)) => {
            *into = from
                .chars()
                .zip(into.chars())
                .map(|(a, b)| if a == 'S' { b } else { a })
                .collect();
        }
    }
}

fn can_merge(from: &Statement, into: &Statement) -> bool {
    if from.read.is_some() {
        // TODO we can merge if `into` is the only statement in its state and
        // its `read` is `None` or if it equals `from.read`
        return false;
    }
    can_merge_write(&from.write, &into.write, &into.r#move)
        && can_merge_move(&from.r#move, &into.r#move)
}

fn merge(from: Statement, into: &mut Statement) {
    into.next_state = from.next_state;
    into.comment.push_str("; ");
    into.comment.push_str(&from.comment);
    merge_write(from.write, &mut into.write);
    merge_move(from.r#move, &mut into.r#move);
}

fn merge_states(mut statements: Vec<Statement>) -> Result<Vec<Statement>> {
    let mut state_counts_map: HashMap<&str, usize> = HashMap::new();
    let mut predecessors_map: HashMap<&str, Vec<usize>> = HashMap::new();

    for (i, s) in statements.iter().enumerate() {
        *state_counts_map.entry(&s.state).or_default() += 1;
        predecessors_map.entry(&s.next_state).or_default().push(i);
    }

    let mut state_counts = vec![0; statements.len()];
    let mut predecessors = vec![Vec::new(); statements.len()];
    for (i, s) in statements.iter().enumerate() {
        state_counts[i] = *state_counts_map.get(s.state.as_str()).unwrap();
        predecessors[i] = predecessors_map
            .get(s.state.as_str())
            .cloned()
            .unwrap_or_default();
    }

    let Some(stop_predecessors) = predecessors_map.get(&"STOP") else {
        bail!("Program does not contain a transition to the STOP state");
    };
    let mut queue = VecDeque::new();
    for &i in stop_predecessors {
        queue.push_back(i);
    }

    drop(state_counts_map);
    drop(predecessors_map);

    const EMTPY: Statement = Statement {
        state: String::new(),
        read: None,
        next_state: String::new(),
        write: None,
        r#move: None,
        comment: String::new(),
    };

    let mut result = Vec::new();
    let mut seen = vec![false; statements.len()];
    while let Some(i) = queue.pop_front() {
        if seen[i] {
            continue;
        }
        seen[i] = true;

        if state_counts[i] != 1 {
            // we can only merge statements which are the only ones in their
            // state
            if !predecessors.is_empty() || statements[i].state == "START" {
                result.push(i);
            }
            for &p in &predecessors[i] {
                if !seen[p] {
                    queue.push_back(p);
                }
            }
        } else if predecessors[i].is_empty() {
            // Statement does not have predecessors. Only keep it if it's the
            // START state
            if statements[i].state == "START" {
                result.push(i);
            }
        } else {
            if predecessors[i]
                .iter()
                .all(|p| !seen[*p] && can_merge(&statements[i], &statements[*p]))
            {
                // None of this statement's predecessors has been seen yet and
                // we can merge it into all of them. Do it now and enqueue the
                // new statements.
                let s = std::mem::replace(&mut statements[i], EMTPY.clone());
                for &p in &predecessors[i] {
                    merge(s.clone(), &mut statements[p]);
                    queue.push_back(p);
                }
            } else {
                // Statement cannot be merged into all predecessors. Keep it
                // unchanged and then continue with predecessors.
                if !predecessors.is_empty() || statements[i].state == "START" {
                    result.push(i);
                }
                for &p in &predecessors[i] {
                    if !seen[p] {
                        // try to merge into as many predecessors as possible to
                        // reduce the number of state transitions
                        if can_merge(&statements[i], &statements[p]) {
                            merge(statements[i].clone(), &mut statements[p]);
                        }
                        queue.push_back(p);
                    }
                }
            }
        }
    }

    // restore order of statements
    result.sort_unstable();

    // select remaining elements by index
    let mut filtered_statements = Vec::with_capacity(result.len());
    let mut last_i = 0;
    let mut si = statements.into_iter();
    for i in result {
        filtered_statements.push(si.nth(i - last_i).unwrap());
        last_i = i + 1;
    }

    Ok(filtered_statements)
}

fn remove_duplicates(statements: &mut Vec<Statement>) {
    loop {
        // to compare statements, we ignore state names and comments
        type StatementBody<'a> = (
            Option<&'a String>,
            &'a String,
            Option<&'a String>,
            Option<&'a String>,
        );

        // group states
        let mut statements_per_state: HashMap<&str, Vec<StatementBody>> = HashMap::new();
        for s in statements.iter() {
            statements_per_state
                .entry(s.state.as_str())
                .or_default()
                .push((
                    s.read.as_ref(),
                    &s.next_state,
                    s.write.as_ref(),
                    s.r#move.as_ref(),
                ));
        }

        // sort statements so we can compare them
        for sps in &mut statements_per_state {
            sps.1.sort_unstable();
        }

        // collect duplicates but ignore state names and comments
        let mut unique_states: HashMap<&Vec<StatementBody>, Vec<&str>> = HashMap::new();

        for sps in &statements_per_state {
            unique_states.entry(sps.1).or_default().push(sps.0);
        }

        let mut to_rename = HashMap::new();
        for mut u in unique_states.into_values() {
            if u.len() > 1 {
                let new_name = if u.contains(&"START") {
                    u.retain(|s| *s != "START");
                    "START"
                } else {
                    u.pop().unwrap()
                };
                for old_name in u {
                    to_rename.insert(old_name.to_string(), new_name.to_string());
                }
            }
        }

        if to_rename.is_empty() {
            break;
        }

        statements.retain(|s| !to_rename.contains_key(s.state.as_str()));

        for s in statements.iter_mut() {
            if let Some(new_name) = to_rename.get(&s.state) {
                s.state = new_name.clone();
            }
            if let Some(new_name) = to_rename.get(&s.next_state) {
                s.next_state = new_name.clone();
            }
        }
    }
}

fn rename_states(statements: &mut [Statement]) {
    // collect all state names
    let mut names: HashMap<String, usize> = HashMap::new();
    for s in statements.iter() {
        if s.state == "START" {
            continue;
        }
        if !names.contains_key(&s.state) {
            let l = names.len();
            names.insert(s.state.clone(), l);
        }
    }

    let digits = if names.is_empty() {
        1
    } else {
        names.len().ilog10() as usize + 1
    };

    // rename states
    for s in statements.iter_mut() {
        if s.state != "START" {
            s.state = format!("{:0>p$}", names[s.state.as_str()], p = digits);
        }
        if s.next_state != "STOP" && s.next_state != "START" {
            s.next_state = format!("{:0>p$}", names[s.next_state.as_str()], p = digits);
        }
    }
}

fn remove_comments(statements: &mut [Statement]) {
    for s in statements {
        s.comment = "".to_string();
    }
}

fn remove_unused_variables(vars: &mut HashMap<char, Var>, statements: &mut [Statement]) {
    // sort variables by index
    let mut sorted_vars = vars.clone().into_iter().collect::<Vec<_>>();
    sorted_vars.sort_unstable_by_key(|v| v.1.index);

    // determine which variables have actually been used
    let mut seen = vec![false; vars.len()];
    for s in statements.iter() {
        for prop in [&s.read, &s.write].into_iter().flatten() {
            for (r, s) in prop.chars().zip(seen.iter_mut()) {
                if r != '*' {
                    *s = true;
                }
            }
        }
        if let Some(r#move) = &s.r#move {
            for (r, s) in r#move.chars().zip(seen.iter_mut()) {
                if r != 'S' {
                    *s = true;
                }
            }
        }
    }

    // remove unused variables
    let mut i = seen.iter();
    sorted_vars.retain(|_| *i.next().unwrap());

    // remove them from statements too
    for s in statements.iter_mut() {
        for prop in [&mut s.read, &mut s.r#move, &mut s.write]
            .into_iter()
            .flatten()
        {
            let mut j = seen.iter();
            prop.retain(|_| *j.next().unwrap());
        }
    }

    // reassign indexes
    for (i, s) in sorted_vars.iter_mut().enumerate() {
        s.1.index = i;
    }

    // update vars map
    vars.clear();
    for s in sorted_vars {
        vars.insert(s.0, s.1);
    }
}

pub fn optimize_intermediate(
    vars: &mut HashMap<char, Var>,
    mut statements: Vec<Statement>,
    level: u16,
) -> Result<Vec<Statement>> {
    if level > 0 {
        statements = merge_states(statements)?;
        remove_duplicates(&mut statements);
        rename_states(&mut statements);
    }
    if level > 1 {
        remove_unused_variables(vars, &mut statements);
        remove_comments(&mut statements);
    }
    Ok(statements)
}
