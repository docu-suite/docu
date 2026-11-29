use crate::object_model::pcode_contexts_from_names;
use crate::rendering::{
    is_hidden_decompiled_marker, is_hidden_lifted_ir_marker, is_redim_implicit_marker_tail,
    pcode_trace_context, pcode_trace_statement_status, push_trace_record, render_array_bounds,
    render_end_for_variable_operand, render_for_control_statement, render_instruction,
    render_lifted_args_with_names, render_lifted_binary_op, render_lifted_expr_with_names,
    render_lifted_statement_with_names, render_lifted_unary_op, render_print_file_statement,
    render_procedure_end_kind, render_procedure_kind, render_redim_statement,
    render_source_like_lifted_statement_with_names,
    should_render_structured_conditional_source_like, typeof_type_name,
};
use crate::{
    PcodeExecutionTraceRecord, PcodeLiftedExpr, PcodeLiftedStatement, PcodeLine, PcodeModule,
    PcodeNameMap, PcodeOwnedProcedureContext, PcodeProcedureContext, PcodeProcedureName,
    PcodeRuntimeOperation, pcode_declared_host_object_type, pcode_declared_variable_parts,
};

impl PcodeModule {
    pub fn render_disassembly(&self) -> String {
        let mut output = String::new();
        output.push_str(&format!("module: {}\n", self.module_name));
        output.push_str(&format!("kind: {}\n", self.module_kind));
        output.push_str(&format!("stream: {}\n", self.stream_name));
        output.push_str(&format!("compiled_size: {}\n", self.compiled_size));
        output.push_str(&format!("body_size: {}\n", self.body_size));
        if let Some(version) = self.version {
            output.push_str(&format!("version: {version}\n"));
        }
        if let Some(vba_version) = self.vba_version {
            output.push_str(&format!("vba_version: {vba_version}\n"));
        }
        output.push_str(&format!("big_endian: {}\n", self.big_endian));
        output.push_str(&format!("is_64bit: {}\n", self.is_64bit));
        if let Some(line_count) = self.line_count {
            output.push_str(&format!("line_count: {line_count}\n"));
        }
        if let Some(pcode_start) = self.pcode_start {
            output.push_str(&format!("pcode_start: 0x{pcode_start:08x}\n"));
        }
        for diagnostic in &self.diagnostics {
            match diagnostic.offset {
                Some(offset) => {
                    output.push_str(&format!("warning 0x{offset:08x}: {}\n", diagnostic.message));
                }
                None => output.push_str(&format!("warning: {}\n", diagnostic.message)),
            }
        }
        output.push('\n');
        for line in &self.lines {
            let Some(offset) = line.offset else {
                output.push_str(&format!("Line #{}: <blank>\n", line.index));
                continue;
            };
            output.push_str(&format!(
                "0x{offset:08x}: Line #{} flags=0x{:08x} length={}\n",
                line.index, line.flags, line.length
            ));
            for instruction in &line.instructions {
                output.push_str(&format!(
                    "    0x{:08x}: {}\n",
                    instruction.offset,
                    render_instruction(instruction)
                ));
            }
        }
        output
    }

    pub fn render_trace(&self) -> String {
        let mut output = String::new();
        push_trace_record(
            &mut output,
            &format!("PCODE:{}", self.module_name),
            "Decode",
            format!(
                "compiled_size={}, body_size={}, lines={}, instructions={}",
                self.compiled_size,
                self.body_size,
                self.lines.len(),
                instruction_count(&self.lines)
            ),
        );
        for diagnostic in &self.diagnostics {
            let text = match diagnostic.offset {
                Some(offset) => format!("0x{offset:08x}: {}", diagnostic.message),
                None => diagnostic.message.clone(),
            };
            push_trace_record(
                &mut output,
                &format!("PCODE:{}", self.module_name),
                "DecodeWarning",
                text,
            );
        }
        output
    }

    pub fn render_decompiled_trace(&self) -> String {
        self.render_decompiled_trace_with_procedure_names(&[])
    }

    pub fn render_decompiled_trace_with_procedure_names(
        &self,
        procedure_names: &[PcodeProcedureName<'_>],
    ) -> String {
        self.render_decompiled_trace_with_context(procedure_names, &PcodeNameMap::default())
    }

    pub fn render_decompiled_trace_with_context(
        &self,
        procedure_names: &[PcodeProcedureName<'_>],
        names: &PcodeNameMap,
    ) -> String {
        let names = self.with_module_constructor_types(names);
        let mut output = self.render_trace();
        let compiled = self.excel97_procedures(&names).unwrap_or_default();
        let mut procedure_index = 0usize;
        let mut active_procedure = None::<PcodeProcedureName<'_>>;
        let mut suppress_uncorrelated_procedure_end = false;
        for line in self.lift_lines() {
            if line.statements.is_empty() {
                continue;
            }
            let mut pending_for_variable = None::<String>;
            let mut index = 0usize;
            while index < line.statements.len() {
                if let Some((rendered, consumed)) =
                    render_print_file_statement(&line.statements, index, &names)
                {
                    let context =
                        pcode_trace_context(&self.module_name, line.index, active_procedure);
                    push_trace_record(&mut output, &context, "Decompiled", rendered);
                    pending_for_variable = None;
                    index += consumed;
                    continue;
                }
                let statement = &line.statements[index];
                let mut clear_procedure_after_record = false;
                let mut context_procedure = active_procedure;
                let rendered = match statement {
                    PcodeLiftedStatement::ProcedureStart { operand: _ } => {
                        let declaration = compiled.get(procedure_index);
                        let source = declaration
                            .map(|proc| PcodeProcedureName {
                                name: &proc.context.name,
                                kind: proc.context.kind,
                            })
                            .or_else(|| procedure_names.get(procedure_index).copied());
                        procedure_index += 1;
                        active_procedure = source;
                        context_procedure = active_procedure;
                        match source {
                            Some(source) => {
                                suppress_uncorrelated_procedure_end = false;
                                Some(
                                    declaration
                                        .map(|proc| proc.signature.clone())
                                        .unwrap_or_else(|| {
                                            format!(
                                                "{} {}",
                                                render_procedure_kind(source.kind),
                                                source.name
                                            )
                                        }),
                                )
                            }
                            None => {
                                suppress_uncorrelated_procedure_end = true;
                                None
                            }
                        }
                    }
                    PcodeLiftedStatement::ProcedureEnd => {
                        clear_procedure_after_record = true;
                        if suppress_uncorrelated_procedure_end && active_procedure.is_none() {
                            suppress_uncorrelated_procedure_end = false;
                            None
                        } else {
                            suppress_uncorrelated_procedure_end = false;
                            Some(match active_procedure {
                                Some(source) => render_procedure_end_kind(source.kind).to_string(),
                                None => render_lifted_statement_with_names(statement, &names),
                            })
                        }
                    }
                    PcodeLiftedStatement::VariableDefinition {
                        value,
                        dimensions,
                        initializer,
                    } => self.render_variable_definition(*value, dimensions, initializer, &names),
                    PcodeLiftedStatement::Marker {
                        name: "Type",
                        value: Some(value),
                        ..
                    } => self.render_type_definition(*value, &names),
                    PcodeLiftedStatement::Marker {
                        name: "Implements",
                        value: Some(value),
                        ..
                    } => self.render_declaration_name_marker("Implements", *value, &names),
                    PcodeLiftedStatement::Marker {
                        name: "EventDecl",
                        value: Some(value),
                        ..
                    } => self.render_declaration_name_marker("Event", *value, &names),
                    PcodeLiftedStatement::Marker { name, .. }
                        if is_hidden_decompiled_marker(name) =>
                    {
                        None
                    }
                    PcodeLiftedStatement::Opcode { name } if is_hidden_decompiled_marker(name) => {
                        None
                    }
                    PcodeLiftedStatement::StackOperands { name, operands }
                        if *name == "EndForVariable" =>
                    {
                        pending_for_variable = render_end_for_variable_operand(operands, &names);
                        None
                    }
                    PcodeLiftedStatement::StackOperands { name, .. }
                        if is_hidden_decompiled_marker(name) =>
                    {
                        None
                    }
                    _ => Some(self.render_trace_lifted_statement_with_context(
                        statement,
                        &names,
                        pending_for_variable.as_deref(),
                    )),
                };
                let Some(rendered) = rendered else {
                    if clear_procedure_after_record {
                        active_procedure = None;
                    }
                    index += 1;
                    continue;
                };
                let context = pcode_trace_context(&self.module_name, line.index, context_procedure);
                push_trace_record(
                    &mut output,
                    &context,
                    pcode_trace_statement_status(statement),
                    rendered,
                );
                pending_for_variable = None;
                if clear_procedure_after_record {
                    active_procedure = None;
                }
                index += 1;
            }
        }
        output
    }

    pub fn compiled_procedure_contexts(
        &self,
        names: &PcodeNameMap,
    ) -> Vec<PcodeOwnedProcedureContext> {
        let names = self.with_module_constructor_types(names);
        if self.vba_version == Some(5) {
            return self
                .excel97_procedures(&names)
                .unwrap_or_default()
                .into_iter()
                .map(|procedure| procedure.context)
                .collect();
        }
        let procedure_operands = self
            .lift_lines()
            .into_iter()
            .flat_map(|line| line.statements)
            .filter_map(|statement| {
                let PcodeLiftedStatement::ProcedureStart { operand } = statement else {
                    return None;
                };
                Some(operand)
            })
            .collect::<Vec<_>>();
        procedure_operands
            .into_iter()
            .map(|operand| {
                self.declaration_context.compiled_procedure_context_at(
                    operand,
                    &names,
                    self.big_endian,
                    self.vba_version,
                    self.is_64bit,
                )
            })
            .collect::<Option<Vec<_>>>()
            .unwrap_or_default()
    }

    fn render_variable_definition(
        &self,
        value: u32,
        dimensions: &[PcodeLiftedExpr],
        initializer: &[PcodeLiftedExpr],
        names: &PcodeNameMap,
    ) -> Option<String> {
        let mut rendered = self.declaration_context.render_variable_definition(
            value,
            names,
            self.big_endian,
            self.is_64bit,
        )?;
        if !dimensions.is_empty() {
            rendered.push_str(&format!(
                " dimensions=[{}]",
                render_array_bounds(dimensions, dimensions.len() / 2, names)
            ));
        }
        if !initializer.is_empty() {
            rendered.push_str(" = ");
            if initializer.len() == 1 {
                rendered.push_str(&render_lifted_expr_with_names(&initializer[0], names));
            } else {
                rendered.push_str(&render_lifted_args_with_names(initializer, names));
            }
        }
        Some(rendered)
    }

    pub(crate) fn pcode_variable_definition_id(
        &self,
        value: u32,
        names: &PcodeNameMap,
    ) -> Option<u16> {
        let rendered = self.declaration_context.render_variable_definition(
            value,
            names,
            self.big_endian,
            self.is_64bit,
        )?;
        let name = rendered.split_whitespace().next()?;
        names.identifier_id(name)
    }

    pub(crate) fn pcode_variable_definition_object_type(
        &self,
        value: u32,
        names: &PcodeNameMap,
    ) -> Option<&'static str> {
        let declared_type = self.pcode_variable_definition_type(value, names)?;
        pcode_declared_host_object_type(&declared_type)
    }

    pub(crate) fn pcode_variable_definition_type(
        &self,
        value: u32,
        names: &PcodeNameMap,
    ) -> Option<String> {
        let rendered = self.declaration_context.render_variable_definition(
            value,
            names,
            self.big_endian,
            self.is_64bit,
        )?;
        let (_, declared_type) = pcode_declared_variable_parts(&rendered)?;
        Some(declared_type.to_owned())
    }

    fn render_lifted_statement_with_context(
        &self,
        statement: &PcodeLiftedStatement,
        names: &PcodeNameMap,
    ) -> String {
        match statement {
            PcodeLiftedStatement::VariableDefinition {
                value,
                dimensions,
                initializer,
            } => {
                if let Some(rendered) =
                    self.render_variable_definition(*value, dimensions, initializer, names)
                {
                    return rendered;
                }
            }
            PcodeLiftedStatement::Marker {
                name: "Type",
                value: Some(value),
                ..
            } => {
                if let Some(rendered) = self.render_type_definition(*value, names) {
                    return rendered;
                }
            }
            PcodeLiftedStatement::Marker {
                name: "Implements",
                value: Some(value),
                ..
            } => {
                if let Some(rendered) =
                    self.render_declaration_name_marker("Implements", *value, names)
                {
                    return rendered;
                }
            }
            PcodeLiftedStatement::Marker {
                name: "EventDecl",
                value: Some(value),
                ..
            } => {
                if let Some(rendered) = self.render_declaration_name_marker("Event", *value, names)
                {
                    return rendered;
                }
            }
            PcodeLiftedStatement::ValueOperands {
                name: "TypeOf",
                value,
                operands,
            } => {
                if let Some(rendered) = self.render_typeof_statement(*value, operands, names) {
                    return rendered;
                }
            }
            PcodeLiftedStatement::Conditional { name, condition } => {
                if should_render_structured_conditional_source_like(name) {
                    return self.render_conditional_statement_with_context(name, condition, names);
                }
                return format!(
                    "{name} {}",
                    self.render_lifted_expr_with_context(condition, names)
                );
            }
            _ => {}
        }
        if let PcodeLiftedStatement::FixedAndStackOperands {
            name,
            op_type,
            fixed_operands,
            stack_operands,
        } = statement
        {
            if let Some(rendered) = self.render_fixed_and_stack_operands_with_context(
                name,
                *op_type,
                fixed_operands,
                stack_operands,
                names,
            ) {
                return rendered;
            }
        }
        render_lifted_statement_with_names(statement, names)
    }

    fn render_trace_lifted_statement_with_context(
        &self,
        statement: &PcodeLiftedStatement,
        names: &PcodeNameMap,
        for_variable: Option<&str>,
    ) -> String {
        if let PcodeLiftedStatement::ValueOperands {
            name: "TypeOf",
            value,
            operands,
        } = statement
            && let Some(rendered) = self.render_typeof_statement(*value, operands, names)
        {
            return rendered;
        }
        if let PcodeLiftedStatement::Conditional { name, condition } = statement {
            return self.render_conditional_statement_with_context(name, condition, names);
        }
        if let Some(rendered) =
            render_source_like_lifted_statement_with_names(statement, names, for_variable)
        {
            return rendered;
        }
        self.render_lifted_statement_with_context(statement, names)
    }

    fn render_fixed_and_stack_operands_with_context(
        &self,
        name: &str,
        op_type: u16,
        fixed_operands: &[u16],
        stack_operands: &[PcodeLiftedExpr],
        names: &PcodeNameMap,
    ) -> Option<String> {
        match name {
            "Redim" | "RedimAs" if fixed_operands.len() >= 2 => {
                let type_name = if name == "RedimAs" {
                    fixed_operands.get(2).and_then(|type_ref| {
                        self.declaration_context.redim_as_type_name(
                            *type_ref,
                            names,
                            self.big_endian,
                            self.is_64bit,
                        )
                    })
                } else {
                    None
                };
                Some(render_redim_statement(
                    name,
                    op_type,
                    fixed_operands,
                    stack_operands,
                    names,
                    type_name.as_deref(),
                ))
            }
            _ => None,
        }
    }

    fn render_type_definition(&self, value: u32, names: &PcodeNameMap) -> Option<String> {
        let name = self
            .declaration_context
            .type_definition_name(value, names, self.big_endian)?;
        Some(format!("Type {name}"))
    }

    fn render_declaration_name_marker(
        &self,
        keyword: &str,
        value: u32,
        names: &PcodeNameMap,
    ) -> Option<String> {
        let name =
            self.declaration_context
                .declaration_entry_name(value, names, self.big_endian)?;
        Some(format!("{keyword} {name}"))
    }

    fn render_typeof_statement(
        &self,
        value: u32,
        operands: &[PcodeLiftedExpr],
        names: &PcodeNameMap,
    ) -> Option<String> {
        let [target] = operands else {
            return None;
        };
        Some(format!(
            "TypeOf {} Is {}",
            self.render_lifted_expr_with_context(target, names),
            self.typeof_type_name(value, names)
        ))
    }

    fn render_lifted_expr_with_context(
        &self,
        expr: &PcodeLiftedExpr,
        names: &PcodeNameMap,
    ) -> String {
        match expr {
            PcodeLiftedExpr::TypeOf { value, target } => format!(
                "TypeOf {} Is {}",
                self.render_lifted_expr_with_context(target, names),
                self.typeof_type_name(*value, names)
            ),
            PcodeLiftedExpr::Unary { op, expr } => format!(
                "({}{})",
                render_lifted_unary_op(*op),
                self.render_lifted_expr_with_context(expr, names)
            ),
            PcodeLiftedExpr::Binary { op, left, right } => format!(
                "({} {} {})",
                self.render_lifted_expr_with_context(left, names),
                render_lifted_binary_op(*op),
                self.render_lifted_expr_with_context(right, names)
            ),
            _ => render_lifted_expr_with_names(expr, names),
        }
    }

    fn render_conditional_statement_with_context(
        &self,
        name: &str,
        condition: &PcodeLiftedExpr,
        names: &PcodeNameMap,
    ) -> String {
        let condition = self.render_lifted_expr_with_context(condition, names);
        match name {
            "If" | "IfBlock" => format!("If {condition} Then"),
            "ElseIfBlock" => format!("ElseIf {condition} Then"),
            "LbIf" => format!("#If {condition} Then"),
            "LbElseIf" => format!("#ElseIf {condition} Then"),
            "DoWhile" => format!("Do While {condition}"),
            "DoUntil" => format!("Do Until {condition}"),
            "LoopWhile" => format!("Loop While {condition}"),
            "LoopUntil" => format!("Loop Until {condition}"),
            _ => format!("{name} {condition}"),
        }
    }

    fn typeof_type_name(&self, value: u32, names: &PcodeNameMap) -> String {
        let object_ref = (value >> 16) as u16;
        if let Some(name) = self.declaration_context.object_ref_type_name(
            object_ref,
            names,
            self.big_endian,
            self.is_64bit,
        ) {
            return name;
        }
        typeof_type_name(value)
    }

    pub fn render_execution_preview_with_context(
        &self,
        procedure_names: &[PcodeProcedureName<'_>],
        names: &PcodeNameMap,
    ) -> String {
        self.render_execution_preview_with_context_and_call_targets(
            procedure_names,
            procedure_names,
            names,
        )
    }

    pub fn render_execution_preview_with_context_and_call_targets(
        &self,
        procedure_names: &[PcodeProcedureName<'_>],
        call_target_names: &[PcodeProcedureName<'_>],
        names: &PcodeNameMap,
    ) -> String {
        let mut output = String::new();
        for record in self.execution_trace_with_context_and_call_targets(
            procedure_names,
            call_target_names,
            names,
        ) {
            output.push_str(&record.render());
            output.push('\n');
        }
        output
    }

    pub fn render_execution_preview_with_procedure_contexts_and_call_targets(
        &self,
        procedure_contexts: &[PcodeProcedureContext<'_>],
        call_target_names: &[PcodeProcedureName<'_>],
        names: &PcodeNameMap,
    ) -> String {
        let mut output = String::new();
        for record in self
            .runtime_operations_with_procedure_contexts_and_call_targets(
                procedure_contexts,
                call_target_names,
                names,
            )
            .into_iter()
            .map(|operation| operation.trace_record())
        {
            output.push_str(&record.render());
            output.push('\n');
        }
        output
    }

    pub fn execution_trace_with_context(
        &self,
        procedure_names: &[PcodeProcedureName<'_>],
        names: &PcodeNameMap,
    ) -> Vec<PcodeExecutionTraceRecord> {
        self.execution_trace_with_context_and_call_targets(procedure_names, procedure_names, names)
    }

    pub fn execution_trace_with_context_and_call_targets(
        &self,
        procedure_names: &[PcodeProcedureName<'_>],
        call_target_names: &[PcodeProcedureName<'_>],
        names: &PcodeNameMap,
    ) -> Vec<PcodeExecutionTraceRecord> {
        self.runtime_operations_with_context_and_call_targets(
            procedure_names,
            call_target_names,
            names,
        )
        .into_iter()
        .map(|operation| operation.trace_record())
        .collect()
    }

    pub fn runtime_operations_with_context(
        &self,
        procedure_names: &[PcodeProcedureName<'_>],
        names: &PcodeNameMap,
    ) -> Vec<PcodeRuntimeOperation> {
        self.runtime_operations_with_context_and_call_targets(
            procedure_names,
            procedure_names,
            names,
        )
    }

    pub fn runtime_operations_with_context_and_call_targets(
        &self,
        procedure_names: &[PcodeProcedureName<'_>],
        call_target_names: &[PcodeProcedureName<'_>],
        names: &PcodeNameMap,
    ) -> Vec<PcodeRuntimeOperation> {
        let procedure_contexts = pcode_contexts_from_names(procedure_names);
        self.runtime_operations_with_procedure_contexts_and_call_targets(
            &procedure_contexts,
            call_target_names,
            names,
        )
    }

    pub fn render_lifted_ir(&self) -> String {
        self.render_lifted_ir_with_context(&PcodeNameMap::default())
    }

    pub fn render_lifted_ir_with_context(&self, names: &PcodeNameMap) -> String {
        let names = self.with_module_constructor_types(names);
        let mut output = String::new();
        output.push_str(&format!("module: {}\n", self.module_name));
        output.push_str(&format!("kind: {}\n", self.module_kind));
        output.push_str(&format!("stream: {}\n\n", self.stream_name));
        for line in self.lift_lines() {
            output.push_str(&format!("Line #{}:\n", line.index));
            if line.statements.is_empty() {
                output.push_str("    <blank>\n");
                continue;
            }
            let mut rendered = Vec::new();
            let mut pending_for_variable = None::<String>;
            let mut index = 0usize;
            while index < line.statements.len() {
                if let Some((rendered_statement, consumed)) =
                    render_print_file_statement(&line.statements, index, &names)
                {
                    rendered.push(rendered_statement);
                    pending_for_variable = None;
                    index += consumed;
                    continue;
                }
                let statement = &line.statements[index];
                if let PcodeLiftedStatement::StackOperands { name, operands } = statement
                    && *name == "EndForVariable"
                {
                    pending_for_variable = render_end_for_variable_operand(operands, &names);
                    index += 1;
                    continue;
                }
                if is_hidden_lifted_ir_marker(statement) {
                    index += 1;
                    continue;
                }
                if is_redim_implicit_marker_tail(&line.statements, index) {
                    index += 1;
                    continue;
                }
                let rendered_statement =
                    if let PcodeLiftedStatement::StackOperands { name, operands } = statement {
                        render_for_control_statement(
                            name,
                            operands,
                            &names,
                            pending_for_variable.as_deref(),
                        )
                    } else {
                        None
                    }
                    .unwrap_or_else(|| {
                        self.render_lifted_statement_with_context(statement, &names)
                    });
                rendered.push(rendered_statement);
                pending_for_variable = None;
                index += 1;
            }
            if rendered.is_empty() {
                output.push_str("    <blank>\n");
                continue;
            }
            for statement in rendered {
                output.push_str(&format!("    {statement}\n"));
            }
        }
        output
    }
}
fn instruction_count(lines: &[PcodeLine]) -> usize {
    lines.iter().map(|line| line.instructions.len()).sum()
}
