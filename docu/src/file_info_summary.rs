use docu_core::{DocumentMetadata, DocumentSummary};

use crate::file_info_model::{DocumentMetadataStructure, StructureFeatures};

pub(crate) fn build_metadata_structure(
    metadata: &DocumentMetadata,
) -> Option<DocumentMetadataStructure> {
    (!metadata.is_empty()).then(|| DocumentMetadataStructure {
        codepage: metadata.codepage,
        title: metadata.title.clone(),
        subject: metadata.subject.clone(),
        author: metadata.author.clone(),
        last_saved_by: metadata.last_saved_by.clone(),
        company: metadata.company.clone(),
        manager: metadata.manager.clone(),
        application: metadata.application.clone(),
        created: metadata.created.clone(),
        modified: metadata.modified.clone(),
    })
}

pub(crate) fn build_direct_features(summary: &DocumentSummary) -> StructureFeatures {
    StructureFeatures {
        vba_project: summary.vba_project,
        xlm_macros: summary.xlm_macros,
        dde_indicators: summary.dde_indicators,
        exploit_indicators: !summary.exploits.is_empty(),
        embedded_objects: summary.embedded_objects > 0,
        external_relationships: summary.external_relationships > 0,
    }
}

pub(crate) fn build_inherited_features(summary: &DocumentSummary) -> StructureFeatures {
    StructureFeatures {
        vba_project: summary.recursive_signals.vba_project,
        xlm_macros: summary.recursive_signals.xlm_macros,
        dde_indicators: summary.recursive_signals.dde_indicators,
        exploit_indicators: summary.recursive_signals.exploit_indicators,
        embedded_objects: summary.recursive_signals.embedded_objects > 0,
        external_relationships: summary.recursive_signals.external_relationships > 0,
    }
}
