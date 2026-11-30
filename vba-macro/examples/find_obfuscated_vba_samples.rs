use std::cmp::Reverse;
use std::path::{Path, PathBuf};
use std::{env, fs};

use docu_core::vba::extract_vba_projects;
use vba_macro::{ParseOptions, parse_module};

fn main() {
    let root = env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let mut files = Vec::new();
    collect_files(&root, &mut files);
    files.sort();
    let file_count = files.len();

    let mut reports = Vec::new();
    let mut no_vba = 0usize;
    let mut extraction_errors = 0usize;

    for path in files {
        let projects = match extract_vba_projects(&path) {
            Ok(projects) if projects.is_empty() => {
                no_vba += 1;
                continue;
            }
            Ok(projects) => projects,
            Err(_) => {
                extraction_errors += 1;
                continue;
            }
        };

        let mut report = ObfuscationReport {
            path,
            projects: projects.len(),
            modules: 0,
            parser_diagnostics: 0,
            extraction_warnings: 0,
            protected_projects: 0,
            autoexec_hits: 0,
            sink_hits: 0,
            obfuscator_hits: 0,
            chr_hits: 0,
            concat_hits: 0,
            url_hits: 0,
            base64ish_strings: 0,
            long_strings: 0,
            score: 0,
            tags: Vec::new(),
        };

        for project in projects {
            report.extraction_warnings += project.warnings.len();
            if project.protection.is_some() {
                report.protected_projects += 1;
            }
            for module in project.modules {
                report.modules += 1;
                report.extraction_warnings += module.warnings.len();
                let parsed = parse_module(&module.source, &ParseOptions::default());
                report.parser_diagnostics += parsed.diagnostics.len();
                score_source(&module.source, &mut report);
            }
        }

        report.finish();
        if report.score > 0 {
            reports.push(report);
        }
    }

    reports.sort_by_key(|report| Reverse(report.score));

    println!("scanned {file_count} files under {}", root.display());
    println!("no VBA: {no_vba}");
    println!("extraction errors: {extraction_errors}");
    println!("obfuscated/sink candidates: {}", reports.len());
    println!();

    for report in reports.iter().take(40) {
        println!(
            "{} score={} projects={} modules={} diagnostics={} warnings={} protected={} autoexec={} sinks={} obfuscators={} chr={} concat={} urls={} base64ish={} long_strings={} tags={}",
            report.path.display(),
            report.score,
            report.projects,
            report.modules,
            report.parser_diagnostics,
            report.extraction_warnings,
            report.protected_projects,
            report.autoexec_hits,
            report.sink_hits,
            report.obfuscator_hits,
            report.chr_hits,
            report.concat_hits,
            report.url_hits,
            report.base64ish_strings,
            report.long_strings,
            report.tags.join("|"),
        );
    }
}

#[derive(Debug)]
struct ObfuscationReport {
    path: PathBuf,
    projects: usize,
    modules: usize,
    parser_diagnostics: usize,
    extraction_warnings: usize,
    protected_projects: usize,
    autoexec_hits: usize,
    sink_hits: usize,
    obfuscator_hits: usize,
    chr_hits: usize,
    concat_hits: usize,
    url_hits: usize,
    base64ish_strings: usize,
    long_strings: usize,
    score: usize,
    tags: Vec<String>,
}

impl ObfuscationReport {
    fn finish(&mut self) {
        self.score = self.autoexec_hits * 8
            + self.sink_hits * 12
            + self.obfuscator_hits * 8
            + self.chr_hits * 2
            + self.concat_hits.min(80)
            + self.url_hits * 8
            + self.base64ish_strings * 5
            + self.long_strings * 3;

        if self.parser_diagnostics > 0 || self.extraction_warnings > 0 {
            self.score = self.score.saturating_sub(20);
        }
        if self.protected_projects > 0 {
            self.tags.push("protected".to_string());
        }
        if self.autoexec_hits > 0 {
            self.tags.push("autoexec".to_string());
        }
        if self.sink_hits > 0 {
            self.tags.push("sink".to_string());
        }
        if self.obfuscator_hits > 0 || self.chr_hits > 8 || self.concat_hits > 20 {
            self.tags.push("string-builder".to_string());
        }
        if self.url_hits > 0 {
            self.tags.push("url".to_string());
        }
        if self.parser_diagnostics > 0 {
            self.tags.push("parser-diagnostics".to_string());
        }
        if self.extraction_warnings > 0 {
            self.tags.push("extraction-warning".to_string());
        }
    }
}

fn score_source(source: &str, report: &mut ObfuscationReport) {
    let lower = source.to_ascii_lowercase();

    for needle in [
        "autoopen",
        "auto_open",
        "document_open",
        "workbook_open",
        "autoexec",
        "auto_open",
    ] {
        report.autoexec_hits += lower.matches(needle).count();
    }

    for needle in [
        "shell(",
        ".run",
        "shellexecute",
        "createobject",
        "getobject",
        "wscript.shell",
        "winmgmts:",
        "urlmon",
        "urldownloadtofile",
        "msxml2.xmlhttp",
        "winhttprequest",
        "adodb.stream",
        "powershell",
        "cmd.exe",
        "rundll32",
        "regsvr32",
    ] {
        report.sink_hits += lower.matches(needle).count();
    }

    for needle in [
        "strreverse",
        "replace(",
        "split(",
        "join(",
        "mid(",
        "mid$(",
        "left(",
        "left$(",
        "right(",
        "right$(",
        "environ(",
        "execute",
        "eval(",
    ] {
        report.obfuscator_hits += lower.matches(needle).count();
    }

    report.chr_hits += lower.matches("chr(").count();
    report.chr_hits += lower.matches("chr$(").count();
    report.chr_hits += lower.matches("chrw(").count();
    report.chr_hits += lower.matches("chrw$(").count();
    report.concat_hits += source.matches('&').count();
    report.url_hits += lower.matches("http://").count();
    report.url_hits += lower.matches("https://").count();

    for string_literal in string_literals(source) {
        if string_literal.len() >= 80 {
            report.long_strings += 1;
        }
        if looks_base64ish(&string_literal) {
            report.base64ish_strings += 1;
        }
    }
}

fn string_literals(source: &str) -> Vec<String> {
    let mut literals = Vec::new();
    let mut chars = source.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch != '"' {
            continue;
        }
        let mut value = String::new();
        while let Some(ch) = chars.next() {
            if ch == '"' {
                if chars.peek() == Some(&'"') {
                    chars.next();
                    value.push('"');
                    continue;
                }
                break;
            }
            value.push(ch);
        }
        literals.push(value);
    }
    literals
}

fn looks_base64ish(value: &str) -> bool {
    let trimmed = value.trim();
    trimmed.len() >= 40
        && trimmed.len() % 4 == 0
        && trimmed
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || matches!(ch, '+' | '/' | '='))
}

fn collect_files(root: &Path, files: &mut Vec<PathBuf>) {
    if !root.exists() {
        return;
    }
    for entry in fs::read_dir(root)
        .unwrap_or_else(|error| panic!("unable to read {}: {error}", root.display()))
    {
        let path = entry
            .unwrap_or_else(|error| panic!("unable to read entry in {}: {error}", root.display()))
            .path();
        if path.is_dir() {
            collect_files(&path, files);
        } else {
            files.push(path);
        }
    }
}
