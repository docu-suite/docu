use crate::runtime_model::PcodeRuntimeOperationKind;

pub(crate) fn is_known_pcode_automation_prog_id(prog_id: &str) -> bool {
    matches!(
        normalize_pcode_runtime_call_name(prog_id).as_str(),
        "scripting.filesystemobject"
            | "scripting.dictionary"
            | "adodb.connection"
            | "adodb.stream"
            | "msxml2.xmlhttp"
            | "msxml2.xmlhttp.6.0"
            | "msxml2.serverxmlhttp"
            | "msxml2.serverxmlhttp.6.0"
            | "wscript.shell"
            | "shell.application"
            | "outlook.application"
            | "excel.application"
            | "word.application"
            | "powerpoint.application"
    )
}

pub(crate) fn rendered_pcode_call_callee(text: &str) -> Option<&str> {
    let (callee, _args) = text.split_once('(')?;
    let callee = callee.trim();
    if callee.is_empty()
        || callee.contains('.')
        || callee.contains('!')
        || callee.contains(' ')
        || callee.starts_with("new ")
    {
        return None;
    }
    Some(callee)
}

pub(crate) fn pcode_call_operation(
    callee: &str,
    arg_count: usize,
    text: String,
) -> PcodeRuntimeOperationKind {
    let rendered_callee = rendered_pcode_call_callee(&text).unwrap_or(text.as_str());
    let normalized_text = text.trim_start().to_ascii_lowercase();
    let rendered_is_receiver_call = (rendered_callee.contains('.')
        || normalized_text.starts_with("createobject(") && normalized_text.contains(")."))
        && !callee.contains('.')
        && !callee.contains('!');
    if (!rendered_is_receiver_call && is_pcode_host_action_callee(callee, Some(arg_count)))
        || rendered_call_looks_like_declared_dll_call(&text, arg_count)
        || rendered_call_looks_like_vbe_code_model_read(&text)
        || rendered_call_looks_like_known_object_host_action(&text)
    {
        PcodeRuntimeOperationKind::HostAction { text }
    } else {
        PcodeRuntimeOperationKind::CallEvaluation { text }
    }
}

pub(crate) fn rendered_call_looks_like_known_object_host_action(text: &str) -> bool {
    let normalized = text.to_ascii_lowercase();
    let normalized_start = normalized.trim_start();
    // Keep these receiver-qualified so same-named local helpers are not promoted
    // merely because they use a host-looking method name.
    //
    // ADODB.Stream, Scripting.TextStream, and MSXML HTTP methods are external
    // object mutations, file interactions, or network interactions.
    // Reference: https://learn.microsoft.com/en-us/sql/ado/reference/ado-api/stream-object-ado
    // Reference: https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/textstream-object
    // Reference: https://learn.microsoft.com/en-us/previous-versions/windows/desktop/ms759148(v=vs.85)
    if [
        "[adodb.stream].write(",
        "[adodb.stream].writetext(",
        "[adodb.stream].loadfromfile(",
        "[scripting.textstream].write(",
        "[scripting.textstream].writeline(",
        "[microsoft.xmlhttp].open(",
        "[microsoft.xmlhttp].send",
        "[microsoft.xmlhttp].setrequestheader(",
        "[msxml2.xmlhttp].open(",
        "[msxml2.xmlhttp].send",
        "[msxml2.xmlhttp].setrequestheader(",
        "[msxml2.serverxmlhttp].open(",
        "[msxml2.serverxmlhttp].send",
        "[msxml2.serverxmlhttp].setrequestheader(",
    ]
    .iter()
    .any(|needle| normalized.contains(needle))
    {
        return true;
    }
    // Calls through a value returned by `GetObject(...)`, or through an inline
    // `GetObject(...).Member(...)` expression, leave the process via an
    // external COM object even when the exact server cannot be resolved.
    // Reference: https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/getobject-function
    if normalized.contains("[external.com.object].")
        || normalized_start.starts_with("getobject(") && normalized.contains(").")
    {
        return true;
    }
    // Inline CreateObject calls have a host object receiver only when the
    // literal ProgID is one of the documented automation families this runtime
    // models. Dynamic or unknown ProgIDs stay partial until object provenance
    // is recovered elsewhere.
    // Reference: https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/createobject-function
    if let Some(prog_id) = rendered_inline_create_object_prog_id(normalized_start) {
        return is_known_pcode_automation_prog_id(prog_id);
    }
    // WMI Win32_Process.Create spawns a process through the Windows Management
    // Instrumentation provider.
    // Reference: https://learn.microsoft.com/en-us/windows/win32/cimwin32prov/create-method-in-class-win32-process
    if normalized.contains("[wmi.win32_process].create(") {
        return true;
    }
    // Excel/Office object model methods below mutate workbook/UI state or
    // trigger macro execution. They still go through receiver validation below;
    // same-named local helpers must not be promoted only because the method name
    // is host-looking.
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/excel.workbook.runautomacros
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/excel.range.autofilter
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/excel.range.advancedfilter
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/excel.fillformat.solid
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/excel.shape.zorder
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/excel.workbook.followhyperlink
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/excel.application.screenrefresh
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/excel.application.getopenfilename
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/excel.application.getsaveasfilename
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/word.selection.collapse
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/word.selection.wholestory
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/word.selection.goto
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/word.oleformat.doverb
    // Reference: https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/additem-method
    // Reference: https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/hide-method
    // Reference: https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/setfocus-method
    // Reference: https://learn.microsoft.com/en-us/office/vba/api/word.documents.opennorepairdialog
    rendered_call_has_receiver_qualified_host_method(&normalized)
}

pub(crate) fn rendered_inline_create_object_prog_id(normalized: &str) -> Option<&str> {
    let rest = normalized.strip_prefix("createobject(")?;
    let rest = rest.strip_prefix('"')?;
    let end = rest.find('"')?;
    let prog_id = &rest[..end];
    let after = rest[end + 1..].trim_start();
    after.starts_with(").").then_some(prog_id)
}

pub(crate) fn rendered_call_has_receiver_qualified_host_method(normalized: &str) -> bool {
    if !rendered_call_has_known_host_receiver(normalized) {
        return false;
    }
    let Some(receiver) = rendered_receiver_for_host_method(
        normalized,
        pcode_receiver_qualified_host_method_markers(),
    ) else {
        return false;
    };
    rendered_host_receiver_chain_is_trusted(receiver)
}

pub(crate) fn rendered_call_looks_like_vbe_code_model_read(text: &str) -> bool {
    let normalized = text.to_ascii_lowercase();
    let has_code_model_root = rendered_text_has_identifier_token(&normalized, "vbproject")
        || rendered_text_has_identifier_token(&normalized, "vbe")
        || rendered_text_has_identifier_token(&normalized, "vbemodel")
        || rendered_text_has_identifier_token(&normalized, "codemodule")
        || rendered_text_has_identifier_token(&normalized, "codepanes");
    if normalized.contains(".procstartline(") || normalized.contains(".proccountlines(") {
        return has_code_model_root;
    }
    if normalized.contains(".lines(") && normalized.contains(".countoflines") {
        return has_code_model_root;
    }
    has_code_model_root
        && [
            ".codepanes(",
            ".vbcomponents(",
            ".proccountlines(",
            ".procstartline(",
            ".lines(",
        ]
        .iter()
        .any(|needle| normalized.contains(needle))
}

pub(crate) fn rendered_text_has_identifier_token(text: &str, token: &str) -> bool {
    text.split(|ch: char| !(ch.is_ascii_alphanumeric() || ch == '_'))
        .any(|part| part == token)
}

pub(crate) fn is_pcode_host_action_callee(callee: &str, arg_count: Option<usize>) -> bool {
    let trimmed = callee.trim();
    let declared_native_procedure = trimmed.split_once('!').map(|(_, procedure)| procedure);
    let normalized = declared_native_procedure
        .unwrap_or(trimmed)
        .to_ascii_lowercase();
    declared_native_procedure
        .is_some_and(|procedure| is_known_pcode_native_or_host_api(procedure, arg_count))
        || is_pcode_bare_host_action_callee(&normalized)
        || is_pcode_receiver_qualified_host_action_callee(&normalized)
}

pub(crate) fn is_pcode_bare_host_action_callee(normalized: &str) -> bool {
    // Bare names are limited to VBA/runtime statements or functions that are
    // host-facing without needing an object receiver. Object-model methods such
    // as `Add`, `Write`, `Save`, or `Close` must prove a receiver elsewhere,
    // otherwise a local helper with the same name would be expectation-fitted
    // into a host action.
    matches!(
        normalized,
        "shell"
            | "executeexcel4macro"
            | "createobject"
            | "getobject"
            | "callbyname"
            | "msgbox"
            | "inputbox"
            | "doevents"
            | "run"
            | "exec"
            | "sendkeys"
            | "unload"
            | "chdir"
            | "chdrive"
            | "randomize"
            | "filecopy"
            | "kill"
            | "mkdir"
            | "rmdir"
            | "name"
            | "reset"
            | "shellexecute"
    )
}

pub(crate) fn is_pcode_receiver_qualified_host_action_callee(normalized: &str) -> bool {
    normalized.contains('.') && rendered_call_has_receiver_qualified_host_method(normalized)
}

pub(crate) fn pcode_receiver_qualified_host_method_markers() -> &'static [&'static str] {
    &[
        ".add",
        ".run",
        ".exec",
        ".execute",
        ".open",
        ".opentextfile",
        ".createitem",
        ".addfromguid",
        ".save",
        ".saveas",
        ".saveas2",
        ".savecopyas",
        ".savetofile",
        ".copy",
        ".cut",
        ".paste",
        ".pastespecial",
        ".insert",
        ".delete",
        ".clear",
        ".clearcontents",
        ".refresh",
        ".refreshtable",
        ".select",
        ".showalldata",
        ".exclusiveaccess",
        ".protect",
        ".unprotect",
        ".activate",
        ".show",
        ".display",
        ".send",
        ".remove",
        ".removeallitems",
        ".export",
        ".import",
        ".insertlines",
        ".deletelines",
        ".regwrite",
        ".createfolder",
        ".deletefolder",
        ".movefolder",
        ".copyfolder",
        ".deletefile",
        ".movefile",
        ".copyfile",
        ".smallscroll",
        ".largescroll",
        ".filedialog",
        ".print",
        ".write",
        ".writeline",
        ".quit",
        ".close",
        ".hide",
        ".setfocus",
        ".runautomacros",
        ".autofilter",
        ".advancedfilter",
        ".solid",
        ".zorder",
        ".followhyperlink",
        ".screenrefresh",
        ".getopenfilename",
        ".getsaveasfilename",
        ".collapse",
        ".wholestory",
        ".goto",
        ".doverb",
        ".additem",
        ".opennorepairdialog",
    ]
}

pub(crate) fn rendered_receiver_for_host_method<'a>(
    normalized: &'a str,
    method_markers: &[&str],
) -> Option<&'a str> {
    method_markers.iter().find_map(|marker| {
        if let Some(receiver) = normalized.strip_suffix(marker) {
            return Some(receiver.trim_end());
        }
        let call_marker = format!("{marker}(");
        normalized
            .rfind(&call_marker)
            .map(|index| normalized[..index].trim_end())
    })
}

pub(crate) fn rendered_host_receiver_chain_is_trusted(receiver: &str) -> bool {
    if rendered_receiver_contains_known_host_type_annotation(receiver) {
        return true;
    }
    let normalized = receiver.trim_start();
    // Receiver text is already lifted/rendered from p-code. Split only on
    // member dots outside strings and argument lists; otherwise workbook/file
    // names such as `Windows("Book1.xls").Activate` are misclassified.
    let chain = rendered_receiver_member_chain(normalized);
    let Some((root, rest)) = chain.split_first() else {
        return false;
    };
    if rest.is_empty() {
        return rendered_root_is_known_host_object(root);
    }
    if !rendered_root_is_known_host_object(root) {
        return false;
    }
    rest.iter()
        .copied()
        .map(rendered_member_token)
        .all(rendered_intermediate_host_member_is_known)
}

pub(crate) fn rendered_receiver_contains_known_host_type_annotation(receiver: &str) -> bool {
    let normalized = receiver.to_ascii_lowercase();
    pcode_known_host_type_annotations()
        .iter()
        .any(|typ| normalized.contains(typ))
}

pub(crate) fn pcode_known_host_type_annotations() -> &'static [&'static str] {
    &[
        "[adodb.stream]",
        "[adodb.connection]",
        "[msxml2.xmlhttp]",
        "[msxml2.xmlhttp.6.0]",
        "[msxml2.serverxmlhttp]",
        "[msxml2.serverxmlhttp.6.0]",
        "[microsoft.xmlhttp]",
        "[scripting.textstream]",
        "[scripting.filesystemobject]",
        "[wscript.shell]",
        "[shell.application]",
        "[outlook.application]",
        "[outlook.mailitem]",
        "[msforms.userform]",
        "[external.com.object]",
        "[wmi.service]",
        "[wmi.win32_process]",
        "[wmi.win32_processstartup]",
        "[excel.application]",
        "[excel.workbook]",
        "[excel.worksheet]",
        "[excel.range]",
        "[word.application]",
        "[word.document]",
        "[word.oleformat]",
        "[vbe.vbproject]",
        "[vbe.vbcomponents]",
        "[vbe.vbcomponent]",
        "[vbe.codemodule]",
    ]
}

pub(crate) fn rendered_receiver_member_chain(receiver: &str) -> Vec<&str> {
    let mut segments = Vec::new();
    let mut start = 0usize;
    let mut depth = 0usize;
    let mut in_string = false;
    let mut chars = receiver.char_indices().peekable();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '"' => {
                if in_string && chars.peek().is_some_and(|(_, next)| *next == '"') {
                    chars.next();
                } else {
                    in_string = !in_string;
                }
            }
            '(' if !in_string => depth += 1,
            ')' if !in_string => depth = depth.saturating_sub(1),
            '.' if !in_string && depth == 0 => {
                segments.push(receiver[start..index].trim());
                start = index + ch.len_utf8();
            }
            _ => {}
        }
    }
    segments.push(receiver[start..].trim());
    segments
        .into_iter()
        .filter(|segment| !segment.is_empty())
        .collect()
}

pub(crate) fn rendered_root_is_known_host_object(root: &str) -> bool {
    [
        "application",
        "excel.application",
        "word.application",
        "powerpoint.application",
        "activecell",
        "activesheet",
        "activewindow",
        "activeworkbook",
        "thisworkbook",
        "normaltemplate",
        "range",
        "cells",
        "columns",
        "rows",
        "windows",
        "workbooks",
        "worksheets",
        "sheets",
        "selection",
        "shaperange",
        "activedocument",
        "documents",
        "listbox",
        "pivottable",
        "querytable",
        "toolbars",
        "userform",
        "vbproject",
        "vbe",
        "vbemodel",
        "codemodule",
        "codepanes",
        "vbcomponents",
        "acadapp",
    ]
    .iter()
    .any(|prefix| root == *prefix || root.starts_with(&format!("{prefix}(")))
}

pub(crate) fn rendered_member_token(member: &str) -> &str {
    member
        .split_once('(')
        .map(|(name, _)| name)
        .unwrap_or(member)
}

pub(crate) fn rendered_intermediate_host_member_is_known(member: &str) -> bool {
    matches!(
        member,
        "activeworkbook"
            | "activesheet"
            | "attachments"
            | "cells"
            | "codemodule"
            | "codepanes"
            | "columns"
            | "content"
            | "documents"
            | "drawingobjects"
            | "fill"
            | "find"
            | "groupboxes"
            | "listboxes"
            | "names"
            | "oleformat"
            | "range"
            | "references"
            | "rows"
            | "scenarios"
            | "selectedsheets"
            | "sheets"
            | "shapes"
            | "textboxes"
            | "toolbarbuttons"
            | "querytable"
            | "vbcomponents"
            | "vbproject"
            | "windows"
            | "workbooks"
            | "worksheets"
    )
}

pub(crate) fn rendered_call_has_known_host_receiver(normalized: &str) -> bool {
    if !normalized.contains('.') {
        return false;
    }
    let normalized = normalized.trim_start();
    // Generic receiver-qualified method names such as `.Open`, `.Write`, or
    // `.Delete` are host actions only when the receiver itself has host or COM
    // provenance. This keeps local objects/helpers from being promoted merely
    // because their method name is common in Office object models.
    //
    // References:
    // - https://learn.microsoft.com/en-us/office/vba/api/overview/
    // - https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/createobject-function
    // - https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/getobject-function
    rendered_receiver_contains_known_host_type_annotation(normalized)
        || [
            "application.",
            "excel.application.",
            "word.application.",
            "powerpoint.application.",
            "activecell.",
            "activesheet.",
            "activewindow.",
            "activeworkbook.",
            "thisworkbook.",
            "normaltemplate.",
            "columns.",
            "columns(",
            "rows.",
            "rows(",
            "range.",
            "range(",
            "cells.",
            "cells(",
            "windows(",
            "workbooks.",
            "workbooks(",
            "worksheets.",
            "worksheets(",
            "sheets.",
            "sheets(",
            "selection.",
            "shaperange.",
            "activedocument.",
            "documents.",
            "listbox.",
            "pivottable.",
            "querytable.",
            "toolbars.",
            "toolbars(",
            "userform.",
            "vbproject.",
            "vbe.",
            "vbemodel.",
            "codemodule.",
            "codepanes.",
            "vbcomponents.",
            "acadapp.",
        ]
        .iter()
        .any(|prefix| normalized.starts_with(prefix))
}

pub(crate) fn is_pcode_assigned_side_effect_host_action(callee: &str, arg_count: usize) -> bool {
    if !is_pcode_host_action_callee(callee, Some(arg_count)) {
        return false;
    }
    !matches!(
        normalize_pcode_native_procedure_name(callee).as_str(),
        "createobject" | "getobject" | "inputbox" | "filedialog"
    )
}

pub(crate) fn is_known_pcode_native_or_host_api(name: &str, arg_count: Option<usize>) -> bool {
    let normalized = normalize_pcode_native_procedure_name(name);
    let expected_arg_count = match normalized.as_str() {
        "virtualalloc" => Some(4),
        "virtualallocex" => Some(5),
        "virtualprotect" => Some(4),
        "virtualprotectex" => Some(5),
        "writeprocessmemory" => Some(5),
        "createthread" => Some(6),
        "createremotethread" => Some(7),
        "createprocess" | "createprocessa" | "createprocessw" => Some(10),
        "createdirectorya" | "createdirectoryw" => Some(2),
        "gettemppath" | "gettemppatha" | "gettemppathw" => Some(2),
        "gettempfilename" | "gettempfilenamea" | "gettempfilenamew" => Some(4),
        "createfile" | "createfilea" | "createfilew" => Some(7),
        "writefile" => Some(5),
        "openprocess" => Some(3),
        "terminateprocess" => Some(2),
        "closehandle" => Some(1),
        "loadlibrarya" | "loadlibraryw" => Some(1),
        "getprocaddress" => Some(2),
        "rtlmovememory" | "rtlcopymemory" | "rtlfillmemory" => Some(3),
        "memcpy" | "memmove" | "memset" => Some(3),
        "urldownloadtofile" | "urldownloadtofilea" | "urldownloadtofilew" => Some(5),
        "shellexecutea" | "shellexecutew" => Some(6),
        _ => return false,
    };
    arg_count.is_none() || arg_count == expected_arg_count
}

pub(crate) fn pcode_known_native_arg_count(name: &str) -> Option<usize> {
    match normalize_pcode_native_procedure_name(name).as_str() {
        "virtualalloc" => Some(4),
        "virtualallocex" => Some(5),
        "virtualprotect" => Some(4),
        "virtualprotectex" => Some(5),
        "writeprocessmemory" => Some(5),
        "createthread" => Some(6),
        "createremotethread" => Some(7),
        "createprocess" | "createprocessa" | "createprocessw" => Some(10),
        "createdirectorya" | "createdirectoryw" => Some(2),
        "gettemppath" | "gettemppatha" | "gettemppathw" => Some(2),
        "gettempfilename" | "gettempfilenamea" | "gettempfilenamew" => Some(4),
        "createfile" | "createfilea" | "createfilew" => Some(7),
        "writefile" => Some(5),
        "openprocess" => Some(3),
        "terminateprocess" => Some(2),
        "closehandle" => Some(1),
        "loadlibrary" | "loadlibrarya" | "loadlibraryw" => Some(1),
        "getprocaddress" => Some(2),
        "rtlmovememory" | "rtlcopymemory" | "rtlfillmemory" => Some(3),
        "memcpy" | "memmove" | "memset" => Some(3),
        "urldownloadtofile" | "urldownloadtofilea" | "urldownloadtofilew" => Some(5),
        "shellexecutea" | "shellexecutew" => Some(6),
        _ => None,
    }
}

pub(crate) fn pcode_known_native_module_matches(module: &str, procedure: &str) -> bool {
    let module = normalize_pcode_module_name(module);
    match normalize_pcode_runtime_call_name(procedure).as_str() {
        "memcpy" | "memmove" | "memset" => matches!(module.as_str(), "msvcrt" | "ntdll"),
        "rtlmovememory" | "rtlcopymemory" | "rtlfillmemory" => {
            matches!(module.as_str(), "kernel32" | "ntdll")
        }
        "urldownloadtofile" | "urldownloadtofilea" | "urldownloadtofilew" => module == "urlmon",
        "shellexecutea" | "shellexecutew" => module == "shell32",
        _ => matches!(
            module.as_str(),
            "kernel32" | "kernelbase" | "kernel32.dll" | "kernelbase.dll"
        ),
    }
}

pub(crate) fn pcode_known_native_export_for_local_name(
    local_name: &str,
    module: &str,
    arg_count: usize,
) -> Option<String> {
    let normalized = normalize_pcode_runtime_call_name(local_name);
    if pcode_known_native_arg_count(&normalized) == Some(arg_count)
        && pcode_known_native_module_matches(module, &normalized)
    {
        return Some(local_name.to_string());
    }
    for suffix in ["a", "w"] {
        let candidate = format!("{normalized}{suffix}");
        if pcode_known_native_arg_count(&candidate) == Some(arg_count)
            && pcode_known_native_module_matches(module, &candidate)
        {
            return Some(candidate);
        }
    }
    None
}

pub(crate) fn pcode_known_native_export_for_parameter_names(
    module: &str,
    parameters: &[String],
) -> Option<String> {
    if !pcode_known_native_module_matches(module, "VirtualAlloc") {
        return None;
    }
    let names = parameters
        .iter()
        .map(|parameter| normalize_pcode_runtime_call_name(parameter))
        .collect::<Vec<_>>();
    // VBA P-code declaration aliases may be stored under unrelated local names
    // in source-stomped projects. When the export text is not directly usable,
    // bind only complete documented Win32 declaration shapes; arity alone is
    // insufficient because `VirtualAllocEx` and `WriteProcessMemory` both take
    // five arguments.
    //
    // special case: source-stomped p-code can declare neutral helper names
    // whose parameter names still expose the intended Win32 API.
    // sha256: 98fefc24267f4e3e1b1da59c9d1868f446879f2a8d99e63e6300922468880bcd
    match names.as_slice() {
        [
            hprocess,
            lpthreadattributes,
            dwstacksize,
            lpstartaddress,
            lpparameter,
            dwcreationflags,
            lpthreadid,
        ] if hprocess == "hprocess"
            && lpthreadattributes == "lpthreadattributes"
            && dwstacksize == "dwstacksize"
            && lpstartaddress == "lpstartaddress"
            && lpparameter == "lpparameter"
            && dwcreationflags == "dwcreationflags"
            && lpthreadid == "lpthreadid" =>
        {
            Some("CreateRemoteThread".to_string())
        }
        [hprocess, lpaddr, lsize, flallocationtype, flprotect]
            if hprocess == "hprocess"
                && matches!(lpaddr.as_str(), "lpaddr" | "lpaddress")
                && matches!(lsize.as_str(), "lsize" | "dwsize")
                && flallocationtype == "flallocationtype"
                && flprotect == "flprotect" =>
        {
            Some("VirtualAllocEx".to_string())
        }
        [hprocess, ldest, source, length, lengthwrote]
            if hprocess == "hprocess"
                && matches!(ldest.as_str(), "ldest" | "lpbaseaddress")
                && matches!(source.as_str(), "source" | "lpbuffer")
                && matches!(length.as_str(), "length" | "nsize")
                && matches!(
                    lengthwrote.as_str(),
                    "lengthwrote" | "lpnumberofbyteswritten"
                ) =>
        {
            Some("WriteProcessMemory".to_string())
        }
        [
            lpapplicationname,
            lpcommandline,
            lpprocessattributes,
            lpthreadattributes,
            binherithandles,
            dwcreationflags,
            lpenvironment,
            lpcurrentdirectory,
            lpstartupinfo,
            lpprocessinformation,
        ] if lpapplicationname == "lpapplicationname"
            && lpcommandline == "lpcommandline"
            && lpprocessattributes == "lpprocessattributes"
            && lpthreadattributes == "lpthreadattributes"
            && binherithandles == "binherithandles"
            && dwcreationflags == "dwcreationflags"
            && lpenvironment == "lpenvironment"
            && matches!(
                lpcurrentdirectory.as_str(),
                "lpcurrentdirectory" | "lpcurrentdriectory"
            )
            && lpstartupinfo == "lpstartupinfo"
            && lpprocessinformation == "lpprocessinformation" =>
        {
            Some("CreateProcessA".to_string())
        }
        _ => None,
    }
}

pub(crate) fn normalize_pcode_module_name(module: &str) -> String {
    module
        .trim()
        .trim_matches('"')
        .to_ascii_lowercase()
        .trim_end_matches(".dll")
        .to_string()
}

pub(crate) fn rendered_call_looks_like_declared_dll_call(text: &str, arg_count: usize) -> bool {
    let Some((module, rest)) = text.split_once('!') else {
        return false;
    };
    let Some((procedure, _args)) = rest.split_once('(') else {
        return false;
    };
    let module = module.trim();
    let procedure = procedure.trim();
    !module.contains('[')
        && pcode_known_native_arg_count(procedure) == Some(arg_count)
        && pcode_known_native_module_matches(module, procedure)
}

pub(crate) fn normalize_pcode_runtime_call_name(callee: &str) -> String {
    callee.trim().trim_end_matches('$').to_ascii_lowercase()
}

pub(crate) fn normalize_pcode_native_procedure_name(callee: &str) -> String {
    let procedure = callee
        .trim()
        .split_once('!')
        .map(|(_, procedure)| procedure)
        .unwrap_or(callee);
    normalize_pcode_runtime_call_name(procedure)
}
