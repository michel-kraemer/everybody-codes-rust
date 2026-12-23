use std::collections::{HashMap, VecDeque};

use anyhow::{Result, bail};

use crate::intermediate::{Statement, Var};

/// Check if every character in the given READ pattern `from` is either equal to
/// the corresponding character in `into` or more generic. More generic means
/// `!` instead of a non-blank character or `*` instead of any character.
fn is_equal_or_more_generic(from: &Option<String>, into: &Option<String>) -> bool {
    match (from, into) {
        (None, None) => true,
        (None, Some(_)) => true,
        (Some(f), None) => f.chars().all(|c| c == '*'),
        (Some(f), Some(i)) => f.chars().zip(i.chars()).all(|(fc, ic)| match (fc, ic) {
            ('*', _) => true,
            (_, '*') => false,
            ('!', b) => b == '!' || b != '_',
            (a, b) => a == b,
        }),
    }
}

/// Try to merge individual WRITE and MOVE operations from `from` into `into`
/// and return the modified statements (in the same order)
fn try_merge(
    from: &Statement,
    into: &Statement,
    n_vars: usize,
    aggressive: bool,
) -> Option<(Statement, Statement)> {
    if from.write.is_none() && from.r#move.is_none() {
        // nothing to merge
        return None;
    }

    // we can only merge if `from`'s READ pattern is equal to or more generic
    // than `into`'s READ pattern
    if !is_equal_or_more_generic(&from.read, &into.read) {
        return None;
    }

    // convenience: convert patterns to vecs
    let mut from_write = from
        .write
        .as_ref()
        .map(|w| w.chars().collect::<Vec<_>>())
        .unwrap_or_else(|| vec!['*'; n_vars]);
    let mut into_write = into
        .write
        .as_ref()
        .map(|w| w.chars().collect::<Vec<_>>())
        .unwrap_or_else(|| vec!['*'; n_vars]);
    let mut from_move = from
        .r#move
        .as_ref()
        .map(|w| w.chars().collect::<Vec<_>>())
        .unwrap_or_else(|| vec!['S'; n_vars]);
    let mut into_move = into
        .r#move
        .as_ref()
        .map(|w| w.chars().collect::<Vec<_>>())
        .unwrap_or_else(|| vec!['S'; n_vars]);

    // try to move write operations
    let into_write_next_free = into_write
        .iter()
        .rposition(|c| *c != '*')
        .map(|i| i + 1)
        .unwrap_or(0);

    for (i, ((fc, ic), iw)) in from_write
        .iter_mut()
        .zip(into_write.iter_mut())
        .zip(into_move.iter())
        .enumerate()
    {
        if *fc == '*' {
            // "no write" does not need to be moved
            continue;
        }

        if i < into_write_next_free {
            // There are write operations in `into` that come logically after
            // the write operation at into_write[i], but all write operations in
            // `from` come logically after all write operations in `into`. If we
            // were to merge from_write[i] into `into`, we would thus change the
            // order. In the unlikely case that two heads write into the same
            // cell, this would change the program semantics, so we must not
            // merge the write operation. This will apply to subsequent
            // operations too, so we can break here.

            if !aggressive {
                // In aggressive mode, we may assume that two heads never write
                // to the same cell. In this case, we don't need to respect the
                // order of write operations and can directly move all write
                // operations from `from` to `into` which are not occupied in
                // `into`. This even allows duplicate write operations to be
                // removed.
                break;
            }
        }

        if *iw != 'S' {
            // we cannot move write operation if the head has been moved
            continue;
        }

        // move write operation
        *ic = *fc;
        *fc = '*';
    }

    // try to move 'move' operations
    for ((fm, im), fw) in from_move
        .iter_mut()
        .zip(into_move.iter_mut())
        .zip(from_write.iter())
    {
        if *fm == 'S' {
            // nothing to move
            continue;
        }
        if *fw != '*' {
            // cannot move 'move' operation because the HEAD has been moved
            continue;
        }

        match (*fm, *im) {
            ('R', 'L') | ('L', 'R') | ('U', 'D') | ('D', 'U') => {
                // merge opposite moves to stay (S)
                *im = 'S';
                *fm = 'S';
            }

            (_, 'S') => {
                // move
                *im = *fm;
                *fm = 'S';
            }

            _ => {
                // cannot move because `into` already contains a move operation
            }
        }
    }

    // convert back vecs
    let from_write = if from_write.iter().all(|c| *c == '*') {
        None
    } else {
        Some(String::from_iter(from_write))
    };
    let into_write = if into_write.iter().all(|c| *c == '*') {
        None
    } else {
        Some(String::from_iter(into_write))
    };
    let from_move = if from_move.iter().all(|c| *c == 'S') {
        None
    } else {
        Some(String::from_iter(from_move))
    };
    let into_move = if into_move.iter().all(|c| *c == 'S') {
        None
    } else {
        Some(String::from_iter(into_move))
    };

    // create new statements
    let new_from = Statement {
        write: from_write,
        r#move: from_move,
        ..from.clone()
    };
    let mut new_into = Statement {
        write: into_write,
        r#move: into_move,
        ..into.clone()
    };

    // merge comments for debugging
    new_into.comment.push_str("; ");
    new_into.comment.push_str(&new_from.comment);

    Some((new_from, new_into))
}

/// Iterate through the statements of the given program and try to move as many
/// WRITE and MOVE operations as possible from later statements to earlier ones
/// in order to leave behind as many empty (no-op) statements as possible, which
/// can later be removed by [`remove_noop_states`].
fn merge_states(statements: &mut [Statement], n_vars: usize, aggressive: bool) -> Result<()> {
    // find predecessors and successors
    let mut group_map: HashMap<&str, Vec<usize>> = HashMap::new();
    let mut predecessors_map: HashMap<&str, Vec<usize>> = HashMap::new();

    for (i, s) in statements.iter().enumerate() {
        group_map.entry(&s.state).or_default().push(i);
        predecessors_map.entry(&s.next_state).or_default().push(i);
    }

    let mut state_counts = vec![0; statements.len()];
    let mut predecessors = vec![Vec::new(); statements.len()];
    let mut successors = vec![Vec::new(); statements.len()];
    for (i, s) in statements.iter().enumerate() {
        state_counts[i] = group_map.get(s.state.as_str()).unwrap().len();
        predecessors[i] = predecessors_map
            .get(s.state.as_str())
            .cloned()
            .unwrap_or_default();
        successors[i] = group_map
            .get(s.next_state.as_str())
            .cloned()
            .unwrap_or_default();
    }

    // add all predecessors of the STOP state to a queue
    let Some(stop_predecessors) = predecessors_map.get(&"STOP") else {
        bail!("Program does not contain a transition to the STOP state");
    };
    let mut queue = VecDeque::new();
    for &i in stop_predecessors {
        queue.push_back(i);
    }

    drop(group_map);
    drop(predecessors_map);

    // perform BFS
    let mut seen = vec![false; statements.len()];
    while let Some(i) = queue.pop_front() {
        if seen[i] {
            continue;
        }
        seen[i] = true;

        let mut enqueue_predecessors = false;
        if state_counts[i] != 1 {
            // We can only merge statements which are the only ones in their
            // state. Leave them as they are and continue with their
            // predecessors.
            enqueue_predecessors = true;
        } else if predecessors[i].is_empty() {
            // Statement does not have predecessors. Nothing to do.
        } else {
            let merge_results = predecessors[i]
                .iter()
                .map(|&pred| try_merge(&statements[i], &statements[pred], n_vars, aggressive))
                .collect::<Vec<_>>();
            if ((merge_results.len() == 1 && merge_results[0].is_some())
                || (merge_results.len() > 1
                    && merge_results.array_windows().all(|[r1, r2]| {
                        if let Some(r1) = r1
                            && let Some(r2) = r2
                        {
                            r1.0 == r2.0
                        } else {
                            false
                        }
                    })))
                && merge_results[0].as_ref().unwrap().0 != statements[i]
            {
                // All merge attempts were successful and lead to the same
                // result for the current statement. Perform the merge.
                statements[i] = merge_results[0].as_ref().unwrap().0.clone();
                for (&p, r) in predecessors[i].iter().zip(merge_results) {
                    statements[p] = r.unwrap().1;
                }

                // visit next state again to check if more of it can be merge
                // into this statement
                if !successors[i].is_empty() {
                    seen[i] = false;
                    for &s in &successors[i] {
                        seen[s] = false;
                        queue.push_back(s);
                    }
                } else {
                    // There is no next state. Continue with predecessors.
                    enqueue_predecessors = true;
                }
            } else {
                // continue with the predecessors
                enqueue_predecessors = true;
            }
        }

        if enqueue_predecessors {
            for &p in &predecessors[i] {
                if !seen[p] {
                    queue.push_back(p);
                }
            }
        }
    }

    Ok(())
}

/// Remove empty states/statements. Empty statements are those that don't do
/// anything (no-op statements), i.e. where READ, WRITE, and MOVE are all
/// `None`.
fn remove_noop_states(statements: &mut Vec<Statement>) {
    // find predecessors and successors
    let mut predecessors_map: HashMap<&str, Vec<usize>> = HashMap::new();

    for (i, s) in statements.iter().enumerate() {
        predecessors_map.entry(&s.next_state).or_default().push(i);
    }

    let mut predecessors = vec![Vec::new(); statements.len()];
    let mut successors = vec![None; statements.len()];
    for (i, s) in statements.iter().enumerate() {
        predecessors[i] = predecessors_map
            .get(s.state.as_str())
            .cloned()
            .unwrap_or_default();
        for &j in &predecessors[i] {
            successors[j] = Some(i);
        }
    }

    drop(predecessors_map);

    let mut seen = vec![false; statements.len()];
    let mut remove = vec![false; statements.len()];
    let mut queue = VecDeque::from_iter(0..statements.len());
    while let Some(i) = queue.pop_front() {
        seen[i] = true;

        if statements[i].state == "START" {
            // don't touch the START state for now (see below)
            continue;
        }

        if predecessors[i].is_empty() {
            // State has no predecessors and is not the START state. It is
            // unreachable and should be removed.
            remove[i] = true;

            if let Some(succ) = successors[i] {
                // remove from predecessor
                predecessors[succ].retain(|&j| j != i);
                successors[i] = None;

                if seen[succ] {
                    // visit successor again
                    seen[succ] = false;
                    queue.push_back(succ);
                }
            }
        } else if statements[i].read.is_none()
            && statements[i].write.is_none()
            && statements[i].r#move.is_none()
            && statements[i].next_state != statements[i].state
        {
            // remove noop state
            remove[i] = true;

            for &p in &predecessors[i] {
                // connect predecessor to next_state
                successors[p] = successors[i];
                statements[p].next_state = statements[i].next_state.clone();
            }

            // remove from successor
            if let Some(succ) = successors[i] {
                predecessors[succ].retain(|&j| j != i);
                if i < succ {
                    let (head, tail) = predecessors.split_at_mut(succ);
                    tail[0].extend(&head[i]);
                } else {
                    let (head, tail) = predecessors.split_at_mut(i);
                    head[succ].extend(&tail[0]);
                }
            }
        }
    }

    // remove marked states
    let mut i = remove.iter();
    statements.retain(|_| !i.next().unwrap());

    // look for the START state and check if it's empty
    if statements.len() > 1
        && let Some(start) = statements.iter().position(|s| s.state == "START")
        && statements[start].read.is_none()
        && statements[start].write.is_none()
        && statements[start].r#move.is_none()
    {
        // remove START state and rename successor
        let start_state = statements.remove(start);
        for s in statements.iter_mut() {
            if s.state == start_state.next_state {
                s.state = "START".to_string();
            }
            if s.next_state == start_state.next_state {
                s.next_state = "START".to_string();
            }
        }
    }
}

/// Remove duplicate states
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

/// Rename all states and number them from 0 to n. Pad their names with leading
/// zeroes if necessary.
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

/// Remove all debugging comments
fn remove_comments(statements: &mut [Statement]) {
    for s in statements {
        s.comment = "".to_string();
    }
}

/// Remove unused variables, i.e. variables that are never read or written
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

    if !seen.is_empty() && seen.iter().all(|s| !s) {
        // keep at least the first variable
        seen[0] = true;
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

/// Optimize the intermediate representation of a GridOS program. A `level`
/// specifies how aggressive the optimizer should work:
///
/// Level 1 (Basic optimizations):
///
/// - Merge states as much as possible without breaking the program
/// - Remove no-op states
/// - Remove duplicate states
/// - Rename/shorten states
///
/// Level 2 (Advanced optimizations):
///
/// - All optimizations from level 1
/// - Remove unused variables
/// - Remove debug comments
///
/// Level 3 (Aggressive optimizations):
///
/// - All optimizations from level 2
/// - Assume that no two heads in the program ever write to the same cell at the
///   same time. This allows for more aggressive state merging as write
///   operations can be reordered. ATTENTION: If two heads actually write to the
///   same cell at the same time, this optimization may break the program!
pub fn optimize_intermediate(
    vars: &mut HashMap<char, Var>,
    mut statements: Vec<Statement>,
    level: u16,
) -> Result<Vec<Statement>> {
    if level > 0 {
        merge_states(&mut statements, vars.len(), level > 2)?;
        remove_noop_states(&mut statements);
        remove_duplicates(&mut statements);
        rename_states(&mut statements);
    }
    if level > 1 {
        remove_unused_variables(vars, &mut statements);
        remove_comments(&mut statements);
    }
    Ok(statements)
}
