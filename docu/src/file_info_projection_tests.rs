use docu_core::{DocumentMetadata, DocumentSummary};

use crate::file_info_crypto::{build_encryption_structure, build_powerpoint_decryption_structure};
use crate::file_info_model::StructureFeatures;
use crate::file_info_summary::{
    build_direct_features, build_inherited_features, build_metadata_structure,
};
use crate::file_info_sylk::build_sylk_structure;

#[test]
fn file_info_projection_omits_empty_metadata() {
    assert!(build_metadata_structure(&DocumentMetadata::default()).is_none());
}

#[test]
fn file_info_projection_marks_password_presence_only_for_encrypted_files() {
    let mut summary = DocumentSummary {
        file_name: "sample".to_string(),
        size: 0,
        metadata: DocumentMetadata::default(),
        container: docu_core::ContainerKind::Unknown,
        format: docu_core::DocumentFormat::Unknown,
        office_family: docu_core::OfficeFamily::Unknown,
        encrypted: false,
        vba_project: false,
        xlm_macros: None,
        dde_indicators: false,
        dde: Vec::new(),
        exploits: Vec::new(),
        embedded_objects: 0,
        external_relationships: 0,
        recursive_signals: docu_core::DocumentSignals::default(),
        part_count: None,
        stream_count: None,
        storage_count: None,
        warnings: Vec::new(),
        unsupported_features: Vec::new(),
        hints: Vec::new(),
    };

    assert!(!build_encryption_structure(b"", &summary, Some("pw")).password_provided);
    summary.encrypted = true;
    assert!(build_encryption_structure(b"", &summary, Some("pw")).password_provided);
}

#[test]
fn file_info_projection_maps_direct_and_inherited_features() {
    let mut summary = DocumentSummary {
        file_name: "sample".to_string(),
        size: 0,
        metadata: DocumentMetadata::default(),
        container: docu_core::ContainerKind::Unknown,
        format: docu_core::DocumentFormat::Unknown,
        office_family: docu_core::OfficeFamily::Unknown,
        encrypted: false,
        vba_project: true,
        xlm_macros: Some(false),
        dde_indicators: true,
        dde: Vec::new(),
        exploits: Vec::new(),
        embedded_objects: 2,
        external_relationships: 0,
        recursive_signals: docu_core::DocumentSignals::default(),
        part_count: None,
        stream_count: None,
        storage_count: None,
        warnings: Vec::new(),
        unsupported_features: Vec::new(),
        hints: Vec::new(),
    };
    summary.recursive_signals.vba_project = false;
    summary.recursive_signals.xlm_macros = Some(true);
    summary.recursive_signals.dde_indicators = false;
    summary.recursive_signals.exploit_indicators = true;
    summary.recursive_signals.embedded_objects = 0;
    summary.recursive_signals.external_relationships = 3;

    assert_eq!(
        build_direct_features(&summary),
        StructureFeatures {
            vba_project: true,
            xlm_macros: Some(false),
            dde_indicators: true,
            exploit_indicators: false,
            embedded_objects: true,
            external_relationships: false,
        }
    );
    assert_eq!(
        build_inherited_features(&summary),
        StructureFeatures {
            vba_project: false,
            xlm_macros: Some(true),
            dde_indicators: false,
            exploit_indicators: true,
            embedded_objects: false,
            external_relationships: true,
        }
    );
}

#[test]
fn powerpoint_decryption_projection_is_only_attempted_for_encrypted_ppt_with_password() {
    let mut summary = DocumentSummary {
        file_name: "sample.ppt".to_string(),
        size: 0,
        metadata: DocumentMetadata::default(),
        container: docu_core::ContainerKind::Unknown,
        format: docu_core::DocumentFormat::Ppt,
        office_family: docu_core::OfficeFamily::PowerPoint,
        encrypted: false,
        vba_project: false,
        xlm_macros: None,
        dde_indicators: false,
        dde: Vec::new(),
        exploits: Vec::new(),
        embedded_objects: 0,
        external_relationships: 0,
        recursive_signals: docu_core::DocumentSignals::default(),
        part_count: None,
        stream_count: None,
        storage_count: None,
        warnings: Vec::new(),
        unsupported_features: Vec::new(),
        hints: Vec::new(),
    };

    assert!(
        build_powerpoint_decryption_structure(b"not a ppt", &summary, Some("pw"))
            .unwrap()
            .is_none()
    );
    summary.encrypted = true;
    assert!(
        build_powerpoint_decryption_structure(b"not a ppt", &summary, None)
            .unwrap()
            .is_none()
    );
}

#[test]
fn sylk_projection_reports_workbook_shape() {
    let summary = DocumentSummary {
        file_name: "macro.slk".to_string(),
        size: 0,
        metadata: DocumentMetadata::default(),
        container: docu_core::ContainerKind::Unknown,
        format: docu_core::DocumentFormat::Sylk,
        office_family: docu_core::OfficeFamily::Excel,
        encrypted: false,
        vba_project: false,
        xlm_macros: Some(true),
        dde_indicators: false,
        dde: Vec::new(),
        exploits: Vec::new(),
        embedded_objects: 0,
        external_relationships: 0,
        recursive_signals: docu_core::DocumentSignals::default(),
        part_count: None,
        stream_count: None,
        storage_count: None,
        warnings: Vec::new(),
        unsupported_features: Vec::new(),
        hints: Vec::new(),
    };
    let raw = b"ID;Pdocu\r\nO;L;E;D\r\nC;X1;Y1;E1+1\r\nNN;NStart;ER1C1\r\nE\r\n";

    let structure = build_sylk_structure(raw, &summary, &docu_core::AnalysisOptions::default())
        .unwrap()
        .expect("valid SYLK should project");

    assert_eq!(structure.creator.as_deref(), Some("docu"));
    assert!(structure.macro_sheet);
    assert_eq!(structure.rows, 1);
    assert_eq!(structure.columns, 1);
    assert_eq!(structure.cells, 1);
    assert_eq!(structure.formulas, 1);
    assert_eq!(structure.names, 1);
    assert_eq!(structure.record_counts.get("C"), Some(&1));
}
