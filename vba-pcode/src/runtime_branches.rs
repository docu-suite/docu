use std::mem::replace;

use crate::model::{PcodeLiftedLine, PcodeLiftedStatement as Stmt};

#[derive(Default)]
pub(crate) struct BranchStates<T>(Vec<Branch<T>>);
struct Branch<T> {
    alternate: usize,
    end: usize,
    before: T,
    then_state: Option<T>,
}

impl<T: Clone> BranchStates<T> {
    pub(crate) fn clear(&mut self) {
        self.0.clear();
    }
    pub(crate) fn in_branch(&self) -> bool {
        !self.0.is_empty()
    }
    pub(crate) fn can_nest(&self) -> bool {
        self.0.len() < 32
    }
    pub(crate) fn enter(&mut self, alternate: usize, end: usize, state: &T) {
        self.0.push(Branch {
            alternate,
            end,
            before: state.clone(),
            then_state: None,
        });
    }

    pub(crate) fn advance(&mut self, line: usize, state: &mut T, join: impl Fn(&mut T, &T)) {
        while self.0.last().is_some_and(|b| b.end <= line) {
            let b = self.0.pop().unwrap();
            join(state, b.then_state.as_ref().unwrap_or(&b.before));
        }
        if let Some(b) = self.0.last_mut()
            && line >= b.alternate
            && b.then_state.is_none()
        {
            b.then_state = Some(replace(state, b.before.clone()));
        }
    }
}

pub(crate) fn has_nonlocal_exit(lines: &[PcodeLiftedLine], first: usize, end: usize) -> bool {
    // Line indices label P-code records; they need not be vector offsets.
    let start = lines.partition_point(|l| l.index < first);
    lines[start..]
        .iter()
        .take_while(|l| l.index < end)
        .flat_map(|l| &l.statements)
        .any(|s| {
            matches!(
                s,
                Stmt::Opcode {
                    name: "ExitFunc"
                        | "ExitSub"
                        | "ExitProp"
                        | "ExitFor"
                        | "ExitDo"
                        | "Stop"
                        | "End"
                } | Stmt::Marker {
                    name: "GoTo" | "GoSub" | "Resume" | "OnError",
                    ..
                }
            )
        })
}
