use std::collections::BTreeMap;

use crate::array_state::PcodeArrayStates;
use crate::host_api::{is_known_pcode_automation_prog_id, normalize_pcode_runtime_call_name};
use crate::input::{PcodeProcedureContext, PcodeProcedureName};
use crate::model::{PcodeAssignmentKind, PcodeLiftedExpr};
use crate::name_map::PcodeNameMap;
use crate::rendering::render_identifier;
use crate::runtime_model::PcodeRuntimeScalar;
use crate::value_state::{
    PcodeStringState, pcode_runtime_call_expr_args, pcode_runtime_call_expr_callee,
};
use crate::wmi::pcode_wmi_moniker_object_type;
use crate::{
    PcodeStringFunctionSummary, evaluate_pcode_runtime_i64, evaluate_pcode_runtime_string_expr,
    evaluate_pcode_runtime_string_expr_with_arrays, pcode_expr_identifier_id,
    render_pcode_native_assignment_call, render_pcode_preview_arg_for_member,
    render_pcode_preview_expr, render_pcode_preview_targeted_member,
};

pub(crate) fn pcode_assignment_allows_object_state(assignment: PcodeAssignmentKind) -> bool {
    matches!(
        assignment,
        PcodeAssignmentKind::Set | PcodeAssignmentKind::SetOrSt
    )
}

pub(crate) fn pcode_contexts_from_names<'a>(
    procedure_names: &'a [PcodeProcedureName<'a>],
) -> Vec<PcodeProcedureContext<'a>> {
    procedure_names
        .iter()
        .map(|procedure| PcodeProcedureContext {
            name: procedure.name,
            kind: procedure.kind,
            parameters: Vec::new(),
        })
        .collect()
}

pub(crate) fn pcode_call_target_contexts<'a>(
    procedure_contexts: &'a [PcodeProcedureContext<'a>],
    call_target_names: &'a [PcodeProcedureName<'a>],
) -> Vec<PcodeProcedureContext<'a>> {
    call_target_names
        .iter()
        .map(|target| {
            procedure_contexts
                .iter()
                .find(|context| {
                    context.name.eq_ignore_ascii_case(target.name)
                        && context.kind.eq_ignore_ascii_case(target.kind)
                })
                .cloned()
                .unwrap_or_else(|| PcodeProcedureContext {
                    name: target.name,
                    kind: target.kind,
                    parameters: Vec::new(),
                })
        })
        .collect()
}

pub(crate) fn seed_pcode_declared_parameter_object_states(
    procedure: &PcodeProcedureContext<'_>,
    names: &PcodeNameMap,
    object_states: &mut BTreeMap<u16, String>,
) {
    for parameter in &procedure.parameters {
        let Some(typ) = parameter.typ else {
            continue;
        };
        let Some(object_type) = pcode_declared_host_object_type(typ) else {
            continue;
        };
        if let Some(id) = names.identifier_id(parameter.name) {
            object_states.insert(id, object_type.to_string());
        }
    }
}

pub(crate) fn pcode_module_me_object_type(module_name: &str) -> Option<&'static str> {
    // In document/workbook class modules, VBA `Me` is the host object for that
    // class. Do not apply this to arbitrary form/class modules; their `Me`
    // methods need separate type evidence.
    //
    // References:
    // - https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/me-keyword
    // - https://learn.microsoft.com/en-us/office/vba/api/word.document.close(method)
    // - https://learn.microsoft.com/en-us/office/vba/api/excel.workbook.close
    match normalize_pcode_runtime_call_name(module_name).as_str() {
        "thisdocument" => Some("Word.Document"),
        "thisworkbook" => Some("Excel.Workbook"),
        _ => None,
    }
}

pub(crate) fn pcode_declared_variable_parts(rendered: &str) -> Option<(&str, &str)> {
    let (name, rest) = rendered.split_once(" As ")?;
    let declared_type = rest
        .strip_prefix("New ")
        .unwrap_or(rest)
        .split_whitespace()
        .next()?;
    Some((name.split_whitespace().next()?, declared_type))
}

pub(crate) fn pcode_declared_host_object_type(typ: &str) -> Option<&'static str> {
    // VBA declarations give direct object provenance for receiver calls. Use
    // only concrete Office/COM library types that this runtime already models;
    // generic `Object`/`Variant` and custom classes stay symbolic.
    //
    // References:
    // - https://learn.microsoft.com/en-us/office/vba/api/overview/excel/object-model
    // - https://learn.microsoft.com/en-us/office/vba/language/reference/visual-basic-add-in-model/objects-visual-basic-add-in-model
    // - https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/filesystemobject-object
    let normalized = normalize_pcode_runtime_call_name(typ);
    match normalized.as_str() {
        "application" | "excel.application" => Some("Excel.Application"),
        "workbook" | "excel.workbook" => Some("Excel.Workbook"),
        "worksheet" | "excel.worksheet" => Some("Excel.Worksheet"),
        "range" | "excel.range" => Some("Excel.Range"),
        "document" | "word.document" => Some("Word.Document"),
        "word.application" => Some("Word.Application"),
        "vbide.vbproject" | "vbproject" | "vbe.vbproject" => Some("VBE.VBProject"),
        "vbide.vbcomponents" | "vbcomponents" | "vbe.vbcomponents" => Some("VBE.VBComponents"),
        "vbide.vbcomponent" | "vbcomponent" | "vbe.vbcomponent" => Some("VBE.VBComponent"),
        "vbide.codemodule" | "codemodule" | "vbe.codemodule" => Some("VBE.CodeModule"),
        "scripting.filesystemobject" | "filesystemobject" => Some("Scripting.FileSystemObject"),
        "scripting.textstream" | "textstream" => Some("Scripting.TextStream"),
        "adodb.connection" => Some("ADODB.Connection"),
        "adodb.stream" => Some("ADODB.Stream"),
        "msxml2.xmlhttp" | "msxml2.xmlhttp.6.0" => Some("MSXML2.XMLHTTP"),
        "msxml2.serverxmlhttp" | "msxml2.serverxmlhttp.6.0" => Some("MSXML2.ServerXMLHTTP"),
        _ => None,
    }
}

pub(crate) fn pcode_create_object_prog_id(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<String> {
    let (id, args) = match expr {
        PcodeLiftedExpr::Call { id, args } | PcodeLiftedExpr::MemberCall { id, args } => {
            (*id, args)
        }
        _ => return None,
    };
    if !pcode_id_is_create_object(id, names) {
        return None;
    }
    if args.len() != 1 {
        return None;
    }
    let prog_id =
        evaluate_pcode_runtime_string_expr(&args[0], string_states, scalar_states, names)?;
    if names.id_has_project_bias_name(id, "CreateObject")
        && !is_known_pcode_automation_prog_id(&prog_id)
    {
        return None;
    }
    Some(prog_id)
}

fn pcode_id_is_create_object(id: u16, names: &PcodeNameMap) -> bool {
    names
        .identifier(id)
        .or_else(|| names.member(id))
        .is_some_and(|callee| {
            names.id_matches_primary_or_project_bias_name(id, callee, "CreateObject")
        })
        || names.id_has_project_bias_name(id, "CreateObject")
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pcode_get_object_source(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> Option<String> {
    let callee = pcode_runtime_call_expr_callee(expr, names)?;
    if normalize_pcode_runtime_call_name(&callee) != "getobject" {
        return None;
    }
    let args = pcode_runtime_call_expr_args(expr)?;
    if args.is_empty() || args.len() > 2 {
        return None;
    }
    // GetObject returns a COM object from an existing file/object instance.
    // The class may be omitted or computed, so keep the object type generic and
    // preserve the source expression instead of inventing a ProgID.
    // Reference: https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/getobject-function
    Some(render_pcode_native_assignment_call(
        &callee,
        expr,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        names,
    ))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pcode_wmi_moniker_object_call(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> Option<(String, String)> {
    let args = match expr {
        PcodeLiftedExpr::Call { args, .. } | PcodeLiftedExpr::MemberCall { args, .. } => args,
        PcodeLiftedExpr::BuiltinCall { name, args }
            if normalize_pcode_runtime_call_name(name) == "getobject" =>
        {
            args
        }
        _ => return None,
    };
    if args.len() != 1 {
        return None;
    }
    let moniker = evaluate_pcode_runtime_string_expr_with_arrays(
        &args[0],
        string_states,
        scalar_states,
        array_states,
        names,
    )?;
    let object_type = pcode_wmi_moniker_object_type(&moniker)?;
    // special case: p-code name metadata can render a WMI `GetObject(...)`
    // moniker acquisition as a misleading standalone helper name. Treat only
    // `winmgmts:` monikers as WMI object acquisition. The decompiled preview
    // still shows the raw name, but the runtime trace uses the real host API.
    // sha256: 2d731e41f45a339c98ade66b22f3412ba5c02b52a190b71f3347bcd12ca1e4e2
    //
    // Reference: https://learn.microsoft.com/en-us/windows/win32/wmisdk/constructing-a-moniker-string
    // Reference: https://learn.microsoft.com/en-us/windows/win32/wmisdk/swbemservices-get
    let rendered_arg = render_pcode_preview_arg_for_member(
        "GetObject",
        &args[0],
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        names,
    );
    Some((
        object_type.to_string(),
        format!("GetObject({rendered_arg})"),
    ))
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pcode_object_returning_member_call(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    object_states: &BTreeMap<u16, String>,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> Option<(String, String)> {
    let (id, target, args) = match expr {
        PcodeLiftedExpr::TargetedMemberCall { id, target, args }
        | PcodeLiftedExpr::DictionaryCall { id, target, args } => (*id, target.as_ref(), args),
        _ => return None,
    };
    let member = names
        .member(id)
        .or_else(|| names.identifier(id))
        .map(str::to_string)
        .unwrap_or_else(|| render_identifier(id, names));
    let receiver_id = pcode_expr_identifier_id(target)?;
    let receiver_type = object_states.get(&receiver_id)?;
    let member = pcode_normalize_object_returning_member(receiver_type, id, &member, args, names)
        .unwrap_or(member);
    let return_type = pcode_known_object_return_type(
        receiver_type,
        &member,
        args,
        string_states,
        scalar_states,
        names,
    )?;
    let source = render_pcode_preview_targeted_member(
        &member,
        target,
        args,
        string_states,
        scalar_states,
        array_states,
        object_states,
        string_function_summaries,
        names,
    );
    Some((return_type.to_string(), source))
}

fn pcode_known_object_return_type(
    receiver_type: &str,
    member: &str,
    args: &[PcodeLiftedExpr],
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> Option<&'static str> {
    let receiver_type = normalize_pcode_runtime_call_name(receiver_type);
    let member = normalize_pcode_runtime_call_name(member);
    match (receiver_type.as_str(), member.as_str()) {
        // Microsoft Scripting Runtime FileSystemObject methods return TextStream
        // objects. This is regular COM/VBA behavior and is needed to keep later
        // `.ReadAll`, `.Write`, and `.Close` receiver calls tied to the object
        // returned by `OpenTextFile` / `CreateTextFile`.
        // Reference: https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/opentextfile-method
        // Reference: https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/createtextfile-method
        ("scripting.filesystemobject", "opentextfile" | "createtextfile") => {
            Some("Scripting.TextStream")
        }
        // Outlook.Application.CreateItem(0) creates a MailItem. Keep this
        // narrow to the observed `olMailItem` value instead of pretending to
        // model the whole Outlook object model.
        // Reference: https://learn.microsoft.com/en-us/office/vba/api/outlook.application.createitem
        ("outlook.application", "createitem")
            if args.len() == 1
                && pcode_is_outlook_mail_item_constant(
                    &args[0],
                    string_states,
                    scalar_states,
                    names,
                ) =>
        {
            Some("Outlook.MailItem")
        }
        // WMI SWbemServices.Get returns a class/object handle for the requested
        // class path. Keep this to observed malware-relevant Win32 classes.
        // Reference: https://learn.microsoft.com/en-us/windows/win32/wmisdk/swbemservices-get
        // Reference: https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/win32-process
        // Reference: https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/win32-processstartup
        ("wmi.service", "get") => {
            let class_name = args.first().and_then(|arg| {
                evaluate_pcode_runtime_string_expr(arg, string_states, scalar_states, names)
            })?;
            match class_name.to_ascii_lowercase().as_str() {
                "win32_process" => Some("WMI.Win32_Process"),
                "win32_processstartup" => Some("WMI.Win32_ProcessStartup"),
                _ => None,
            }
        }
        // VBE code-model members are host objects used by self-modifying VBA.
        // Keep this to object-returning members so later mutating calls such as
        // `InsertLines`, `DeleteLines`, `Import`, and `Remove` can be classified
        // by receiver type instead of by method name alone.
        //
        // References:
        // - https://learn.microsoft.com/en-us/office/vba/language/reference/visual-basic-add-in-model/properties-visual-basic-add-in-model
        // - https://learn.microsoft.com/en-us/office/vba/language/reference/visual-basic-add-in-model/objects-visual-basic-add-in-model
        ("vbe.vbproject", "vbcomponents") if args.is_empty() => Some("VBE.VBComponents"),
        ("vbe.vbproject", "vbcomponents") => Some("VBE.VBComponent"),
        ("vbe.vbcomponents", "item" | "add") => Some("VBE.VBComponent"),
        ("vbe.vbcomponent", "codemodule") => Some("VBE.CodeModule"),
        _ => None,
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn pcode_known_host_object_expr(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    array_states: &PcodeArrayStates,
    string_function_summaries: &BTreeMap<String, PcodeStringFunctionSummary>,
    names: &PcodeNameMap,
) -> Option<(String, String)> {
    let source = render_pcode_preview_expr(
        expr,
        string_states,
        scalar_states,
        array_states,
        string_function_summaries,
        names,
    );
    let normalized = normalize_pcode_runtime_call_name(&source);
    let object_type = pcode_known_host_object_expr_type(&normalized)?;
    Some((object_type.to_string(), source))
}

pub(crate) fn pcode_known_host_object_expr_type(normalized: &str) -> Option<&'static str> {
    // Office/VBE object expressions are common bridge points between p-code and
    // the host document model. These are direct object-model roots or member
    // chains, not arbitrary receiver-name guesses.
    //
    // References:
    // - https://learn.microsoft.com/en-us/office/vba/api/excel.application(object)
    // - https://learn.microsoft.com/en-us/office/vba/api/word.application
    // - https://learn.microsoft.com/en-us/office/vba/language/reference/visual-basic-add-in-model/objects-visual-basic-add-in-model
    if pcode_known_host_object_expr_is_scalar_terminal(normalized) {
        return None;
    }
    if normalized.contains('&') || normalized.starts_with("application.match(") {
        return None;
    }
    if normalized.ends_with(".vbproject") || normalized.contains(".vbproject.") {
        if normalized.ends_with(".codemodule") {
            return Some("VBE.CodeModule");
        }
        if normalized.ends_with(".vbcomponents") {
            return Some("VBE.VBComponents");
        }
        if normalized.contains(".vbcomponents(") {
            return Some("VBE.VBComponent");
        }
        return Some("VBE.VBProject");
    }
    if normalized.ends_with(".codemodule") {
        return Some("VBE.CodeModule");
    }
    if normalized == "application"
        || normalized == "excel.application"
        || normalized.starts_with("getobject(\"excel.application\")")
        || normalized.starts_with("createobject(\"excel.application\")")
    {
        return Some("Excel.Application");
    }
    if normalized == "word.application"
        || normalized.starts_with("getobject(\"word.application\")")
        || normalized.starts_with("createobject(\"word.application\")")
    {
        return Some("Word.Application");
    }
    if normalized == "activecell"
        || normalized == "selection"
        || normalized.starts_with("range(")
        || normalized.starts_with("cells(")
        || normalized.starts_with("rows(")
        || normalized.starts_with("columns(")
        || normalized.contains(".range(")
        || normalized.contains(".cells(")
        || normalized.contains(".rows(")
        || normalized.contains(".columns(")
        || normalized.ends_with(".currentregion")
        || normalized.ends_with(".offset")
        || normalized.contains(".offset(")
        || normalized.ends_with(".resize")
        || normalized.contains(".resize(")
        || normalized.ends_with(".end")
        || normalized.contains(".end(")
        || normalized.ends_with(".find")
        || normalized.contains(".find(")
    {
        return Some("Excel.Range");
    }
    if normalized == "activesheet"
        || normalized.starts_with("worksheets(")
        || normalized.starts_with("sheets(")
        || normalized.contains(".sheets(")
        || normalized.contains(".worksheets(")
        || normalized.ends_with(".activesheet")
    {
        return Some("Excel.Worksheet");
    }
    if normalized == "thisworkbook"
        || normalized == "activeworkbook"
        || normalized.starts_with("workbooks(")
        || normalized.ends_with(".activeworkbook")
    {
        return Some("Excel.Workbook");
    }
    if normalized == "activedocument"
        || normalized == "thisdocument"
        || normalized == "normaltemplate"
        || normalized.starts_with("documents(")
    {
        return Some("Word.Document");
    }
    None
}

fn pcode_known_host_object_expr_is_scalar_terminal(normalized: &str) -> bool {
    let terminal = normalized
        .rsplit_once('.')
        .map(|(_, member)| member)
        .unwrap_or(normalized);
    matches!(
        terminal,
        "value"
            | "value2"
            | "text"
            | "caption"
            | "count"
            | "countoflines"
            | "row"
            | "column"
            | "columns.count"
            | "rows.count"
            | "filefilter"
            | "name"
            | "path"
            | "fullname"
            | "address"
            | "selcells"
            | "loopa.count"
    ) || normalized.ends_with(".count")
        || normalized.ends_with(".row")
        || normalized.ends_with(".column")
        || normalized.ends_with(".value")
        || normalized.ends_with(".value2")
        || normalized.ends_with(".text")
}

pub(crate) fn pcode_normalize_object_returning_member(
    receiver_type: &str,
    member_id: u16,
    member: &str,
    args: &[PcodeLiftedExpr],
    names: &PcodeNameMap,
) -> Option<String> {
    let receiver_type = normalize_pcode_runtime_call_name(receiver_type);
    // special case: some VBA7 p-code projects need an alternate `_VBA_PROJECT`
    // identifier bias to recover `FileSystemObject.CreateTextFile(...)` from
    // a misleading primary member name. Normalize only for a proven
    // FileSystemObject receiver, an alternate exact method name, and the
    // documented CreateTextFile argument shape `(filename, overwrite?, unicode?)`.
    // sha256: 2d731e41f45a339c98ade66b22f3412ba5c02b52a190b71f3347bcd12ca1e4e2
    //
    // Reference: https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/createtextfile-method
    if receiver_type == "scripting.filesystemobject"
        && names.id_matches_primary_or_project_bias_name(member_id, member, "CreateTextFile")
    {
        return (1..=3)
            .contains(&args.len())
            .then(|| "CreateTextFile".to_string());
    }
    None
}

fn pcode_is_outlook_mail_item_constant(
    expr: &PcodeLiftedExpr,
    string_states: &BTreeMap<u16, PcodeStringState>,
    scalar_states: &BTreeMap<u16, PcodeRuntimeScalar>,
    names: &PcodeNameMap,
) -> bool {
    if evaluate_pcode_runtime_i64(expr, string_states, scalar_states, names) == Some(0) {
        return true;
    }
    let Some(id) = pcode_expr_identifier_id(expr) else {
        return false;
    };
    names
        .identifier(id)
        .or_else(|| names.member(id))
        .is_some_and(|name| name.eq_ignore_ascii_case("olMailItem"))
}
