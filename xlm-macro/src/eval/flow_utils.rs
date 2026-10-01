use super::{EvalResult, EvalStatus, FunctionCallFrame};

pub(super) fn mark_side_effect_call_stack(
    mut stack: Vec<FunctionCallFrame>,
) -> Vec<FunctionCallFrame> {
    if let Some(frame) = stack.last_mut() {
        // special case: queued nested macro branches may fall off without an
        // explicit RETURN; do not unwind them into the parent expression's
        // continuation after the parent has already been evaluated.
        // sha256: 49c24a7b2e2f25f173aeb2de81490c4e9bf711048c455b31ec599740b10ea616
        // sha256: fbc2331545d0248d6b6681d652d906d2f821a2d19654aff2bb4a01f15fed7a73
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
