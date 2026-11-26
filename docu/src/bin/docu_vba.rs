use std::fs;
use std::path::PathBuf;

use clap::Parser;
use docu::{
    DocumentRuntime, module_output_path, prepare_module_pcode_artifacts,
    runtime_modules_for_project,
};
use docu_core::vba::{
    VbaExtractionOptions, VbaModule, VbaProject, extract_vba_projects_with_options,
};
use vba_macro::{EmulationOptions, emulate};

#[derive(Debug, Parser)]
#[command(name = "docu-vba")]
#[command(version)]
#[command(about = "Extract VBA modules or emulate source VBA and compiled P-code")]
struct Args {
    /// Office document or VBA project to inspect.
    #[arg(value_name = "FILE_PATH")]
    file: PathBuf,

    /// Write the extracted source modules to this directory.
    #[arg(short = 'o', long = "output-dir", value_name = "DIR")]
    output_dir: Option<PathBuf>,

    /// Omit module source text from the console output.
    #[arg(long = "no-print")]
    no_print: bool,

    /// Emulate the VBA source and print its trace.
    #[arg(long = "macro", conflicts_with = "pcode_emulation")]
    macro_emulation: bool,

    /// Emulate compiled VBA P-code and print its trace.
    #[arg(long = "pcode", conflicts_with = "macro_emulation")]
    pcode_emulation: bool,

    /// Write compiled bytes, disassembly, and other P-code artifacts to this directory.
    #[arg(long = "pcode-output-dir", value_name = "DIR")]
    pcode_output_dir: Option<PathBuf>,

    /// Start source emulation (--macro) at this procedure; repeat for multiple entrypoints.
    #[arg(long = "entry", value_name = "PROCEDURE")]
    entrypoints: Vec<String>,
}

fn main() {
    let args = Args::parse();
    if let Err(error) = run(&args) {
        eprintln!("Error: {error}");
        std::process::exit(1);
    }
}

fn run(args: &Args) -> Result<(), Box<dyn std::error::Error>> {
    let summary = docu_core::analyze_document(&args.file)?;
    let projects = extract_vba_projects_with_options(
        &args.file,
        &VbaExtractionOptions {
            project_codepage_hint: summary.metadata.codepage,
        },
    )?;
    if projects.is_empty() {
        println!("No VBA project found.");
        return Ok(());
    }

    if let Some(output_dir) = &args.output_dir {
        fs::create_dir_all(output_dir)?;
    }
    if let Some(output_dir) = &args.pcode_output_dir {
        fs::create_dir_all(output_dir)?;
    }
    let runtime = if args.macro_emulation || args.pcode_emulation || args.pcode_output_dir.is_some()
    {
        Some(DocumentRuntime::from_path(&args.file)?)
    } else {
        None
    };

    println!("VBA projects: {}", projects.len());
    for (project_index, project) in projects.iter().enumerate() {
        println!();
        println!("Project {}: {}", project_index + 1, project.source_path);
        match project.codepage {
            Some(codepage) => println!("  codepage: {codepage}"),
            None => println!("  codepage: unknown"),
        }
        println!("  name: {}", optional_value(&project.properties.name));
        println!("  id: {}", optional_value(&project.properties.id));
        if let Some(description) = &project.properties.description {
            println!("  description: {description}");
        }
        if let Some(help_file) = &project.properties.help_file {
            println!("  help file: {help_file}");
        }
        if let Some(help_context_id) = &project.properties.help_context_id {
            println!("  help context id: {help_context_id}");
        }
        if let Some(version) = &project.properties.version_compatible32 {
            println!("  version compatible32: {version}");
        }
        print_emulation_choice_hint(args, project);
        println!("  project entries: {}", project.entries.len());
        for entry in &project.entries {
            println!(
                "    {}: {} ({})",
                entry.kind.label(),
                entry.name,
                entry.raw_value
            );
        }
        println!("  host extenders: {}", project.host_extenders.len());
        for extender in &project.host_extenders {
            println!(
                "    {}: {} {} ({})",
                extender.id,
                extender.guid.as_deref().unwrap_or("unknown-guid"),
                extender.name.as_deref().unwrap_or("unknown-name"),
                extender.raw_value
            );
        }
        println!("  workspace entries: {}", project.workspace.len());
        for entry in &project.workspace {
            println!("    {}: {}", entry.name, entry.raw_value);
        }
        println!("  references: {}", project.references.len());
        if project.reference_details.is_empty() {
            for reference in &project.references {
                println!("    {reference}");
            }
        } else {
            for reference in &project.reference_details {
                let target = reference
                    .path
                    .as_deref()
                    .or(reference.description.as_deref())
                    .unwrap_or("unknown-target");
                println!(
                    "    {}: {} {} {} ({})",
                    reference.kind.label(),
                    reference.name.as_deref().unwrap_or("unnamed"),
                    reference.guid.as_deref().unwrap_or("unknown-guid"),
                    target,
                    reference.raw_value
                );
            }
        }
        println!(
            "  unknown project records: {}",
            project.unknown_records.len()
        );
        for record in &project.unknown_records {
            println!("    {}={}", record.key, record.value);
        }
        match &project.protection {
            Some(protection) => println!(
                "  protected: yes (CMG: {}, DPB: {}, GC: {})",
                protection.cmg_len, protection.dpb_len, protection.gc_len
            ),
            None => println!("  protected: no"),
        }
        println!("  modules: {}", project.modules.len());
        for warning in &project.warnings {
            println!("  warning: {warning}");
        }

        for (module_index, module) in project.modules.iter().enumerate() {
            print_module_header(module_index, module);
            if let Some(output_dir) = &args.output_dir {
                let path = module_output_path(output_dir, project_index, module_index, module);
                fs::write(&path, module.source.as_bytes())?;
                println!("  saved: {}", path.display());
            }
            if let Some(output_dir) = &args.pcode_output_dir {
                write_module_pcode_artifacts(
                    output_dir,
                    project_index,
                    module_index,
                    project,
                    module,
                    runtime.as_ref(),
                )?;
            }
            for warning in &module.warnings {
                println!("  warning: {warning}");
            }
            if !args.no_print {
                println!();
                println!("{}", module.source);
                if !module.source.ends_with('\n') {
                    println!();
                }
            }
        }

        if !project.form_properties.is_empty() {
            println!("  form properties: {}", project.form_properties.len());
            for property in &project.form_properties {
                println!(
                    "    {}.{}: {}",
                    property.form,
                    property.property,
                    preview_value(&property.value)
                );
            }
        }

        if !project.form_controls.is_empty() {
            println!("  form controls: {}", project.form_controls.len());
            for control in &project.form_controls {
                println!(
                    "    {}.Controls({}){}.{}: {}",
                    control.form,
                    control.index,
                    control
                        .name
                        .as_deref()
                        .map(|name| format!(" [{name}]"))
                        .unwrap_or_default(),
                    control.property,
                    preview_value(&control.value)
                );
            }
        }

        if !project.form_strings.is_empty() {
            println!("  form strings: {}", project.form_strings.len());
            for value in &project.form_strings {
                println!(
                    "    {}[{}]: {}",
                    value.form,
                    value.index,
                    preview_value(&value.value)
                );
            }
        }

        if args.macro_emulation {
            let runtime_modules = runtime_modules_for_project(project, project_index);
            let options = EmulationOptions {
                entrypoints: args.entrypoints.clone(),
                host_data: runtime
                    .as_ref()
                    .map(|runtime| runtime.vba_host_data(project))
                    .unwrap_or_default(),
                ..EmulationOptions::default()
            };
            let result = emulate(&runtime_modules, &options);
            println!();
            println!("Emulation Trace:");
            if result.records.is_empty() {
                println!("  <empty>");
            } else {
                println!("{}", result.render());
            }
            for warning in result.warnings {
                println!("  warning: {warning}");
            }
        }
        if args.pcode_emulation {
            println!();
            println!("P-code Emulation Trace:");
            let trace = render_project_pcode_trace(project_index, project, runtime.as_ref())?;
            if trace.is_empty() {
                println!("  <empty>");
            } else {
                print!("{trace}");
                if !trace.ends_with('\n') {
                    println!();
                }
            }
        }
    }

    Ok(())
}

fn print_emulation_choice_hint(args: &Args, project: &VbaProject) {
    if !project_has_source(project) || !project_has_pcode(project) {
        return;
    }
    if args.macro_emulation {
        println!(
            "  hint: compiled VBA P-code is also present but source VBA emulation was selected; use `docu-vba <file> --pcode` to emulate that path."
        );
    } else if args.pcode_emulation {
        println!(
            "  hint: VBA source is also present but P-code emulation was selected; use `docu-vba <file> --macro` to emulate that path."
        );
    } else {
        println!(
            "  hint: VBA source and compiled P-code are both present; use `docu-vba <file> --macro` or `docu-vba <file> --pcode` for focused emulation."
        );
    }
}

fn project_has_source(project: &VbaProject) -> bool {
    project
        .modules
        .iter()
        .any(|module| !module.source.trim().is_empty())
}

fn project_has_pcode(project: &VbaProject) -> bool {
    project.modules.iter().any(|module| module.pcode.is_some())
}

fn render_project_pcode_trace(
    project_index: usize,
    project: &VbaProject,
    runtime: Option<&DocumentRuntime>,
) -> Result<String, Box<dyn std::error::Error>> {
    let mut trace = String::new();
    for module in &project.modules {
        let Some(pcode) = &module.pcode else {
            continue;
        };
        let prepared = prepare_module_pcode_artifacts(project, module, pcode, runtime)?;
        trace.push_str(&prepared.render_decompiled_trace());
        let runtime_trace = prepared.standalone_runtime_trace_text();
        if !runtime_trace.is_empty() {
            trace.push_str(&runtime_trace);
            trace.push('\n');
        }
    }
    if !trace.is_empty() {
        trace.insert_str(
            0,
            &format!(
                "{:<48} , {:<15} , project={} source={}\n",
                "PCODE:project",
                "Decode",
                project_index + 1,
                project.source_path
            ),
        );
    }
    Ok(trace)
}

fn optional_value(value: &Option<String>) -> &str {
    value.as_deref().unwrap_or("unknown")
}

fn preview_value(value: &str) -> String {
    const LIMIT: usize = 96;
    if value.chars().count() <= LIMIT {
        return format!("{value:?}");
    }
    let preview = value.chars().take(LIMIT).collect::<String>();
    format!("{preview:?}... ({} chars)", value.chars().count())
}

fn print_module_header(index: usize, module: &VbaModule) {
    println!();
    println!(
        "Module {}: {} ({}, stream: {}, bytes: {})",
        index + 1,
        module.name,
        module.kind.label(),
        module.stream_name,
        module.source_bytes.len()
    );
    if let Some(doc_string) = &module.doc_string {
        println!("  doc string: {doc_string}");
    }
}

fn write_module_pcode_artifacts(
    output_dir: &PathBuf,
    project_index: usize,
    module_index: usize,
    project: &VbaProject,
    module: &VbaModule,
    runtime: Option<&DocumentRuntime>,
) -> Result<(), Box<dyn std::error::Error>> {
    let Some(pcode) = &module.pcode else {
        return Ok(());
    };
    let prepared = prepare_module_pcode_artifacts(project, module, pcode, runtime)?;
    let stem = format!(
        "{:02}-{:02}-{}",
        project_index + 1,
        module_index + 1,
        artifact_name(&module.name)
    );
    fs::create_dir_all(output_dir)?;
    fs::write(
        output_dir.join(format!("{stem}.bin")),
        &pcode.compiled_bytes,
    )?;
    fs::write(
        output_dir.join(format!("{stem}.disasm.txt")),
        prepared.render_disassembly(),
    )?;
    fs::write(
        output_dir.join(format!("{stem}.ir.txt")),
        prepared.render_lifted_ir(),
    )?;
    fs::write(
        output_dir.join(format!("{stem}.cfg.txt")),
        prepared.render_control_flow_summary(),
    )?;
    if let Some(ids) = prepared.id_references() {
        fs::write(
            output_dir.join(format!("{stem}.ids.yml")),
            serde_yaml::to_string(&ids)?,
        )?;
    }
    if !pcode.identifiers.is_empty() {
        fs::write(
            output_dir.join(format!("{stem}.identifiers.yml")),
            serde_yaml::to_string(&pcode.identifiers)?,
        )?;
    }
    let mut trace = prepared.render_decompiled_trace();
    let runtime_trace = prepared.standalone_runtime_trace_text();
    if !runtime_trace.is_empty() {
        trace.push_str(&runtime_trace);
        trace.push('\n');
    }
    if !trace.is_empty() {
        fs::write(output_dir.join(format!("{stem}.trace.txt")), trace)?;
    }
    println!("  p-code saved: {}", output_dir.join(stem).display());
    Ok(())
}

fn artifact_name(name: &str) -> String {
    let safe = name
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || matches!(ch, '_' | '-' | '.') {
                ch
            } else {
                '_'
            }
        })
        .collect::<String>();
    if safe.is_empty() {
        "module".to_string()
    } else {
        safe
    }
}
