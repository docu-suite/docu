use crate::semantics::{
    FunctionSpec, canonical_function_name, function_spec, resolve_function_name,
    resolve_function_name_details,
};

#[test]
fn aliases_resolve_to_canonical_specs() {
    let spec = function_spec("_xlfn.concat").unwrap();
    assert_eq!(spec.name(), "CONCATENATE");
    assert!(spec.accepts_arity(2));

    let unicode = function_spec("_xlfn.unicode").unwrap();
    assert_eq!(unicode.name(), "UNICODE");
    assert!(unicode.accepts_arity(1));

    let iferror = function_spec("_xlfn.iferror").unwrap();
    assert_eq!(iferror.name(), "IFERROR");
    assert!(iferror.accepts_arity(2));
}

#[test]
fn localized_function_aliases_resolve_to_canonical_specs() {
    assert_eq!(canonical_function_name("СЛУЧМЕЖДУ"), "СЛУЧМЕЖДУ");

    for name in ["случмежду", "ZUFALLSBEREICH", "ALEATORIO.ENTRE"] {
        let resolved = resolve_function_name(name);
        assert_eq!(resolved.as_str(), "RANDBETWEEN", "{name}");
        let spec = function_spec(name).unwrap();
        assert_eq!(spec.name(), "RANDBETWEEN", "{name}");
        assert!(spec.accepts_arity(2), "{name}");
    }

    let resolved = resolve_function_name_details("СЛУЧМЕЖДУ");
    assert_eq!(resolved.canonical(), "RANDBETWEEN");
    assert!(resolved.alias_languages().contains(&"ru"));
}

#[test]
fn localized_names_are_case_insensitive_without_overriding_english() {
    for name in ["neliöjuuri.pii", "WurzelPi", "кореньпи"] {
        assert_eq!(resolve_function_name(name).as_str(), "SQRTPI");
    }
    let english = resolve_function_name_details("sum");
    assert_eq!(english.canonical(), "SUM");
    assert!(english.alias_languages().is_empty());
    assert_eq!(resolve_function_name("KIERROS").as_str(), "KIERROS");
}

#[test]
fn localized_names_use_the_same_internal_aliases_as_english() {
    for (localized, english) in [("TEXTKETTE", "CONCAT"), ("PLAFOND", "CEILING")] {
        assert_eq!(
            resolve_function_name(localized),
            resolve_function_name(english)
        );
        assert_eq!(
            function_spec(localized).unwrap().name(),
            function_spec(english).unwrap().name()
        );
        assert!(
            !resolve_function_name_details(localized)
                .alias_languages()
                .is_empty()
        );
    }
}

#[test]
fn localized_compatibility_names_do_not_become_modern_functions() {
    assert_eq!(resolve_function_name("LOI.BETA").as_str(), "BETADIST");
    assert_eq!(resolve_function_name("LOI.BETA.N").as_str(), "BETA.DIST");
    assert_eq!(function_spec("LOI.BETA").unwrap().name(), "BETADIST");
}

#[test]
fn known_unhandled_macro_commands_have_specs() {
    for name in [
        "WAIT",
        "FREAD",
        "FCLOSE",
        "FILE.DELETE",
        "WORKBOOK.HIDE",
        "COUNTIF",
        "CHECK.COMMAND",
        "INPUT",
        "REFTEXT",
        "TEXTREF",
        "GET.NOTE",
        "NOTE",
        "ACTIVATE",
        "ACTIVATE.NEXT",
        "ADD.COMMAND",
        "ADD.LIST.ITEM",
        "ASSIGN.TO.OBJECT",
        "BEEP",
        "BREAK",
        "BRING.TO.FRONT",
        "CALCULATE.DOCUMENT",
        "CALLER",
        "CANCEL.COPY",
        "CELL",
        "CHOOSE",
        "CLEAR",
        "CLOSE.ALL",
        "COLUMNS",
        "COPY",
        "CREATE.OBJECT",
        "CUMIPMT",
        "CUT",
        "DELETE.NAME",
        "EDIT.COLOR",
        "EDIT.DELETE",
        "EDATE",
        "FILE.CLOSE",
        "FILTER",
        "FORMAT.NUMBER",
        "FORMAT.TEXT",
        "FORMULA.GOTO",
        "FORMULA.REPLACE",
        "FREEZE.PANES",
        "FREADLN",
        "GET.OBJECT",
        "HOUR",
        "IFERROR",
        "INSERT",
        "ISNA",
        "LAST.ERROR",
        "LOOKUP",
        "MINUTE",
        "MONTH",
        "OBJECT.PROTECTION",
        "OCT2DEC",
        "ON.SHEET",
        "OPEN.DIALOG",
        "PASTE",
        "PASTE.SPECIAL",
        "PRINT",
        "PRESS.TOOL",
        "PROPER",
        "PROTECT.DOCUMENT",
        "REPLACE",
        "REMOVE.PAGE.BREAK",
        "ROW.HEIGHT",
        "SAVE",
        "SAVE.AS",
        "SAVE.DIALOG",
        "SECOND",
        "SELECT.LAST.CELL",
        "SELECTION",
        "SET.PAGE.BREAK",
        "SHOW.DIALOG",
        "SIN",
        "SORT",
        "STEP",
        "SUBSTITUTE",
        "TEXT.BOX",
        "TODAY",
        "UNREGISTER",
        "UPPER",
        "VLOOKUP",
        "VOLATILE",
        "WINDOW.MAXIMIZE",
        "WINDOW.RESTORE",
        "WINDOW.SIZE",
        "WINDOW.TITLE",
        "WORKBOOK.DELETE",
        "WORKGROUP",
        "XIRR",
        "YEAR",
        "ZOOM",
    ] {
        assert!(function_spec(name).is_some(), "{name}");
    }
}

#[test]
fn legacy_biff_table_functions_have_specs() {
    // Names in this group are present in the local BIFF FTAB/CETAB metadata
    // (`function_inventory.rs`). They may still fall back to generic evaluation,
    // but they should not be diagnosed as unknown Excel function names.
    for name in [
        "CALLER",
        "CELL",
        "CHOOSE",
        "COLUMNS",
        "CREATE.OBJECT",
        "CUMIPMT",
        "EDATE",
        "FREADLN",
        "GET.OBJECT",
        "HOUR",
        "IFERROR",
        "ISNA",
        "LAST.ERROR",
        "LOOKUP",
        "MINUTE",
        "MONTH",
        "OCT2DEC",
        "PRESS.TOOL",
        "PROPER",
        "REPLACE",
        "SECOND",
        "SELECTION",
        "SIN",
        "STEP",
        "SUBSTITUTE",
        "TEXT.BOX",
        "TODAY",
        "UNREGISTER",
        "UPPER",
        "VLOOKUP",
        "VOLATILE",
        "XIRR",
        "YEAR",
    ] {
        let spec = function_spec(name).unwrap();
        assert!(spec.accepts_arity(spec.min_args()), "{name}");
        if let Some(max) = spec.max_args() {
            assert!(spec.accepts_arity(max), "{name}");
        }
    }

    for name in [
        "ACTIVATE",
        "ACTIVATE.NEXT",
        "ADD.LIST.ITEM",
        "ASSIGN.TO.OBJECT",
        "BEEP",
        "BRING.TO.FRONT",
        "CALCULATE.DOCUMENT",
        "CANCEL.COPY",
        "CLEAR",
        "CLOSE.ALL",
        "COPY",
        "CUT",
        "DELETE.NAME",
        "EDIT.COLOR",
        "EDIT.DELETE",
        "FILE.CLOSE",
        "FILTER",
        "FORMAT.NUMBER",
        "FORMAT.TEXT",
        "FORMULA.GOTO",
        "FORMULA.REPLACE",
        "FREEZE.PANES",
        "INSERT",
        "OBJECT.PROTECTION",
        "ON.SHEET",
        "OPEN.DIALOG",
        "PASTE",
        "PASTE.SPECIAL",
        "PRINT",
        "PROTECT.DOCUMENT",
        "REMOVE.PAGE.BREAK",
        "ROW.HEIGHT",
        "SAVE",
        "SAVE.AS",
        "SELECT.LAST.CELL",
        "SET.PAGE.BREAK",
        "SHOW.DIALOG",
        "SORT",
        "WINDOW.MAXIMIZE",
        "WINDOW.RESTORE",
        "WINDOW.SIZE",
        "WINDOW.TITLE",
        "WORKBOOK.DELETE",
        "WORKGROUP",
        "ZOOM",
    ] {
        assert!(function_spec(name).is_some(), "{name}");
    }

    let beep = function_spec("BEEP").unwrap();
    assert!(beep.accepts_arity(0));
    assert!(beep.accepts_arity(1));
}

#[test]
fn formula_macro_commands_allow_optional_target_arguments() {
    // `xlrd2.formula` CETAB metadata records these macro commands as
    // accepting 0..2 arguments; source formulas often omit the target and
    // apply the generated text to the current selection.
    for name in ["FORMULA", "FORMULA.FILL", "FORMULA.ARRAY"] {
        let spec = function_spec(name).unwrap();
        assert!(spec.accepts_arity(0), "{name}");
        assert!(spec.accepts_arity(1), "{name}");
        assert!(spec.accepts_arity(2), "{name}");
        assert!(!spec.accepts_arity(3), "{name}");
    }
}

#[test]
fn workbook_commands_use_bounded_cetab_arity() {
    // `xlrd2.formula` CETAB metadata records `OPEN` as 0..17 arguments and
    // `NEW` as 0..3 arguments. Keep these bounded even though handlers only
    // emulate deterministic success.
    let open = function_spec("OPEN").unwrap();
    assert!(open.accepts_arity(0));
    assert!(open.accepts_arity(17));
    assert!(!open.accepts_arity(18));

    let new = function_spec("NEW").unwrap();
    assert!(new.accepts_arity(0));
    assert!(new.accepts_arity(3));
    assert!(!new.accepts_arity(4));
}

#[test]
fn selected_dialog_and_search_commands_use_cetab_arity() {
    // `xlrd2.formula` records `INPUT` as 1..7 arguments and
    // `FORMULA.FIND` as 0..12 arguments.
    let input = function_spec("INPUT").unwrap();
    assert!(!input.accepts_arity(0));
    assert!(input.accepts_arity(1));
    assert!(input.accepts_arity(7));
    assert!(!input.accepts_arity(8));

    let formula_find = function_spec("FORMULA.FIND").unwrap();
    assert!(formula_find.accepts_arity(0));
    assert!(formula_find.accepts_arity(12));
    assert!(!formula_find.accepts_arity(13));
}

#[test]
fn reference_text_commands_use_ftab_arity() {
    // BIFF FTAB metadata records `REFTEXT` and `TEXTREF` with two argument
    // slots. The second argument controls reference style and is often
    // omitted in XLM formulas.
    for name in ["REFTEXT", "TEXTREF"] {
        let spec = function_spec(name).unwrap();
        assert!(spec.accepts_arity(1), "{name}");
        assert!(spec.accepts_arity(2), "{name}");
        assert!(!spec.accepts_arity(3), "{name}");
    }
}

#[test]
fn note_commands_use_cetab_arity() {
    // `xlrd2.formula` CETAB metadata records `GET.NOTE` as 0..3 arguments
    // and `NOTE` as 0..4 arguments.
    let get_note = function_spec("GET.NOTE").unwrap();
    assert!(get_note.accepts_arity(0));
    assert!(get_note.accepts_arity(3));
    assert!(!get_note.accepts_arity(4));

    let note = function_spec("NOTE").unwrap();
    assert!(note.accepts_arity(0));
    assert!(note.accepts_arity(4));
    assert!(!note.accepts_arity(5));
}

#[test]
fn define_name_uses_cetab_arity() {
    // `DEFINE.NAME` is a CETAB macro command, separate from worksheet
    // `SET.NAME`. BIFF `PtgFuncVar` stores real seven-argument calls for it.
    let define = function_spec("DEFINE.NAME").unwrap();
    assert!(define.accepts_arity(1));
    assert!(define.accepts_arity(7));
    assert!(!define.accepts_arity(8));

    let set_name = function_spec("SET.NAME").unwrap();
    assert!(set_name.accepts_arity(2));
    assert!(!set_name.accepts_arity(7));
}

#[test]
fn arity_text_describes_fixed_and_open_ranges() {
    assert_eq!(
        FunctionSpec {
            name: "X",
            min_args: 2,
            max_args: Some(2),
        }
        .arity_text(),
        "2"
    );
    assert_eq!(
        FunctionSpec {
            name: "X",
            min_args: 1,
            max_args: None,
        }
        .arity_text(),
        "1.."
    );
}
