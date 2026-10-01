use std::path::{Path, PathBuf};

use docu_core::vba::{VbaModule, safe_module_file_name};

pub fn module_output_path(
    output_dir: &Path,
    project_index: usize,
    module_index: usize,
    module: &VbaModule,
) -> PathBuf {
    let mut file_name = safe_module_file_name(module_index + 1, module);
    if project_index > 0 {
        let prefixed = format!(
            "project{}_{}",
            project_index + 1,
            file_name.to_string_lossy()
        );
        file_name = PathBuf::from(prefixed);
    }
    output_dir.join(file_name)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use docu_core::vba::{VbaModule, VbaModuleKind};

    use super::module_output_path;

    #[test]
    fn module_output_path_prefixes_secondary_projects() {
        let module = VbaModule {
            name: "Module1".to_string(),
            stream_name: "Module1".to_string(),
            doc_string: None,
            kind: VbaModuleKind::Procedural,
            stream_size: 0,
            stream_sha256: String::new(),
            source_offset: 0,
            source: String::new(),
            source_bytes: Vec::new(),
            pcode: None,
            warnings: Vec::new(),
        };

        assert_eq!(
            module_output_path(Path::new("out"), 0, 0, &module),
            Path::new("out").join("Module1.bas")
        );
        assert_eq!(
            module_output_path(Path::new("out"), 1, 0, &module),
            Path::new("out").join("project2_Module1.bas")
        );
    }
}
