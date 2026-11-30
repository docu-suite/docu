use std::borrow::Cow;
use std::collections::BTreeMap;

use super::*;
use crate::control_flow::*;
use crate::decoder::decode_known_instruction;
use crate::environment::*;
use crate::host_api::*;
use crate::lifter::variable_definition_operands;
use crate::loop_replay::*;
use crate::model::{PcodeDeclarationContext, PcodeNativeBinding};
use crate::native_return::*;
use crate::preview_values::push_pcode_preview_argument_values;
use crate::rendering::*;
use crate::rendering_file::render_open_mode;
use crate::rendering_marker::render_def_type_marker;
use crate::runtime_model::*;
use crate::runtime_selection::*;

mod control_decode;
mod declaration;
mod excel97;
mod indexed_set;
mod rendering;
mod runtime;

fn test_pcode_line(index: usize, kinds: Vec<PcodeInstructionKind>) -> PcodeLine {
    PcodeLine {
        index,
        offset: Some(index),
        flags: 0,
        length: kinds.len(),
        instructions: kinds
            .into_iter()
            .enumerate()
            .map(|(offset, kind)| PcodeInstruction { offset, kind })
            .collect(),
    }
}

fn test_simple_instruction(name: &'static str) -> PcodeInstructionKind {
    PcodeInstructionKind::Simple {
        opcode: 0,
        op_type: 0,
        name,
    }
}
