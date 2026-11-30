use std::time::Duration;

use docu_core::excel::{
    Cell, CellRef, DefinedNameValue, FormulaSourcePart, Sheet, SheetType, Value,
};
use docu_win_rt::virtual_alloc_region_size;

use super::native_signature::NativePrototype;
use super::{
    DiagnosticFlag, EvalResult, EvalStatus, InterpretationRecord, Interpreter, PendingSideEffect,
    binder, coercion, evaluate_binary_result, format_number, formula_source_display_text,
    formula_source_install_text, has_explicit_evaluator_handler, has_loop,
    partial_formula_source_installs_as_formula, runtime_defined_name_key,
    runtime_defined_name_uses_recovery, should_install_partial_formula_source, unwrap_str_literal,
    wrap_str_literal,
};
use crate::env::EnvironmentConfig;
use crate::model::Workbook;
use crate::parser::parse_formula;
use crate::semantics::function_spec;

#[test]
fn wraps_and_unwraps_strings() {
    assert_eq!(unwrap_str_literal("\"a\"\"b\""), "a\"b");
    assert_eq!(wrap_str_literal("a\"b", false), "\"a\"\"b\"");
}

#[test]
fn runtime_defined_name_keys_handle_recovery_without_ordinary_case_noise() {
    assert_eq!(runtime_defined_name_key("\0"), "consolidate_area");
    assert_eq!(runtime_defined_name_key("\0\0\u{1}"), "\0\0\u{1}");
    assert_eq!(runtime_defined_name_key("\0\0\0\0\0\0쳌"), "쳌");
    assert_eq!(
        runtime_defined_name_key("v\u{034f}\u{200c}\u{200d}\u{2060}\u{ffef}\u{034f}ḁ\u{034f}r"),
        "vḁr"
    );
    assert_eq!(runtime_defined_name_key("v\u{1e00}r"), "vḁr");
    assert_eq!(runtime_defined_name_key("Ζ"), "ζ");
    assert_ne!(
        runtime_defined_name_key("v\u{200b}\u{200c}\u{200d}ḁr"),
        "vḁr"
    );
    assert_ne!(runtime_defined_name_key("v\u{180e}ḁr"), "vḁr");

    assert_eq!(runtime_defined_name_key("TZdSHgqZjLTSZP"), "tzdshgqzjltszp");
    assert!(!runtime_defined_name_uses_recovery("TZdSHgqZjLTSZP"));
    assert!(runtime_defined_name_uses_recovery(
        "v\u{034f}\u{200c}\u{200d}\u{2060}\u{ffef}\u{034f}ḁ\u{034f}r"
    ));
    assert!(runtime_defined_name_uses_recovery("vA\u{0325}r"));
}

#[test]
fn format_number_does_not_saturate_large_integers() {
    let text = format_number(87_452_634_867_213_100_000_000_000_000_000_000.0);

    assert_ne!(text, i64::MAX.to_string());
    assert!(text.starts_with("874526348672"));
}

#[test]
fn evaluates_long_concat_chains_without_depth_loss() {
    let mut workbook = Workbook::new("concat");
    let mut sheet = Sheet::new("Macro1", SheetType::Macro);
    for row in 1..=100 {
        let mut cell = Cell::new("Macro1", "A", row);
        cell.formula = Some("=CHAR(65)".to_string());
        cell.value = Some("A".to_string());
        sheet.cells.insert(cell.local_addr(), cell);
    }
    workbook.insert_sheet(sheet);

    let formula = format!(
        "={}",
        (1..=100)
            .map(|row| format!("A{row}"))
            .collect::<Vec<_>>()
            .join("&")
    );
    let expr = parse_formula(&formula).unwrap();
    let current = CellRef::new(Some("Macro1".to_string()), "B".to_string(), 1);
    let mut interpreter = Interpreter::new(workbook, 0);
    let result = interpreter.evaluate(&current, &expr, false);

    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(result.text_unwrapped(), "A".repeat(100));
}

#[test]
fn referenced_formula_cell_uses_cached_value_when_formula_is_partial() {
    let mut workbook = Workbook::new("cached");
    let mut sheet = Sheet::new("Macro1", SheetType::Macro);
    let mut helper = Cell::new("Macro1", "A", 1);
    helper.formula = Some(r#"=User(#NAME?,"CXI")"#.to_string());
    helper.value = Some("111".to_string());
    sheet.add_cell(helper);
    workbook.insert_sheet(sheet);

    let expr = parse_formula("=CHAR(A1)").unwrap();
    let current = CellRef::new(Some("Macro1".to_string()), "B".to_string(), 1);
    let mut interpreter = Interpreter::new(workbook, 0);
    let result = interpreter.evaluate(&current, &expr, false);

    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(result.text, "o");
}

#[test]
fn referenced_literal_formula_cell_prefers_different_cached_value() {
    let mut workbook = Workbook::new("cached-literal");
    let mut sheet = Sheet::new("Macro1", SheetType::Macro);
    let mut helper = Cell::new("Macro1", "B", 4);
    helper.formula = Some(r#"="A""#.to_string());
    helper.value = Some("END".to_string());
    sheet.add_cell(helper);
    workbook.insert_sheet(sheet);

    let expr = parse_formula("=B4").unwrap();
    let current = CellRef::new(Some("Macro1".to_string()), "A".to_string(), 18);
    let mut interpreter = Interpreter::new(workbook, 0);
    let result = interpreter.evaluate(&current, &expr, false);

    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(result.text, "\"END\"");
    assert_eq!(result.text_unwrapped(), "END");
}

#[test]
fn referenced_dynamic_formula_cell_uses_empty_unknown_file_read_over_cached_value() {
    let mut workbook = Workbook::new("cached");
    let mut sheet = Sheet::new("Macro1", SheetType::Macro);
    let mut helper = Cell::new("Macro1", "A", 1);
    helper.formula = Some(r#"=FREAD("handle",255)"#.to_string());
    helper.value = Some("cached-file-data".to_string());
    sheet.add_cell(helper);
    workbook.insert_sheet(sheet);

    let expr = parse_formula("=A1").unwrap();
    let current = CellRef::new(Some("Macro1".to_string()), "B".to_string(), 1);
    let mut interpreter = Interpreter::new(workbook, 0);
    let result = interpreter.evaluate(&current, &expr, false);

    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(result.value.display_text(), "");
    assert_eq!(result.text, r#"FREAD("handle",255)"#);
}

#[test]
fn get_cell_uses_sheet_defaults_for_missing_cells() {
    let mut workbook = Workbook::new("get-cell-default");
    let mut sheet = Sheet::new("Sheet2", SheetType::Macro);
    sheet
        .default_cell_attributes
        .insert("get_cell.38".to_string(), "57".to_string());
    workbook.insert_sheet(sheet);

    let expr = parse_formula("=SET.VALUE(CW42037,GET.CELL(38,FZ2350)*459/4)").unwrap();
    let current = CellRef::new(Some("Sheet2".to_string()), "F", 9155);
    let mut interpreter = Interpreter::new(workbook, 0);
    let result = interpreter.evaluate(&current, &expr, false);

    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(result.text, "SET.VALUE(CW42037,6540.75)");
    assert_eq!(
        interpreter
            .workbook
            .cell(&CellRef::new(Some("Sheet2".to_string()), "CW", 42037))
            .and_then(|cell| cell.value.as_deref()),
        Some("6540.75")
    );
}

#[test]
fn partial_set_name_self_reference_stores_value_not_formula() {
    let mut workbook = Workbook::new("set-name-self-reference");
    workbook.insert_defined_name(
        "name".to_string(),
        DefinedNameValue::Value(Value::Text("seed".to_string())),
    );
    let current = CellRef::new(Some("Macro1".to_string()), "A", 1);
    let mut interpreter = Interpreter::new(workbook, 0);

    let expr = parse_formula(r#"=SET.NAME("name",Unknown(NAME))"#).unwrap();
    let result = interpreter.evaluate(&current, &expr, false);

    assert_eq!(result.status, EvalStatus::PartialEvaluation);
    assert!(matches!(
        interpreter.workbook().defined_name("name"),
        Some(DefinedNameValue::Value(Value::Text(text))) if text == "Unknown(seed)"
    ));
}

#[test]
fn formula_filled_cells_reuse_cached_runtime_values() {
    let mut workbook = Workbook::new("cached-runtime-value");
    let mut sheet = Sheet::new("Macro1", SheetType::Macro);
    let mut generated = Cell::new("Macro1", "A", 1);
    generated.formula = Some("=456".to_string());
    generated.value = Some("123".to_string());
    generated.is_set = true;
    sheet.add_cell(generated);
    workbook.insert_sheet(sheet);

    let current = CellRef::new(Some("Macro1".to_string()), "B", 1);
    let mut interpreter = Interpreter::new(workbook, 0);
    let result = interpreter.evaluate(&current, &parse_formula("=A1").unwrap(), false);

    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(result.value.display_text(), "123");
}

#[test]
fn value_handler_preserves_recoverable_partial_text() {
    let workbook = Workbook::new("value-nonnumeric");
    let current = CellRef::new(Some("Macro1".to_string()), "A", 1);
    let mut interpreter = Interpreter::new(workbook, 0);

    for (formula, status, value, text) in [
        (
            r#"=VALUE(HLOOKUP("*",missing,1,FALSE))"#,
            EvalStatus::PartialEvaluation,
            "",
            r#"VALUE(HLOOKUP("*",missing,1,FALSE))"#,
        ),
        (
            r#"=VALUE("abc")"#,
            EvalStatus::PartialEvaluation,
            "0",
            r#"VALUE("abc")"#,
        ),
    ] {
        let result = interpreter.evaluate(&current, &parse_formula(formula).unwrap(), false);
        assert_eq!(result.status, status, "{formula}");
        if !value.is_empty() {
            assert_eq!(result.value.display_text(), value, "{formula}");
        }
        assert_eq!(result.text, text, "{formula}");
    }
}

#[test]
fn parse_error_marker_is_error_status() {
    let workbook = Workbook::new("parse-error");
    let current = CellRef::new(Some("Macro1".to_string()), "A".to_string(), 1);
    let expr = parse_formula("=PARSE.ERROR(invalid input)").unwrap();
    let mut interpreter = Interpreter::new(workbook, 0);
    let result = interpreter.evaluate(&current, &expr, false);

    assert_eq!(result.status, EvalStatus::Error);
    assert_eq!(result.text, "PARSE.ERROR(invalid input)");
}
#[test]
fn char_reports_evaluated_out_of_range_number() {
    let workbook = Workbook::new("char");
    let current = CellRef::new(Some("Macro1".to_string()), "A".to_string(), 1);
    let mut interpreter = Interpreter::new(workbook, 0);

    let result = interpreter.evaluate(&current, &parse_formula("=CHAR(1000/2)").unwrap(), false);

    assert_eq!(result.status, EvalStatus::PartialEvaluation);
    assert_eq!(result.value.display_text(), "CHAR(500)");
    assert_eq!(result.text, "CHAR(500)");
}

#[test]
fn partial_formula_source_can_be_staged_when_text_is_concrete() {
    let concrete = EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text(r#"=EXEC("rundll32 ..\a.dll,DllRegisterServer")"#.to_string()),
        r#""=EXEC(""rundll32 ..\a.dll,DllRegisterServer"")""#,
    )
    .with_formula_source_parts(
        r#""=EXEC(""rundll32 ..\a.dll,DllRegisterServer"")""#,
        vec![FormulaSourcePart::Literal(
            r#"=EXEC("rundll32 ..\a.dll,DllRegisterServer")"#.to_string(),
        )],
    );
    assert!(should_install_partial_formula_source(&concrete, false));
    assert!(partial_formula_source_installs_as_formula(&concrete));
    assert!(!should_install_partial_formula_source(&concrete, true));

    let malformed = EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text("=CALL(".to_string()),
        r#""=CALL(""#,
    )
    .with_formula_source(r#""="&"CALL(""#);
    assert!(should_install_partial_formula_source(&malformed, false));
    assert!(!partial_formula_source_installs_as_formula(&malformed));
}

#[test]
fn partial_concatenation_renders_best_effort_text() {
    let left = EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Text("A".to_string()),
        r#""A""#,
    );
    let unknown = EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text("CHAR(999)".to_string()),
        "CHAR(999)",
    );
    let right = EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Text("B".to_string()),
        r#""B""#,
    );
    let suffix = EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Text("C".to_string()),
        r#""C""#,
    );
    let numeric_text = EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Text("1".to_string()),
        r#""1""#,
    );

    let partial = evaluate_binary_result("&", left, unknown);
    assert_eq!(partial.status, EvalStatus::PartialEvaluation);
    assert_eq!(partial.value.display_text(), "ACHAR(999)");
    assert_eq!(partial.text, r#""ACHAR(999)""#);
    assert_eq!(partial.formula_source(), Some(r#""A"&CHAR(999)"#));

    let partial = evaluate_binary_result("&", partial, right);
    assert_eq!(partial.status, EvalStatus::PartialEvaluation);
    assert_eq!(partial.value.display_text(), "ACHAR(999)B");
    assert_eq!(partial.text, r#""ACHAR(999)B""#);
    assert_eq!(partial.formula_source(), Some(r#""A"&CHAR(999)&"B""#));

    let partial = evaluate_binary_result("&", partial, suffix);
    assert_eq!(partial.status, EvalStatus::PartialEvaluation);
    assert_eq!(partial.value.display_text(), "ACHAR(999)BC");
    assert_eq!(partial.text, r#""ACHAR(999)BC""#);
    assert_eq!(partial.formula_source(), Some(r#""A"&CHAR(999)&"BC""#));

    let partial = evaluate_binary_result("&", partial, numeric_text);
    assert_eq!(partial.status, EvalStatus::PartialEvaluation);
    assert_eq!(partial.value.display_text(), "ACHAR(999)BC1");
    assert_eq!(partial.text, r#""ACHAR(999)BC1""#);
    assert_eq!(partial.formula_source(), Some(r#""A"&CHAR(999)&"BC1""#));
}

#[test]
fn partial_concat_keeps_installable_formula_source() {
    let source = EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text("=ACHAR(999)".to_string()),
        r#""=ACHAR(999)""#,
    )
    .with_formula_source_parts(
        r#""=A"&CHAR(999)"#,
        vec![
            FormulaSourcePart::Literal("=A".to_string()),
            FormulaSourcePart::Expression("CHAR(999)".to_string()),
        ],
    );

    assert_eq!(formula_source_install_text(&source), r#"=ACHAR(999)"#);
    assert!(should_install_partial_formula_source(&source, false));
    assert!(!partial_formula_source_installs_as_formula(&source));

    let value_source = EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text("ACHAR(999)".to_string()),
        r#""ACHAR(999)""#,
    )
    .with_formula_source_parts(
        r#""A"&CHAR(999)"#,
        vec![
            FormulaSourcePart::Literal("A".to_string()),
            FormulaSourcePart::Expression("CHAR(999)".to_string()),
        ],
    );

    assert_eq!(formula_source_install_text(&value_source), "ACHAR(999)");
    assert!(should_install_partial_formula_source(&value_source, false));
    assert!(!partial_formula_source_installs_as_formula(&value_source));
}

#[test]
fn generated_partial_formula_cells_preserve_source_fragments() {
    let workbook = Workbook::new("generated-fragments");
    let current = CellRef::new(Some("Macro1".to_string()), "A", 1);
    let mut interpreter = Interpreter::new(workbook, 0);

    let install = interpreter.evaluate(
        &current,
        &parse_formula(r#"=FORMULA.FILL("=A"&CHAR(999),B1)"#).unwrap(),
        false,
    );
    assert_eq!(install.status, EvalStatus::PartialEvaluation);

    let referenced = interpreter.evaluate(&current, &parse_formula(r#"=B1&"Z""#).unwrap(), false);

    assert_eq!(referenced.status, EvalStatus::PartialEvaluation);
    assert_eq!(referenced.value.display_text(), "=ACHAR(999)Z");
    assert_eq!(referenced.formula_source(), Some(r#""=A"&CHAR(999)&"Z""#));
}

#[test]
fn partial_formula_install_drops_trailing_negative_char_tail() {
    let source = EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text("n=CHAR(13)CHAR(-103)".to_string()),
        r#""n=CHAR(13)CHAR(-103)""#,
    )
    .with_formula_source_parts(
        r#""n=CHAR(13)"&CHAR(-103)"#,
        vec![
            FormulaSourcePart::Literal("n=CHAR(13)".to_string()),
            FormulaSourcePart::Expression("CHAR(-103)".to_string()),
        ],
    );
    assert_eq!(formula_source_install_text(&source), "n=CHAR(13)");

    let unresolved_positive = EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text("n=CHAR(13)CHAR(999)".to_string()),
        r#""n=CHAR(13)CHAR(999)""#,
    )
    .with_formula_source_parts(
        r#""n=CHAR(13)"&CHAR(999)"#,
        vec![
            FormulaSourcePart::Literal("n=CHAR(13)".to_string()),
            FormulaSourcePart::Expression("CHAR(999)".to_string()),
        ],
    );
    assert_eq!(
        formula_source_install_text(&unresolved_positive),
        "n=CHAR(13)CHAR(999)"
    );

    let folded = EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text("n=CHAR(13)CHAR(-103)".to_string()),
        r#""n=CHAR(13)CHAR(-103)""#,
    )
    .with_formula_source(r#""n=CHAR(13)CHAR(-103)""#);
    assert_eq!(formula_source_install_text(&folded), "n=CHAR(13)");
}

#[test]
fn formula_source_display_preserves_boundaries_and_hides_literal_formula_marker() {
    let source = EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text("AFOO(1)B".to_string()),
        r#""AFOO(1)B""#,
    )
    .with_formula_source_parts(
        r#""A"&FOO(1)&"B""#,
        vec![
            FormulaSourcePart::Literal("A".to_string()),
            FormulaSourcePart::Expression("FOO(1)".to_string()),
            FormulaSourcePart::Literal("B".to_string()),
        ],
    );

    assert_eq!(
        formula_source_display_text(&source),
        r#""A" & FOO(1) & "B""#
    );

    let literal_only = EvalResult::new(
        EvalStatus::PartialEvaluation,
        Value::Text("plain generated text".to_string()),
        r#""plain generated text""#,
    )
    .with_formula_source_parts(
        r#""plain generated text""#,
        vec![FormulaSourcePart::Literal(
            "plain generated text".to_string(),
        )],
    );
    assert_eq!(
        formula_source_display_text(&literal_only),
        r#""plain generated text""#
    );

    let formula_literal = EvalResult::new(
        EvalStatus::FullEvaluation,
        Value::Text("=EXEC(\"cmd\")".to_string()),
        r#""=EXEC(""cmd"")""#,
    );

    assert_eq!(
        formula_source_install_text(&formula_literal),
        r#"=EXEC("cmd")"#
    );
    assert_eq!(
        formula_source_display_text(&formula_literal),
        r#""EXEC(""cmd"")""#
    );
}

#[test]
fn environment_trace_records_emulated_values() {
    let mut workbook = Workbook::new("env-trace");
    let mut sheet = Sheet::new("Macro1", SheetType::Macro);
    let mut a1 = Cell::new("Macro1", "A", 1);
    a1.formula = Some("=NOW()".to_string());
    sheet.add_cell(a1);
    let mut a2 = Cell::new("Macro1", "A", 2);
    a2.formula = Some("=HALT()".to_string());
    sheet.add_cell(a2);
    workbook.insert_sheet(sheet);
    workbook.insert_defined_name(
        "auto_open".to_string(),
        DefinedNameValue::Text("'Macro1'!$A$1".to_string()),
    );

    let environment = EnvironmentConfig {
        trace: true,
        ..EnvironmentConfig::default()
    };
    let mut interpreter = Interpreter::new(workbook, 0).with_environment(environment);
    let records = interpreter.deobfuscate_macro("", Duration::ZERO);

    assert_eq!(records[0].status, EvalStatus::EnvEmulation);
    assert_eq!(records[0].formula, "NOW() -> 45000");
    assert_eq!(records[1].status, EvalStatus::FullEvaluation);
    assert_eq!(records[1].formula, "45000");
}

#[test]
fn entry_point_follows_defined_name_alias_chain() {
    let mut workbook = Workbook::new("entry-alias");
    let mut sheet = Sheet::new("Macro1", SheetType::Macro);
    let mut b3 = Cell::new("Macro1", "B", 3);
    b3.formula = Some("=SET.NAME(\"__xlmacro_pass\",TRUE)".to_string());
    sheet.add_cell(b3);
    let mut b4 = Cell::new("Macro1", "B", 4);
    b4.formula = Some("=HALT()".to_string());
    sheet.add_cell(b4);
    workbook.insert_sheet(sheet);
    workbook.insert_defined_name(
        "auto_open".to_string(),
        DefinedNameValue::Text("entry_alias".to_string()),
    );
    workbook.insert_defined_name(
        "entry_alias".to_string(),
        DefinedNameValue::Text("'Macro1'!$B$3".to_string()),
    );

    let mut interpreter = Interpreter::new(workbook, 0);
    let records = interpreter.deobfuscate_macro("", Duration::ZERO);

    assert_eq!(
        interpreter.entry_point().cloned(),
        Some(CellRef::new(Some("Macro1".to_string()), "B", 3))
    );
    assert_eq!(records[0].formula, "SET.NAME(__xlmacro_pass,true)");
    assert_eq!(records[1].formula, "HALT()");
}

#[test]
fn input_uses_environment_response() {
    let workbook = Workbook::new("input-env");
    let current = CellRef::new(Some("Macro1".to_string()), "A", 1);
    let expr = parse_formula(r#"=INPUT("Prompt",2,"Title")"#).unwrap();

    let mut interpreter = Interpreter::new(workbook.clone(), 0);
    let result = interpreter.evaluate(&current, &expr, false);
    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(coercion::coerce_bool(&result.value), Some(false));
    assert_eq!(result.text, "False");

    let mut environment = EnvironmentConfig {
        input: "abc123".to_string(),
        ..EnvironmentConfig::default()
    };
    environment.input_values = vec!["42".to_string()];
    let mut interpreter = Interpreter::new(workbook, 0).with_environment(environment);

    let result = interpreter.evaluate(&current, &expr, false);
    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(coercion::coerce_number(&result.value), Some(42.0));
    assert_eq!(result.text, "42");

    let result = interpreter.evaluate(&current, &expr, false);
    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(result.value.display_text(), "abc123");
}

#[test]
fn strict_semantics_stops_after_first_violation() {
    let mut workbook = Workbook::new("strict-semantic-diag");
    let mut sheet = Sheet::new("Macro1", SheetType::Macro);
    let mut a1 = Cell::new("Macro1", "A", 1);
    a1.formula = Some("=UNKNOWNPAD(1)".to_string());
    sheet.add_cell(a1);
    let mut a2 = Cell::new("Macro1", "A", 2);
    a2.formula = Some("=HALT()".to_string());
    sheet.add_cell(a2);
    workbook.insert_sheet(sheet);
    workbook.insert_defined_name(
        "auto_open".to_string(),
        DefinedNameValue::Text("'Macro1'!$A$1".to_string()),
    );

    let mut interpreter = Interpreter::new(workbook, 0).with_strict_semantics(true);
    let records = interpreter.deobfuscate_macro("", Duration::ZERO);
    let formulas = records
        .iter()
        .map(|record| record.formula.as_str())
        .collect::<Vec<_>>();

    assert_eq!(
        formulas,
        vec![
            "unknown-function: UNKNOWNPAD(args=1) has no semantic spec; using generic argument-list evaluation",
            "UNKNOWNPAD(1)",
        ]
    );
    assert!(
        interpreter
            .diagnostics
            .has_flag(DiagnosticFlag::SemanticViolation)
    );
}

#[test]
fn binder_classifies_control_formula_and_macro_arguments() {
    use super::binder::{ArgumentMode, argument_modes_for_function};

    assert_eq!(
        argument_modes_for_function("IF", 3),
        vec![
            ArgumentMode::EagerValue,
            ArgumentMode::LazyBranch,
            ArgumentMode::LazyBranch
        ]
    );
    assert_eq!(
        argument_modes_for_function("FORMULA.FILL", 2),
        vec![ArgumentMode::FormulaText, ArgumentMode::Reference]
    );
    assert_eq!(
        argument_modes_for_function("SET.NAME", 2),
        vec![ArgumentMode::DefinedNameLabel, ArgumentMode::EagerValue]
    );
    assert_eq!(
        argument_modes_for_function("DELETE.NAME", 1),
        vec![ArgumentMode::DefinedNameLabel]
    );
    assert_eq!(
        argument_modes_for_function("SET.VALUE", 2),
        vec![ArgumentMode::Reference, ArgumentMode::FormulaText]
    );
    assert_eq!(
        argument_modes_for_function("ABSREF", 2),
        vec![ArgumentMode::EagerValue, ArgumentMode::Reference]
    );
    assert_eq!(
        argument_modes_for_function("RELREF", 2),
        vec![ArgumentMode::Reference, ArgumentMode::Reference]
    );
    assert_eq!(
        argument_modes_for_function("DEREF", 1),
        vec![ArgumentMode::Reference]
    );
    assert_eq!(
        argument_modes_for_function("ROW", 1),
        vec![ArgumentMode::Reference]
    );
    assert_eq!(
        argument_modes_for_function("COLUMN", 1),
        vec![ArgumentMode::Reference]
    );
    assert_eq!(
        argument_modes_for_function("SHEET", 1),
        vec![ArgumentMode::ReferenceOrValue]
    );
    assert_eq!(
        argument_modes_for_function("ISREF", 1),
        vec![ArgumentMode::ReferenceTest]
    );
    assert_eq!(
        argument_modes_for_function("ON.TIME", 2),
        vec![ArgumentMode::EagerValue, ArgumentMode::ReferenceOrValue]
    );
    assert_eq!(
        argument_modes_for_function("NOTE", 3),
        vec![
            ArgumentMode::EagerValue,
            ArgumentMode::Reference,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("SELECT", 2),
        vec![
            ArgumentMode::ReferenceOrValue,
            ArgumentMode::ReferenceOrValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("EXEC", 1),
        vec![ArgumentMode::SideEffectArgument]
    );
    assert_eq!(
        argument_modes_for_function("REGISTER.ID", 3),
        vec![
            ArgumentMode::SideEffectArgument,
            ArgumentMode::SideEffectArgument,
            ArgumentMode::SideEffectArgument
        ]
    );
    assert_eq!(
        argument_modes_for_function("CELL", 2),
        vec![ArgumentMode::EagerValue, ArgumentMode::Reference]
    );
    assert_eq!(
        argument_modes_for_function("INDEX", 3),
        vec![
            ArgumentMode::Range,
            ArgumentMode::EagerValue,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("MATCH", 3),
        vec![
            ArgumentMode::EagerValue,
            ArgumentMode::Range,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("LOOKUP", 3),
        vec![
            ArgumentMode::EagerValue,
            ArgumentMode::Range,
            ArgumentMode::Range
        ]
    );
    assert_eq!(
        argument_modes_for_function("VLOOKUP", 4),
        vec![
            ArgumentMode::EagerValue,
            ArgumentMode::Range,
            ArgumentMode::EagerValue,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("COUNTIF", 2),
        vec![ArgumentMode::Range, ArgumentMode::EagerValue]
    );
    assert_eq!(
        argument_modes_for_function("SUMIF", 3),
        vec![
            ArgumentMode::Range,
            ArgumentMode::EagerValue,
            ArgumentMode::Range
        ]
    );
    assert_eq!(
        argument_modes_for_function("COUNTIFS", 4),
        vec![
            ArgumentMode::Range,
            ArgumentMode::EagerValue,
            ArgumentMode::Range,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("SUMIFS", 5),
        vec![
            ArgumentMode::Range,
            ArgumentMode::Range,
            ArgumentMode::EagerValue,
            ArgumentMode::Range,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("DSUM", 3),
        vec![
            ArgumentMode::Range,
            ArgumentMode::EagerValue,
            ArgumentMode::Range
        ]
    );
    assert_eq!(
        argument_modes_for_function("MDETERM", 1),
        vec![ArgumentMode::Range]
    );
    assert_eq!(
        argument_modes_for_function("MMULT", 2),
        vec![ArgumentMode::Range, ArgumentMode::Range]
    );
    assert_eq!(
        argument_modes_for_function("FREQUENCY", 2),
        vec![ArgumentMode::Range, ArgumentMode::Range]
    );
    assert_eq!(
        argument_modes_for_function("CHITEST", 2),
        vec![ArgumentMode::Range, ArgumentMode::Range]
    );
    assert_eq!(
        argument_modes_for_function("RANK", 3),
        vec![
            ArgumentMode::EagerValue,
            ArgumentMode::Range,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("PROB", 4),
        vec![
            ArgumentMode::Range,
            ArgumentMode::Range,
            ArgumentMode::EagerValue,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("SERIESSUM", 4),
        vec![
            ArgumentMode::EagerValue,
            ArgumentMode::EagerValue,
            ArgumentMode::EagerValue,
            ArgumentMode::Range
        ]
    );
    assert_eq!(
        argument_modes_for_function("FORECAST", 3),
        vec![
            ArgumentMode::EagerValue,
            ArgumentMode::Range,
            ArgumentMode::Range
        ]
    );
    assert_eq!(
        argument_modes_for_function("TTEST", 4),
        vec![
            ArgumentMode::Range,
            ArgumentMode::Range,
            ArgumentMode::EagerValue,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("ZTEST", 3),
        vec![
            ArgumentMode::Range,
            ArgumentMode::EagerValue,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("SUMX2MY2", 2),
        vec![ArgumentMode::Range, ArgumentMode::Range]
    );
    assert_eq!(
        argument_modes_for_function("XIRR", 3),
        vec![
            ArgumentMode::Range,
            ArgumentMode::Range,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("XNPV", 3),
        vec![
            ArgumentMode::EagerValue,
            ArgumentMode::Range,
            ArgumentMode::Range
        ]
    );
    assert_eq!(
        argument_modes_for_function("FVSCHEDULE", 2),
        vec![ArgumentMode::EagerValue, ArgumentMode::Range]
    );
    assert_eq!(
        argument_modes_for_function("FOR.CELL", 3),
        vec![
            ArgumentMode::EagerValue,
            ArgumentMode::Range,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("SUBTOTAL", 3),
        vec![
            ArgumentMode::EagerValue,
            ArgumentMode::Range,
            ArgumentMode::Range
        ]
    );
    assert_eq!(
        argument_modes_for_function("MIRR", 3),
        vec![
            ArgumentMode::Range,
            ArgumentMode::EagerValue,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("TREND", 4),
        vec![
            ArgumentMode::Range,
            ArgumentMode::Range,
            ArgumentMode::Range,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("LINEST", 4),
        vec![
            ArgumentMode::Range,
            ArgumentMode::Range,
            ArgumentMode::EagerValue,
            ArgumentMode::EagerValue
        ]
    );
    assert_eq!(
        argument_modes_for_function("ARGUMENT", 2),
        vec![
            ArgumentMode::MacroCallArgument,
            ArgumentMode::MacroCallArgument
        ]
    );
    assert_eq!(
        argument_modes_for_function("USER", 3),
        vec![
            ArgumentMode::Reference,
            ArgumentMode::MacroCallArgument,
            ArgumentMode::MacroCallArgument
        ]
    );
}

#[test]
fn malformed_control_and_name_calls_stay_on_partial_paths() {
    let workbook = Workbook::new("malformed-binder-boundaries");
    let current = CellRef::new(Some("Macro1".to_string()), "A", 1);
    let mut interpreter = Interpreter::new(workbook, 0);

    let while_expr = parse_formula("=WHILE()").unwrap();
    let while_result = interpreter.evaluate(&current, &while_expr, false);
    assert_eq!(while_result.status, EvalStatus::FullEvaluation);
    assert_eq!(while_result.text, "WHILE() -> []");

    let set_name_expr = parse_formula("=SET.NAME()").unwrap();
    let set_name_result = interpreter.evaluate(&current, &set_name_expr, false);
    assert_eq!(set_name_result.status, EvalStatus::PartialEvaluation);
    assert_eq!(set_name_result.text, "SET.NAME()");
}

#[test]
fn register_id_accepts_an_omitted_type_only_for_known_registrations() {
    let mut interpreter = Interpreter::new(Workbook::new("register-id"), 0);
    let current = CellRef::new(Some("Macro1".into()), "A", 1);
    let lookup = parse_formula(r#"=REGISTER.ID("example","counter")"#).unwrap();
    let before = interpreter.evaluate(&current, &lookup, false);
    assert!(matches!(before.value, Value::Error(ref error) if error == "#VALUE!"));
    let register = parse_formula(r#"=REGISTER.ID("Example","Counter","J")"#).unwrap();
    let registered = interpreter.evaluate(&current, &register, false);
    let after = interpreter.evaluate(&current, &lookup, false);
    assert_eq!(after.status, EvalStatus::FullEvaluation);
    assert_eq!(after.text, registered.text);
    let again = parse_formula(r#"=REGISTER.ID("EXAMPLE","counter","J")"#).unwrap();
    assert_eq!(
        interpreter.evaluate(&current, &again, false).text,
        registered.text
    );
    let alias = parse_formula(r#"=REGISTER("Example","Total","J","CountItems")"#).unwrap();
    interpreter.evaluate(&current, &alias, false);
    let lookup = parse_formula(r#"=REGISTER.ID("example","total")"#).unwrap();
    assert!(
        matches!(interpreter.evaluate(&current, &lookup, false).value,
        Value::Text(id) if id == "Example.Total")
    );
    let spec = function_spec("REGISTER.ID").unwrap();
    for (argc, valid) in [(1, false), (2, true), (3, true), (4, false)] {
        assert_eq!(spec.signature_for_arity(argc).is_some(), valid);
    }
}

#[test]
fn register_id_with_an_empty_type_looks_up_without_registering() {
    let mut interpreter = Interpreter::new(Workbook::new("register-id"), 0);
    let current = CellRef::new(Some("Macro1".into()), "A", 1);
    let empty_type = parse_formula(r#"=REGISTER.ID("example","counter",)"#).unwrap();
    let lookup = parse_formula(r#"=REGISTER.ID("example","counter")"#).unwrap();
    for formula in [&empty_type, &lookup] {
        let result = interpreter.evaluate(&current, formula, false);
        assert!(matches!(result.value, Value::Error(error) if error == "#VALUE!"));
    }

    let register = parse_formula(r#"=REGISTER.ID("Example","Counter","J")"#).unwrap();
    interpreter.evaluate(&current, &register, false);
    let result = interpreter.evaluate(&current, &empty_type, false);
    assert!(matches!(result.value, Value::Text(id) if id == "Example.Counter"));
}

#[test]
fn binder_helpers_preserve_semantic_roles_diagnostics_and_native_prototypes() {
    let spec = function_spec("CALL").unwrap();
    let binding = binder::bind_function_call("CALL", "CALL", &[], Some(spec), 1);

    assert_eq!(
        binding.semantic_diagnostics(),
        vec!["unknown-signature: CALL(args=1) expected 3..".to_string()]
    );
    assert_eq!(
        binding.fallback_diagnostic("CALL", false),
        "handler-fallback: CALL(args=1) has semantic spec but no evaluator; using generic argument-list evaluation"
    );

    let unknown = binder::bind_function_call("UNKNOWNPAD", "UNKNOWNPAD", &[], None, 1);
    assert!(unknown.semantic_diagnostics().is_empty());

    let binding = binder::bind_function_call("SUM", "SUM", &[], function_spec("SUM"), 1);
    let choice = binding.first_argument_with_mode_or_default(binder::ArgumentMode::Range, 0);

    assert_eq!(choice.index, 0);
    assert!(choice.diagnostic.is_none());
    assert_eq!(
        binding.projection_diagnostic("type-coercion", 0, "numeric vector"),
        "type-coercion: SUM(args=1) argument 1 did not resolve as numeric vector"
    );

    let bound = binder::bind_function_call("MATCH", "MATCH", &[], function_spec("MATCH"), 3);
    let choice = bound.first_argument_with_mode_or_default(binder::ArgumentMode::Range, 0);
    assert_eq!(choice.index, 1);
    assert!(choice.diagnostic.is_none());

    let relref = binder::bind_function_call("RELREF", "RELREF", &[], function_spec("RELREF"), 2);
    let second_reference =
        relref.nth_argument_with_mode_or_default(binder::ArgumentMode::Reference, 1, 1);
    assert_eq!(second_reference.index, 1);
    assert!(second_reference.diagnostic.is_none());

    let formula = binder::bind_function_call("FORMULA.FILL", "FORMULA.FILL", &[], None, 2);
    assert_eq!(formula.formula_source_and_destination(0, 1), (0, 1));

    let set_value = binder::bind_function_call("SET.VALUE", "SET.VALUE", &[], None, 2);
    assert_eq!(set_value.formula_source_and_destination(1, 0), (1, 0));

    let if_call = binder::bind_function_call("IF", "IF", &[], None, 3);
    assert_eq!(if_call.if_condition_and_branches(0, 1, 2), (0, 1, 2));

    let iferror = binder::bind_function_call("IFERROR", "IFERROR", &[], None, 2);
    assert_eq!(iferror.first_lazy_argument_after(0), Some(1));

    let localized = binder::bind_function_call("СЛУЧМЕЖДУ", "RANDBETWEEN", &["ru"], None, 2);
    assert_eq!(localized.alias_languages(), &["ru"]);

    let prototype = NativePrototype::parse("JJCJ").unwrap();

    assert_eq!(prototype.raw(), "JJCJ");
    assert_eq!(prototype.return_type().map(|code| code.code()), Some('J'));
    assert_eq!(
        prototype
            .argument_types()
            .iter()
            .map(|code| code.code())
            .collect::<Vec<_>>(),
        vec!['J', 'C', 'J']
    );
    assert_eq!(prototype.argument_count(), 3);
}

#[test]
fn coercion_helpers_keep_existing_scalar_rules() {
    assert_eq!(
        coercion::coerce_number(&Value::Text(" 7 ".to_string())),
        Some(7.0)
    );
    assert_eq!(coercion::coerce_number(&Value::Bool(true)), Some(1.0));
    assert_eq!(coercion::coerce_number(&Value::Blank), None);
    assert_eq!(coercion::coerce_bool(&Value::Number(0.0)), Some(false));
    assert_eq!(coercion::coerce_bool(&Value::Blank), None);
    assert_eq!(
        coercion::coerce_comparison_number(&Value::Blank, None),
        Some(0.0)
    );
    assert_eq!(
        coercion::coerce_a_aggregate_number(&Value::Blank, false),
        Some(Some(0.0))
    );
    assert_eq!(
        coercion::coerce_a_aggregate_number(&Value::Blank, true),
        Some(None)
    );
    assert_eq!(
        coercion::coerce_text(&Value::BinaryString {
            text: "abc".to_string(),
            bytes: b"abc".to_vec()
        }),
        Some("abc".to_string())
    );
    assert!(coercion::coerce_text(&Value::Error("#VALUE!".to_string())).is_none());
    assert_eq!(
        coercion::coerce_number_result(&Value::Error("#N/A".to_string())),
        Err(coercion::CoercionFailure::SourceError("#N/A".to_string()))
    );
    assert_eq!(
        coercion::coerce_finite_number_result(&Value::Number(f64::INFINITY)),
        Err(coercion::CoercionFailure::NonFinite)
    );
}

#[test]
fn handler_inventory_helper_tracks_explicit_evaluator_branches_only() {
    assert!(has_explicit_evaluator_handler("GET.WORKSPACE"));
    assert!(has_explicit_evaluator_handler("ARABIC"));
    assert!(has_explicit_evaluator_handler("_xlfn.arabic"));
    assert!(has_explicit_evaluator_handler("_xlfn.concat"));
    assert!(has_explicit_evaluator_handler("_xlfn.unicode"));
    assert!(has_explicit_evaluator_handler("СЛУЧМЕЖДУ"));
    assert!(has_explicit_evaluator_handler("BEEP"));
    assert!(has_explicit_evaluator_handler("CALLER"));
    assert!(has_explicit_evaluator_handler("CELL"));
    assert!(has_explicit_evaluator_handler("GET.OBJECT"));
    assert!(has_explicit_evaluator_handler("SAVE.AS"));
    assert!(has_explicit_evaluator_handler("WORKBOOK.DELETE"));
}

#[test]
fn external_function_diagnostic_uses_workbook_metadata() {
    let mut workbook = Workbook::new("external-function");
    workbook.insert_external_function_name("REGSETXLVALUE".to_string());
    let current = CellRef::new(Some("Macro1".to_string()), "A".to_string(), 1);
    let expr = parse_formula(r#"=RegSetXLValue("AutoSave","Frequency",10)"#).unwrap();
    let mut interpreter = Interpreter::new(workbook, 0);
    let result = interpreter.evaluate(&current, &expr, false);
    let mut diagnostics = Vec::new();
    interpreter.drain_external_function_records(&mut diagnostics, &current, 0);

    assert_eq!(result.status, EvalStatus::PartialEvaluation);
    assert_eq!(diagnostics[0].status, EvalStatus::ExternalFunction);
    assert_eq!(
        diagnostics[0].formula,
        "external-function: REGSETXLVALUE(args=3) is declared by workbook external-name metadata; using generic argument-list evaluation"
    );
}

#[test]
fn unresolved_defined_name_diagnostic_is_deduped() {
    let workbook = Workbook::new("unresolved");
    let current = CellRef::new(Some("Macro1".to_string()), "A".to_string(), 1);
    let mut interpreter = Interpreter::new(workbook, 0);

    let first = interpreter.evaluate(&current, &parse_formula("=MissingName").unwrap(), false);
    let second = interpreter.evaluate(&current, &parse_formula("=MissingName").unwrap(), false);
    let third = interpreter.evaluate(
        &current,
        &parse_formula("=OtherMissingName").unwrap(),
        false,
    );
    let mut diagnostics = Vec::new();
    interpreter.drain_unresolved_value_records(&mut diagnostics, &current, 0);

    assert_eq!(first.status, EvalStatus::FullEvaluation);
    assert_eq!(second.status, EvalStatus::FullEvaluation);
    assert_eq!(third.status, EvalStatus::FullEvaluation);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].status, EvalStatus::UnresolvedValue);
    assert!(
        diagnostics[0]
            .formula
            .contains("defined-name: MissingName is not defined")
    );
}

fn evaluate_with_semantic_diagnostics(formula: &str) -> (EvalResult, Vec<InterpretationRecord>) {
    let workbook = Workbook::new("semantic-diagnostic");
    let current = CellRef::new(Some("Macro1".to_string()), "A".to_string(), 1);
    let expr = parse_formula(formula).unwrap();
    let mut interpreter = Interpreter::new(workbook, 0);
    let result = interpreter.evaluate(&current, &expr, false);
    let mut diagnostics = Vec::new();
    interpreter.drain_semantic_records(&mut diagnostics, &current, 0);
    (result, diagnostics)
}

#[test]
fn semantic_diagnostics_are_visible_at_shared_boundaries() {
    for (formula, status, expected, expect_value_error) in [
        (
            r#"=GET.CELL(1,"notref")"#,
            EvalStatus::PartialEvaluation,
            "reference-coercion: GET.CELL(args=2) argument 2 did not resolve as reference",
            false,
        ),
        (
            r#"=DATE("bad",1,1)"#,
            EvalStatus::FullEvaluation,
            "type-coercion: DATE(args=3) argument 1 did not resolve as number",
            true,
        ),
        (
            r#"=DDB(100,"bad",10,1)"#,
            EvalStatus::PartialEvaluation,
            "type-coercion: DDB(args=4) argument 2 did not resolve as number",
            false,
        ),
        (
            "=GET.WORKSPACE(999)",
            EvalStatus::PartialEvaluation,
            "partial-string-fallback: GET.WORKSPACE(args=1) returned original formula text after typed evaluation was incomplete",
            false,
        ),
        (
            r#"=ADDRESS(1,1,"bad")"#,
            EvalStatus::FullEvaluation,
            "type-coercion: ADDRESS(args=3) argument 3 did not resolve as number",
            false,
        ),
        (
            r#"=ADDRESS(1,1,1,"bad")"#,
            EvalStatus::FullEvaluation,
            "type-coercion: ADDRESS(args=4) argument 4 did not resolve as boolean",
            false,
        ),
        (
            r#"=ADDRESS(1,1,1,TRUE,B1:C2)"#,
            EvalStatus::FullEvaluation,
            "type-coercion: ADDRESS(args=5) argument 5 did not resolve as text",
            false,
        ),
        (
            r#"=GOTO("not-a-cell")"#,
            EvalStatus::PartialEvaluation,
            "control-flow-fallback: GOTO(args=1) argument 1 did not resolve as macro target reference",
            false,
        ),
    ] {
        let (result, diagnostics) = evaluate_with_semantic_diagnostics(formula);
        assert_eq!(result.status, status, "{formula}");
        if expect_value_error {
            assert!(matches!(result.value, Value::Error(ref error) if error == "#VALUE!"));
        }
        assert_eq!(diagnostics[0].formula, expected);
    }

    for (formula, status) in [
        (r#"=ADDRESS(1,1,,,"Sheet1")"#, EvalStatus::FullEvaluation),
        (r#"=RUN("not-a-cell")"#, EvalStatus::PartialEvaluation),
    ] {
        let (result, diagnostics) = evaluate_with_semantic_diagnostics(formula);
        assert_eq!(result.status, status, "{formula}");
        assert!(diagnostics.is_empty(), "{formula}: {diagnostics:?}");
    }

    let (result, diagnostics) =
        evaluate_with_semantic_diagnostics(r#"=ERROR.TYPE(RUN("not-a-cell"))"#);
    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(result.value.display_text(), "4");
    assert!(diagnostics.is_empty(), "{diagnostics:?}");
}

#[test]
fn virtual_alloc_large_request_is_sparse() {
    let workbook = Workbook::new("sparse-memory");
    let current = CellRef::new(Some("Macro1".to_string()), "A".to_string(), 1);
    let mut interpreter = Interpreter::new(workbook, 0);

    let alloc = parse_formula("=Kernel32.VirtualAlloc(1342439424,10000000,12288,576)").unwrap();
    let result = interpreter.evaluate(&current, &alloc, false);
    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(interpreter.memory().len(), 1);
    assert_eq!(
        interpreter.memory()[0].size,
        virtual_alloc_region_size(1342439424, 10_000_000)
    );
    assert!(interpreter.memory()[0].data.is_empty());

    let write = parse_formula(r#"=Kernel32.RtlCopyMemory(1342439424,"abc",3)"#).unwrap();
    let result = interpreter.evaluate(&current, &write, false);
    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(interpreter.memory()[0].data, b"abc");
}

#[test]
fn registered_kernel32_alias_uses_native_prototype_metadata() {
    let workbook = Workbook::new("registered-native");
    let current = CellRef::new(Some("Macro1".to_string()), "A".to_string(), 1);
    let mut interpreter = Interpreter::new(workbook, 0);

    let register =
        parse_formula(r#"=REGISTER("Kernel32","VirtualAlloc","JJJJJ","VA",,1,9)"#).unwrap();
    assert_eq!(
        interpreter.evaluate(&current, &register, false).status,
        EvalStatus::FullEvaluation
    );

    let alias_call = parse_formula("=VA(4096,8,12288,64)").unwrap();
    let result = interpreter.evaluate(&current, &alias_call, false);

    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(coercion::coerce_number(&result.value), Some(4096.0));
    assert_eq!(interpreter.memory().len(), 1);
    assert_eq!(interpreter.memory()[0].base, 4096);
    assert_eq!(
        interpreter.memory()[0].size,
        virtual_alloc_region_size(4096, 8)
    );
}

#[test]
fn char_built_memory_copy_preserves_excel_bytes() {
    let workbook = Workbook::new("byte-memory");
    let current = CellRef::new(Some("Macro1".to_string()), "A".to_string(), 1);
    let mut interpreter = Interpreter::new(workbook, 0);

    let alloc = parse_formula("=Kernel32.VirtualAlloc(4096,8,12288,64)").unwrap();
    assert_eq!(
        interpreter.evaluate(&current, &alloc, false).status,
        EvalStatus::FullEvaluation
    );

    let write = parse_formula(r#"=Kernel32.RtlCopyMemory(4096,CHAR(72)&CHAR(201),2)"#).unwrap();
    let result = interpreter.evaluate(&current, &write, false);

    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(
        result.text,
        "Kernel32.RtlCopyMemory(4096,BYTES[2](48 C9),2)"
    );
    assert_eq!(interpreter.memory()[0].data, [0x48, 0xC9]);
}

#[test]
fn raw_call_virtualalloc_result_feeds_later_memory_copy() {
    let mut workbook = Workbook::new("raw-call-memory");
    let mut sheet = Sheet::new("Macro1", SheetType::Macro);
    let mut a1 = Cell::new("Macro1", "A", 1);
    a1.formula = Some(r#"=CALL("Kernel32","VirtualAlloc","JJJJJ",4096,32,12288,64)"#.to_string());
    sheet.add_cell(a1);
    let mut a2 = Cell::new("Macro1", "A", 2);
    a2.formula =
        Some(r#"=CALL("Kernel32","RtlCopyMemory","JJCJ",A1+4,CHAR(72)&CHAR(201),2)"#.to_string());
    sheet.add_cell(a2);
    workbook.insert_sheet(sheet);
    let mut interpreter = Interpreter::new(workbook, 0);

    let a1_ref = CellRef::new(Some("Macro1".to_string()), "A", 1);
    let a1_expr =
        parse_formula(r#"=CALL("Kernel32","VirtualAlloc","JJJJJ",4096,32,12288,64)"#).unwrap();
    let a1_result = interpreter.evaluate(&a1_ref, &a1_expr, false);
    assert_eq!(a1_result.status, EvalStatus::FullEvaluation);
    assert_eq!(coercion::coerce_number(&a1_result.value), Some(4096.0));
    interpreter.insert_evaluated_value(a1_ref.clone(), a1_result.value.clone());

    let a2_ref = CellRef::new(Some("Macro1".to_string()), "A", 2);
    let a2_expr =
        parse_formula(r#"=CALL("Kernel32","RtlCopyMemory","JJCJ",A1+4,CHAR(72)&CHAR(201),2)"#)
            .unwrap();
    let a2_result = interpreter.evaluate(&a2_ref, &a2_expr, false);

    assert_eq!(a2_result.status, EvalStatus::FullEvaluation);
    assert_eq!(
        a2_result.text,
        r#"CALL("Kernel32","RtlCopyMemory","JJCJ",4100,BYTES[2](48 C9),2)"#
    );
    assert_eq!(interpreter.memory()[0].data, [0, 0, 0, 0, 0x48, 0xC9]);
}

#[test]
fn crypt_string_to_binary_writes_base64_bytes_to_memory() {
    let workbook = Workbook::new("crypt-memory");
    let current = CellRef::new(Some("Macro1".to_string()), "A".to_string(), 1);
    let mut interpreter = Interpreter::new(workbook, 0);

    let alloc = parse_formula("=Kernel32.VirtualAlloc(4096,16,12288,64)").unwrap();
    assert_eq!(
        interpreter.evaluate(&current, &alloc, false).status,
        EvalStatus::FullEvaluation
    );

    let write =
        parse_formula(r#"=crypt32.CryptStringToBinaryA("SMk=",4,1,4096,16,"","")"#).unwrap();
    let result = interpreter.evaluate(&current, &write, false);

    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(
        result.text,
        r#"crypt32.CryptStringToBinaryA(BYTES[2](48 C9),4,1,4096,16,"","")"#
    );
    assert_eq!(interpreter.memory()[0].data, [0x48, 0xC9]);
}

#[test]
fn ntdll_memset_writes_repeated_bytes_to_memory() {
    let workbook = Workbook::new("memset-memory");
    let current = CellRef::new(Some("Macro1".to_string()), "A".to_string(), 1);
    let mut interpreter = Interpreter::new(workbook, 0);

    let alloc =
        parse_formula(r#"=CALL("Kernel32","VirtualAlloc","JJJJJ",4096,16,12288,64)"#).unwrap();
    assert_eq!(
        interpreter.evaluate(&current, &alloc, false).status,
        EvalStatus::FullEvaluation
    );

    let write = parse_formula(r#"=CALL("ntdll","memset","JJJJ",4096,232,3)"#).unwrap();
    let result = interpreter.evaluate(&current, &write, false);

    assert_eq!(result.status, EvalStatus::FullEvaluation);
    assert_eq!(result.text, r#"CALL("ntdll","memset","JJJJ",4096,232,3)"#);
    assert_eq!(coercion::coerce_number(&result.value), Some(4096.0));
    assert_eq!(interpreter.memory()[0].data, [232, 232, 232]);
}

#[test]
fn duplicate_side_effect_records_keep_continuation_branch() {
    let workbook = Workbook::new("duplicate-side-effect");
    let mut interpreter = Interpreter::new(workbook, 0);
    let current = CellRef::new(Some("Macro1".to_string()), "A", 1);
    let next = CellRef::new(Some("Macro1".to_string()), "B", 1);
    let side_effect = EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), "B1()")
        .with_next(Some(next.clone()));
    let parent = EvalResult::new(EvalStatus::FullEvaluation, Value::Number(0.0), "B1()");
    interpreter.pending_side_effects.push(PendingSideEffect {
        cell: current.clone(),
        result: side_effect,
        function_call_stack: Vec::new(),
    });

    let mut records = Vec::new();
    let emitted = interpreter.drain_side_effect_records(&mut records, &current, &parent, 0);

    assert!(!emitted);
    assert!(records.is_empty());
    assert_eq!(interpreter.branch_stack.len(), 1);
    assert_eq!(interpreter.branch_stack[0].current, next);
}

#[test]
fn repeated_path_detection_uses_evaluated_progress() {
    let stagnant = [
        "A1|SET.NAME(i,1)|1",
        "A2|SET.NAME(ch,4)|4",
        "A1|SET.NAME(i,1)|1",
        "A2|SET.NAME(ch,4)|4",
    ]
    .into_iter()
    .map(str::to_string)
    .collect::<Vec<_>>();
    assert!(has_loop(&stagnant, 2));

    let progressing = [
        "A1|SET.NAME(i,1)|1",
        "A2|SET.NAME(ch,4)|4",
        "A1|SET.NAME(i,1)|1",
        "A2|SET.NAME(ch,3)|3",
    ]
    .into_iter()
    .map(str::to_string)
    .collect::<Vec<_>>();
    assert!(!has_loop(&progressing, 2));

    let different_context = [
        "Main!A10:0|A1|SET.NAME(i,1)|1",
        "Main!A10:0|A2|SET.NAME(ch,4)|4",
        "Main!A20:0|A1|SET.NAME(i,1)|1",
        "Main!A20:0|A2|SET.NAME(ch,4)|4",
    ]
    .into_iter()
    .map(str::to_string)
    .collect::<Vec<_>>();
    assert!(!has_loop(&different_context, 2));
}
