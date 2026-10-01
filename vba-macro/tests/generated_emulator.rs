use std::fs;

mod support;

#[test]
fn generated_emulator_traces_match() {
    for _ in support::run_case_dirs_parallel(support::case_dirs("generated"), |case_dir| {
        let expected_path = case_dir.join("trace.txt");
        if !expected_path.is_file() {
            return;
        }
        let expected = fs::read_to_string(&expected_path)
            .unwrap_or_else(|error| panic!("unable to read {}: {error}", expected_path.display()));
        let actual = support::trace_case(&case_dir);
        support::assert_trace_has_no_semantic_violation(&case_dir, &expected);
        support::assert_trace_has_no_semantic_violation(&case_dir, &actual);
        assert_eq!(
            expected,
            actual,
            "emulator trace mismatch for {}; run `cargo test -p vba-macro --test generated_emulator generate_generated_emulator_traces -- --ignored --nocapture`",
            case_dir.display()
        );
    }) {}
}

#[test]
#[ignore = "updates vba-macro/tests/generated/<case>/trace.txt snapshots for cases that already contain that file"]
fn generate_generated_emulator_traces() {
    for _ in support::run_case_dirs_parallel(support::case_dirs("generated"), |case_dir| {
        let expected_path = case_dir.join("trace.txt");
        if !expected_path.is_file() {
            return;
        }
        let rendered = support::trace_case(&case_dir);
        support::assert_trace_has_no_semantic_violation(&case_dir, &rendered);
        fs::write(&expected_path, rendered)
            .unwrap_or_else(|error| panic!("unable to write {}: {error}", expected_path.display()));
    }) {}
}
