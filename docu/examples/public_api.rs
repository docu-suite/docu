use docu::{
    DocumentEmulationOptions, DocumentRuntime, FILE_INFO_PROTO, FileInfoOptions,
    PreparedPcodeModule, TRACE_PROTO, VbaExecutionSource, module_output_path,
    prepare_module_pcode_artifacts, render_document_emulation_bytes_output, render_file_info_bytes,
    runtime_modules_for_project,
};
use docu_core::vba::{
    VbaModule, VbaModuleKind, VbaPcodeInspection, VbaProject, VbaProjectProperties,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw = br"{\rtf1\ansi public api sample}";

    let file_info = render_file_info_bytes("sample.rtf", raw, &FileInfoOptions::default())?;
    let runtime = DocumentRuntime::from_bytes("sample.rtf", raw)?;
    assert!(FILE_INFO_PROTO.contains("message FileInfo"));
    assert!(TRACE_PROTO.contains("message Trace"));
    assert_eq!(
        VbaExecutionSource::parse("auto"),
        Ok(VbaExecutionSource::Auto)
    );
    let vba_module = VbaModule {
        name: "Module1".to_string(),
        stream_name: "Module1".to_string(),
        doc_string: None,
        kind: VbaModuleKind::Procedural,
        stream_size: 0,
        stream_sha256: String::new(),
        source_offset: 0,
        source: "Sub AutoOpen()\nEnd Sub\n".to_string(),
        source_bytes: Vec::new(),
        pcode: None,
        warnings: Vec::new(),
    };
    let vba_project = VbaProject {
        source_path: "sample.rtf/vbaProject.bin".to_string(),
        source_sha256: String::new(),
        codepage: None,
        properties: VbaProjectProperties::default(),
        entries: Vec::new(),
        host_extenders: Vec::new(),
        workspace: Vec::new(),
        references: Vec::new(),
        reference_details: Vec::new(),
        unknown_records: Vec::new(),
        protection: None,
        form_properties: Vec::new(),
        form_controls: Vec::new(),
        form_strings: Vec::new(),
        modules: vec![vba_module.clone()],
        warnings: Vec::new(),
    };
    let runtime_modules = runtime_modules_for_project(&vba_project, 0);
    let module_path = module_output_path(std::path::Path::new("out"), 0, 0, &vba_module);
    let _prepare_pcode: fn(
        &VbaProject,
        &VbaModule,
        &VbaPcodeInspection,
        Option<&DocumentRuntime>,
    ) -> Result<PreparedPcodeModule, Box<dyn std::error::Error>> = prepare_module_pcode_artifacts;
    let emulation = render_document_emulation_bytes_output(
        "sample.rtf",
        "sample.rtf",
        raw,
        &DocumentEmulationOptions {
            max_emulation_steps: Some(16),
            ..DocumentEmulationOptions::default()
        },
    )?;

    println!(
        "file_info_first_line={}",
        file_info.lines().next().unwrap_or("")
    );
    println!("runtime_file={}", runtime.file_name());
    println!("vba_modules={}", runtime_modules.len());
    println!("module_path={}", module_path.display());
    println!("trace_records={}", emulation.trace_model().records().len());
    Ok(())
}
