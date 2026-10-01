use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

#[test]
#[ignore = "compiles generated VBA fixtures through Excel and scans temporary p-code traces"]
fn generated_excel_pcode_traces_have_no_stale_opcode_rendering() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let workspace = manifest_dir
        .parent()
        .expect("vba-macro crate should live inside workspace");
    let fixture_root = std::env::var_os("VBA_PCODE_FIXTURE_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| manifest_dir.join("tests/generated/generic"));
    let workbook_base = std::env::var_os("VBA_PCODE_WORKBOOK_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("docu-generated-vba-workbooks-pcode"));
    let pcode_base = std::env::var_os("VBA_PCODE_OUTPUT_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("docu-generated-vba-pcode-probes"));

    // Never clear caller-owned directories; preserve each run for inspection.
    let workbook_root = create_run_dir(&workbook_base).expect("create workbook run directory");
    let pcode_root = create_run_dir(&pcode_base).expect("create P-code run directory");
    eprintln!(
        "workbooks: {}\np-code: {}",
        workbook_root.display(),
        pcode_root.display()
    );

    run_checked(
        Command::new("powershell")
            .arg("-ExecutionPolicy")
            .arg("Bypass")
            .arg("-File")
            .arg(manifest_dir.join("tests/generated/CheckExcel.ps1"))
            .arg("-Root")
            .arg(&fixture_root)
            .arg("-KeepWorkbooks")
            .arg("-OutputRoot")
            .arg(&workbook_root),
    );

    let workbooks = generated_workbooks(&workbook_root);
    assert!(
        !workbooks.is_empty(),
        "Excel checker did not save any generated workbooks under {}",
        workbook_root.display()
    );

    for workbook in workbooks {
        let case_name = workbook
            .file_stem()
            .and_then(|name| name.to_str())
            .unwrap_or("workbook");
        let output_dir = pcode_root.join(case_name);
        run_checked(
            Command::new("cargo")
                .current_dir(workspace)
                .arg("run")
                .arg("-q")
                .arg("-p")
                .arg("docu")
                .arg("--bin")
                .arg("docu-vba")
                .arg("--")
                .arg(&workbook)
                .arg("--no-print")
                .arg("--pcode-output-dir")
                .arg(&output_dir),
        );
        assert_pcode_trace_dir_has_no_public_marker_rendering(&output_dir);
        if case_name.eq_ignore_ascii_case("pcode-internal-names") {
            assert_pcode_internal_name_fixture(&output_dir);
        }
    }
}

fn create_run_dir(base: &Path) -> std::io::Result<PathBuf> {
    fs::create_dir_all(base)?;
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    for attempt in 0..100 {
        let path = base.join(format!("run-{}-{stamp}-{attempt}", std::process::id()));
        match fs::create_dir(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(error),
        }
    }
    Err(std::io::Error::new(
        std::io::ErrorKind::AlreadyExists,
        "unable to allocate run directory",
    ))
}

#[test]
fn output_runs_preserve_existing_files() {
    let base = create_run_dir(&std::env::temp_dir()).unwrap();
    let sentinel = base.join("existing.txt");
    fs::write(&sentinel, "keep").unwrap();
    let first = create_run_dir(&base).unwrap();
    fs::write(first.join("result.txt"), "first run").unwrap();
    let second = create_run_dir(&base).unwrap();
    assert_ne!(first, second);
    assert_eq!(first.parent(), Some(base.as_path()));
    assert_eq!(second.parent(), Some(base.as_path()));
    assert_eq!(fs::read_to_string(&sentinel).unwrap(), "keep");
    assert_eq!(
        fs::read_to_string(first.join("result.txt")).unwrap(),
        "first run"
    );
    assert_eq!(fs::read_dir(&second).unwrap().count(), 0);
    fs::remove_file(first.join("result.txt")).unwrap();
    fs::remove_file(sentinel).unwrap();
    fs::remove_dir(first).unwrap();
    fs::remove_dir(second).unwrap();
    fs::remove_dir(base).unwrap();
}

fn generated_workbooks(root: &Path) -> Vec<PathBuf> {
    let mut workbooks = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return workbooks;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path
            .extension()
            .and_then(|extension| extension.to_str())
            .is_some_and(|extension| extension.eq_ignore_ascii_case("xlsm"))
        {
            workbooks.push(path);
        }
    }
    workbooks.sort();
    workbooks
}

fn assert_pcode_trace_dir_has_no_public_marker_rendering(output_dir: &Path) {
    let traces = pcode_trace_files(output_dir);
    assert!(
        !traces.is_empty(),
        "docu-vba did not emit any p-code trace files under {}",
        output_dir.display()
    );
    for trace in traces {
        let content = fs::read_to_string(&trace)
            .unwrap_or_else(|error| panic!("unable to read {}: {error}", trace.display()));
        for (index, line) in content.lines().enumerate() {
            let Some(rendered) = line.split("Decompiled      , ").nth(1) else {
                continue;
            };
            if let Some(marker) = pcode_trace_rendering_public_marker(rendered) {
                panic!(
                    "{}:{} leaked public P-code marker {marker}: {}",
                    trace.display(),
                    index + 1,
                    rendered
                );
            }
        }
    }
}

fn assert_pcode_internal_name_fixture(output_dir: &Path) {
    let mut combined_disasm = String::new();
    let mut combined_trace = String::new();
    for path in pcode_artifact_files(output_dir, ".disasm.txt") {
        combined_disasm.push_str(
            &fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("unable to read {}: {error}", path.display())),
        );
        combined_disasm.push('\n');
    }
    for path in pcode_trace_files(output_dir) {
        combined_trace.push_str(
            &fs::read_to_string(&path)
                .unwrap_or_else(|error| panic!("unable to read {}: {error}", path.display())),
        );
        combined_trace.push('\n');
    }

    assert!(
        combined_disasm.contains("Dim opcode=0x005d op_type=0x10"),
        "pcode-internal-names did not compile the WithEvents declaration marker"
    );
    assert!(
        combined_disasm.contains("StartWithExpr opcode=0x0104")
            && combined_disasm.contains("With opcode=0x00f8")
            && combined_disasm.contains("EndWith opcode=0x0071"),
        "pcode-internal-names did not compile With/End With as p-code opcodes"
    );
    assert!(
        combined_disasm.contains("Xor\n") && combined_trace.contains("mask = (1 xor 2)"),
        "pcode-internal-names did not compile/render source Xor as a binary opcode"
    );
    assert!(
        combined_disasm.contains("ArgsMemCallWith flags=0x40 id=0x0186 argc=1")
            && combined_trace.contains("stream[ADODB.Stream].Write(\"abc\")"),
        "pcode-internal-names did not render ArgsMemCallWith id=0x0186 as Write"
    );
}

fn pcode_trace_files(root: &Path) -> Vec<PathBuf> {
    pcode_artifact_files(root, ".trace.txt")
}

fn pcode_artifact_files(root: &Path, suffix: &str) -> Vec<PathBuf> {
    let mut traces = Vec::new();
    let Ok(entries) = fs::read_dir(root) else {
        return traces;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            traces.extend(pcode_artifact_files(&path, suffix));
        } else if path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.ends_with(suffix))
        {
            traces.push(path);
        }
    }
    traces.sort();
    traces
}

fn pcode_trace_rendering_public_marker(rendered: &str) -> Option<&'static str> {
    if rendered.starts_with("db ") {
        return Some("raw db row");
    }
    if rendered.contains("id(0x") {
        return Some("unresolved id");
    }
    if rendered.contains("unresolved_type(") {
        return Some("unresolved type");
    }
    if rendered.to_ascii_lowercase().contains("fallback") {
        return Some("fallback marker");
    }
    let stale_prefixes = [
        "EndIf",
        "ExitSub",
        "ExitFunc",
        "ExitFor",
        "ExitDo",
        "OnError",
        "Label",
        "LineNum",
        "LoopUntil",
        "LoopWhile",
        "DoWhile",
        "DoUntil",
    ];
    stale_prefixes
        .iter()
        .any(|prefix| {
            rendered == *prefix
                || rendered
                    .strip_prefix(prefix)
                    .is_some_and(|rest| rest.starts_with(' '))
        })
        .then_some("stale opcode")
}

fn run_checked(command: &mut Command) {
    let output = command
        .output()
        .unwrap_or_else(|error| panic!("unable to execute {:?}: {error}", command));
    if !output.status.success() {
        panic!(
            "command failed: {:?}\nstatus: {}\nstdout:\n{}\nstderr:\n{}",
            command,
            output.status,
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
