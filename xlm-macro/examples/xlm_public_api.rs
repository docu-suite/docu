use docu_core::excel::CellRef;
use xlm_macro::{
    AnalyzeOptions, EvalStatus, Interpreter, Workbook, analyze_workbook, parse_formula,
};

fn main() {
    let mut workbook = Workbook::new("public-api-example");
    let entry = CellRef::new(Some("Macro1".to_string()), "A", 1);
    workbook.set_cell_value(
        &entry,
        r#"=SET.NAME("api_example",TRUE)"#.to_string(),
        false,
    );
    let mut interpreter = Interpreter::new(workbook.clone(), 0);
    let expr = parse_formula("=1+1").expect("example formula should parse");
    let eval = interpreter.evaluate(&entry, &expr, false);
    assert_eq!(eval.status(), EvalStatus::FullEvaluation);

    let result = analyze_workbook(
        workbook,
        AnalyzeOptions {
            start_point: "Macro1!A1".to_string(),
            max_emulation_steps: Some(16),
            ..AnalyzeOptions::default()
        },
    );

    println!(
        "entry={}",
        result
            .entry_point()
            .map(ToString::to_string)
            .unwrap_or_else(|| "<none>".to_string())
    );
    println!("trace_records={}", result.records().len());
    println!(
        "interpreter_sheets={}",
        interpreter.workbook().macro_sheet_count()
    );
}
