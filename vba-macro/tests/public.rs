use std::fs;

mod support;

#[test]
#[ignore = "requires docu-set/tests/public VBA snapshots"]
fn public_parser_snapshots_match() {
    for _ in support::run_case_dirs_parallel(
        support::parser_snapshot_case_dirs("public"),
        |case_dir| {
            support::assert_public_case_layout(&case_dir);
            let snapshot = support::parse_case(&case_dir);
            let expected_path = support::ast_snapshot_path(&case_dir);
            let expected = fs::read_to_string(&expected_path).unwrap_or_else(|error| {
                panic!("unable to read {}: {error}", expected_path.display())
            });
            let actual = support::render_snapshot(&snapshot);
            assert_eq!(
                expected,
                actual,
                "snapshot mismatch for {}; run `cargo test -p vba-macro --test public generate_public_parser_snapshots -- --ignored --nocapture`",
                case_dir.display()
            );
        },
    ) {}
}

#[test]
#[ignore = "updates docu-set/tests/public/<sha256>/ast.yml snapshots from current parser output for VBA cases"]
fn generate_public_parser_snapshots() {
    for _ in
        support::run_case_dirs_parallel(support::parser_snapshot_case_dirs("public"), |case_dir| {
            support::assert_public_case_layout(&case_dir);
            let snapshot = support::parse_case(&case_dir);
            let rendered = support::render_snapshot(&snapshot);
            support::ensure_vba_asset_dir(&case_dir);
            let path = support::ast_snapshot_path(&case_dir);
            fs::write(&path, rendered)
                .unwrap_or_else(|error| panic!("unable to write {}: {error}", path.display()));
            support::cleanup_legacy_public_vba_assets(&case_dir);
        })
    {}
}

#[test]
#[ignore = "regenerates docu-set/tests/public/<sha256>/scripts from the stored original VBA document bodies"]
fn generate_public_extracted_scripts() {
    for _ in support::run_case_dirs_parallel(support::case_dirs("public"), |case_dir| {
        support::assert_public_case_layout(&case_dir);
        support::regenerate_scripts(&case_dir);
    }) {}
}

#[test]
#[ignore = "requires docu-set/tests/public VBA snapshots"]
fn public_emulator_traces_match() {
    let cases = support::parser_snapshot_case_dirs("public")
        .into_iter()
        .filter(|dir| support::trace_snapshot_path(dir).is_file())
        .collect::<Vec<_>>();
    assert!(
        !cases.is_empty(),
        "no public VBA trace snapshots selected; check DOCU_TEST_CASE"
    );
    for _ in support::run_case_dirs_parallel(cases, |case_dir| {
        support::assert_public_case_layout(&case_dir);
        let expected_path = support::trace_snapshot_path(&case_dir);
        let expected = fs::read_to_string(&expected_path)
            .unwrap_or_else(|error| panic!("unable to read {}: {error}", expected_path.display()));
        let actual = support::trace_case(&case_dir);
        support::assert_trace_has_no_semantic_violation(&case_dir, &expected);
        support::assert_trace_has_no_semantic_violation(&case_dir, &actual);
        assert_eq!(
            expected,
            actual,
            "VBA source trace mismatch for {}; run `cargo test -p vba-macro --test public generate_public_emulator_traces -- --ignored --nocapture`",
            case_dir.display()
        );
    }) {}
}

#[test]
#[ignore = "updates docu-set/tests/public/<sha256>/vba-macro/trace.txt snapshots from extracted VBA source"]
fn generate_public_emulator_traces() {
    for _ in
        support::run_case_dirs_parallel(support::parser_snapshot_case_dirs("public"), |case_dir| {
            support::assert_public_case_layout(&case_dir);
            support::ensure_vba_asset_dir(&case_dir);
            let rendered = support::trace_case(&case_dir);
            support::assert_trace_has_no_semantic_violation(&case_dir, &rendered);
            let path = support::trace_snapshot_path(&case_dir);
            fs::write(&path, rendered)
                .unwrap_or_else(|error| panic!("unable to write {}: {error}", path.display()));
        })
    {}
}
