use std::fs;

mod support;

#[test]
fn generated_parser_snapshots_match() {
    for _ in support::run_case_dirs_parallel(support::case_dirs("generated"), |case_dir| {
        let snapshot = support::parse_case(&case_dir);
        let expected_path = case_dir.join("ast.yml");
        let expected = fs::read_to_string(&expected_path)
            .unwrap_or_else(|error| panic!("unable to read {}: {error}", expected_path.display()));
        let actual = support::render_snapshot(&snapshot);
        assert_eq!(
            expected,
            actual,
            "snapshot mismatch for {}; run `cargo test -p vba-macro --test generated generate_generated_parser_snapshots -- --ignored --nocapture`",
            case_dir.display()
        );
    }) {}
}

#[test]
#[ignore = "updates vba-macro/tests/generated/<case>/ast.yml snapshots from current parser output"]
fn generate_generated_parser_snapshots() {
    for _ in support::run_case_dirs_parallel(support::case_dirs("generated"), |case_dir| {
        let snapshot = support::parse_case(&case_dir);
        let rendered = support::render_snapshot(&snapshot);
        fs::write(case_dir.join("ast.yml"), rendered)
            .unwrap_or_else(|error| panic!("unable to write {}: {error}", case_dir.display()));
    }) {}
}
