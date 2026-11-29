use super::{EvalResult, EvalStatus, FunctionCallFrame};

pub(super) fn mark_side_effect_call_stack(
    mut stack: Vec<FunctionCallFrame>,
) -> Vec<FunctionCallFrame> {
    if let Some(frame) = stack.last_mut() {
        // The parent expression has already been evaluated. A queued branch that
        // falls through must not resume that continuation a second time.
        frame.allow_implicit_return = false;
    }
    stack
}

pub(super) fn should_suppress_parent_after_side_effect(
    result: &EvalResult,
    same_cell_side_effect: bool,
) -> bool {
    same_cell_side_effect && result.status == EvalStatus::PartialEvaluation
}

pub(super) fn has_loop(path: &[String], length: usize) -> bool {
    if path.len() < length * 2 {
        return false;
    }
    let start_index = path.len() - length;
    let Some(last_possible_match) = start_index.checked_sub(length) else {
        return false;
    };
    for j in 0..=last_possible_match {
        let mut matched = true;
        let mut k = j;
        while start_index + k - j < path.len() {
            if path[k] != path[start_index + k - j] {
                matched = false;
                break;
            }
            k += 1;
        }
        if matched {
            return true;
        }
    }
    false
}
