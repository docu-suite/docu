use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::fs::File;
use std::io::{Cursor, Read};
use std::path::{Path, PathBuf};

use chrono::{DateTime, Utc};
use encoding_rs::Encoding;
use serde::Serialize;
use zip::ZipArchive;

use crate::biff::{
    BiffRecordIter, BiffTextEncoding, BiffVersion, RECORD_CODE_PAGE, RECORD_EXTERN_NAME,
    RECORD_SUPBOOK, has_biff_workbook_stream, looks_like_raw_biff_workbook, parse_biff_codepage,
    parse_biff_extern_name_record, parse_biff_string, parse_biff_version,
    read_biff_workbook_stream, scan_biff_workbook_stream_flags,
};
use crate::ooxml::{is_zip_checksum_error, is_zip_read_recoverable_as_missing};
use crate::xlsb::{XlsbRecordIter, decode_xlsb_wide_string};
use crate::{DdeFormat, DdeIndicator, DdeKind, ExploitIndicator, UnsupportedFeature};

// [MS-CFB] 2.2 Compound File Header signature.
const CFB_MAGIC: &[u8] = &[0xD0, 0xCF, 0x11, 0xE0, 0xA1, 0xB1, 0x1A, 0xE1];
// [ECMA-376] OPC packages are ZIP containers with Office content-type parts.
const ZIP_MAGIC: &[u8] = &[0x50, 0x4B];
const MAX_SCAN_BYTES: usize = 1024 * 1024;
const XLSB_BRT_BEGIN_SUP_BOOK: u16 = 0x0168;
const XLSB_BRT_BEGIN_DDE_ITEM: u16 = 0x0241;
const XLSB_EXTERNAL_REFERENCE_DDE: u16 = 0x0001;

// [MS-OLEPS] SummaryInformation and DocumentSummaryInformation property sets.
const SUMMARY_INFORMATION_STREAM: &str = "/\u{0005}SummaryInformation";
const DOCUMENT_SUMMARY_INFORMATION_STREAM: &str = "/\u{0005}DocumentSummaryInformation";
#[derive(Debug, thiserror::Error)]
pub enum DocuCoreError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("ZIP error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("XML parse error: {0}")]
    Xml(#[from] roxmltree::Error),
    #[error("invalid input: {0}")]
    InvalidInput(String),
    #[error("unsupported: {0}")]
    Unsupported(String),
}

pub type Result<T> = std::result::Result<T, DocuCoreError>;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ContainerKind {
    Cfb,
    OleObject,
    Biff,
    OoxmlZip,
    OoxmlEncryptedPackage,
    OneNote,
    Xml,
    Rtf,
    Text,
    Csv,
    Zip,
    Unknown,
}

impl ContainerKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Cfb => "CFB compound file",
            Self::OleObject => "MS-OLEDS OLE object",
            Self::Biff => "BIFF workbook stream",
            Self::OoxmlZip => "OPC/OOXML ZIP package",
            Self::OoxmlEncryptedPackage => "encrypted OOXML package in CFB",
            Self::OneNote => "OneNote revision store file",
            Self::Xml => "XML document",
            Self::Rtf => "RTF document",
            Self::Text => "text document",
            Self::Csv => "text/CSV-like document",
            Self::Zip => "ZIP archive",
            Self::Unknown => "unknown",
        }
    }
}

impl fmt::Display for ContainerKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum OfficeFamily {
    Excel,
    Word,
    PowerPoint,
    Publisher,
    Outlook,
    OneNote,
    Unknown,
}

impl OfficeFamily {
    pub fn label(self) -> &'static str {
        match self {
            Self::Excel => "Excel",
            Self::Word => "Word",
            Self::PowerPoint => "PowerPoint",
            Self::Publisher => "Publisher",
            Self::Outlook => "Outlook",
            Self::OneNote => "OneNote",
            Self::Unknown => "unknown",
        }
    }
}

impl fmt::Display for OfficeFamily {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum DocumentFormat {
    Xls,
    Xlsb,
    Xlsm,
    Xlsx,
    Xltm,
    Xltx,
    Xlam,
    Sylk,
    Doc,
    Docm,
    Docx,
    WordXml,
    Dotm,
    Dotx,
    Ppt,
    Ppa,
    Ppsm,
    Ppsx,
    Potm,
    Potx,
    Pptm,
    Pptx,
    Ppam,
    Pub,
    OutlookMsg,
    OutlookTemplate,
    OutlookFileAttachment,
    InternetMessage,
    InternetShortcut,
    ShellLink,
    OneNoteSection,
    AutodeskInventorPart,
    Rtf,
    VbaSource,
    OfficeTheme,
    OfficeThemeOverride,
    OfficeDrawingRestore,
    OfficeChartLegacy,
    OfficePresentationAuxiliary,
    SpreadsheetXml2003,
    Csv,
    Zip,
    OoxmlEncrypted,
    OleObject,
    Xps,
    Unknown,
}

impl DocumentFormat {
    pub fn family(self) -> OfficeFamily {
        match self {
            Self::Xls
            | Self::Xlsb
            | Self::Xlsm
            | Self::Xlsx
            | Self::Xltm
            | Self::Xltx
            | Self::Xlam
            | Self::Sylk
            | Self::SpreadsheetXml2003 => OfficeFamily::Excel,
            // RTF 1.9.1 is a word-processing interchange format supported by
            // Word; classify it with Word-family documents for suite summaries.
            Self::Doc
            | Self::Docm
            | Self::Docx
            | Self::WordXml
            | Self::Dotm
            | Self::Dotx
            | Self::Rtf => OfficeFamily::Word,
            Self::Ppt
            | Self::Ppa
            | Self::Ppsm
            | Self::Ppsx
            | Self::Potm
            | Self::Potx
            | Self::Pptm
            | Self::Pptx
            | Self::Ppam
            | Self::OfficePresentationAuxiliary => OfficeFamily::PowerPoint,
            Self::Pub => OfficeFamily::Publisher,
            Self::OutlookMsg
            | Self::OutlookTemplate
            | Self::OutlookFileAttachment
            | Self::InternetMessage => OfficeFamily::Outlook,
            Self::OneNoteSection => OfficeFamily::OneNote,
            _ => OfficeFamily::Unknown,
        }
    }

    pub fn is_excel(self) -> bool {
        self.family() == OfficeFamily::Excel
    }

    pub fn extension(self) -> Option<&'static str> {
        match self {
            Self::Xls => Some("xls"),
            Self::Xlsb => Some("xlsb"),
            Self::Xlsm => Some("xlsm"),
            Self::Xlsx => Some("xlsx"),
            Self::Xltm => Some("xltm"),
            Self::Xltx => Some("xltx"),
            Self::Xlam => Some("xlam"),
            Self::Sylk => Some("slk"),
            Self::Doc => Some("doc"),
            Self::Docm => Some("docm"),
            Self::Docx => Some("docx"),
            Self::WordXml => Some("xml"),
            Self::Dotm => Some("dotm"),
            Self::Dotx => Some("dotx"),
            Self::Ppt => Some("ppt"),
            Self::Ppa => Some("ppa"),
            Self::Ppsm => Some("ppsm"),
            Self::Ppsx => Some("ppsx"),
            Self::Potm => Some("potm"),
            Self::Potx => Some("potx"),
            Self::Pptm => Some("pptm"),
            Self::Pptx => Some("pptx"),
            Self::Ppam => Some("ppam"),
            Self::Pub => Some("pub"),
            Self::OutlookMsg => Some("msg"),
            Self::OutlookTemplate => Some("oft"),
            Self::InternetMessage => Some("eml"),
            Self::InternetShortcut => Some("url"),
            Self::ShellLink => Some("lnk"),
            Self::OneNoteSection => Some("one"),
            Self::AutodeskInventorPart => Some("ipt"),
            Self::Rtf => Some("rtf"),
            Self::VbaSource => Some("vba"),
            Self::OfficeTheme => Some("thmx"),
            Self::SpreadsheetXml2003 => Some("xml"),
            Self::Csv => Some("csv"),
            Self::Zip => Some("zip"),
            Self::Xps => Some("xps"),
            Self::OutlookFileAttachment
            | Self::OfficeThemeOverride
            | Self::OfficeDrawingRestore
            | Self::OfficeChartLegacy
            | Self::OfficePresentationAuxiliary
            | Self::OoxmlEncrypted
            | Self::OleObject
            | Self::Unknown => None,
        }
    }

    pub fn corpus_format_label(self) -> Option<&'static str> {
        match self {
            Self::OutlookFileAttachment => Some("outlook-file-attachment"),
            Self::OfficeTheme => Some("office-theme"),
            Self::OfficeThemeOverride => Some("office-theme-override"),
            Self::OfficeDrawingRestore => Some("office-drawing-restore"),
            Self::OfficeChartLegacy => Some("office-chart-legacy"),
            Self::OfficePresentationAuxiliary => Some("office-presentation-auxiliary"),
            Self::SpreadsheetXml2003 => Some("spreadsheet-xml-2003"),
            Self::WordXml => Some("word-xml"),
            Self::ShellLink => Some("lnk"),
            Self::OoxmlEncrypted => Some("encrypted-ooxml"),
            Self::OleObject => Some("ole-object"),
            Self::Unknown => None,
            _ => self.extension(),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Xls => "Excel 97-2003 workbook (.xls)",
            Self::Xlsb => "Excel binary workbook (.xlsb)",
            Self::Xlsm => "Excel macro-enabled workbook (.xlsm)",
            Self::Xlsx => "Excel workbook (.xlsx)",
            Self::Xltm => "Excel macro-enabled template (.xltm)",
            Self::Xltx => "Excel template (.xltx)",
            Self::Xlam => "Excel macro-enabled add-in (.xlam)",
            Self::Sylk => "Excel SYLK spreadsheet (.slk)",
            Self::Doc => "Word 97-2003 document (.doc)",
            Self::Docm => "Word macro-enabled document (.docm)",
            Self::Docx => "Word document (.docx)",
            Self::WordXml => "Word XML document",
            Self::Dotm => "Word macro-enabled template (.dotm)",
            Self::Dotx => "Word template (.dotx)",
            Self::Ppt => "PowerPoint 97-2003 presentation (.ppt)",
            Self::Ppa => "PowerPoint 97-2003 add-in or wizard (.ppa/.pwz)",
            Self::Ppsm => "PowerPoint macro-enabled slideshow (.ppsm)",
            Self::Ppsx => "PowerPoint slideshow (.ppsx)",
            Self::Potm => "PowerPoint macro-enabled template (.potm)",
            Self::Potx => "PowerPoint template (.potx)",
            Self::Pptm => "PowerPoint macro-enabled presentation (.pptm)",
            Self::Pptx => "PowerPoint presentation (.pptx)",
            Self::Ppam => "PowerPoint macro-enabled add-in (.ppam)",
            Self::Pub => "Microsoft Publisher document (.pub)",
            Self::OutlookMsg => "Outlook 97-2003 item file (.msg)",
            Self::OutlookTemplate => "Outlook 97-2003 item template (.oft)",
            Self::OutlookFileAttachment => "Outlook file attachment OLE object",
            Self::InternetMessage => "Internet message (.eml/message-rfc822)",
            Self::InternetShortcut => "Internet Shortcut (.url)",
            Self::ShellLink => "Windows Shell Link (.lnk)",
            Self::OneNoteSection => "OneNote section (.one)",
            Self::AutodeskInventorPart => "Autodesk Inventor part document (.ipt)",
            Self::Rtf => "Rich Text Format document (.rtf)",
            Self::VbaSource => "VBA source module",
            Self::OfficeTheme => "Office theme package (.thmx)",
            Self::OfficeThemeOverride => "Office theme override package",
            Self::OfficeDrawingRestore => "Office drawing restore package",
            Self::OfficeChartLegacy => "Office chart legacy package",
            Self::OfficePresentationAuxiliary => "Office presentation auxiliary package",
            Self::SpreadsheetXml2003 => "Excel 2003 XML spreadsheet",
            Self::Csv => "CSV-like text",
            Self::Zip => "ZIP archive",
            Self::OoxmlEncrypted => "encrypted OOXML package",
            Self::OleObject => "MS-OLEDS OLE object",
            Self::Xps => "XML Paper Specification package (.xps)",
            Self::Unknown => "unknown",
        }
    }
}

impl fmt::Display for DocumentFormat {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct DocumentSummary {
    pub file_name: String,
    pub size: u64,
    pub metadata: DocumentMetadata,
    pub container: ContainerKind,
    pub format: DocumentFormat,
    pub office_family: OfficeFamily,
    pub encrypted: bool,
    pub vba_project: bool,
    pub xlm_macros: Option<bool>,
    pub dde_indicators: bool,
    pub dde: Vec<DdeIndicator>,
    pub exploits: Vec<ExploitIndicator>,
    pub embedded_objects: usize,
    pub external_relationships: usize,
    pub recursive_signals: DocumentSignals,
    pub part_count: Option<usize>,
    pub stream_count: Option<usize>,
    pub storage_count: Option<usize>,
    pub warnings: Vec<String>,
    pub unsupported_features: Vec<UnsupportedFeature>,
    pub hints: Vec<String>,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DocumentSignals {
    pub vba_project: bool,
    pub xlm_macros: Option<bool>,
    pub dde_indicators: bool,
    pub exploit_indicators: bool,
    pub embedded_objects: usize,
    pub external_relationships: usize,
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct AnalysisOptions {
    pub strict: bool,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct DocumentMetadata {
    pub codepage: Option<u16>,
    pub title: Option<String>,
    pub subject: Option<String>,
    pub author: Option<String>,
    pub last_saved_by: Option<String>,
    pub company: Option<String>,
    pub manager: Option<String>,
    pub application: Option<String>,
    pub created: Option<String>,
    pub modified: Option<String>,
}

impl DocumentMetadata {
    pub fn is_empty(&self) -> bool {
        self.codepage.is_none()
            && self.title.is_none()
            && self.subject.is_none()
            && self.author.is_none()
            && self.last_saved_by.is_none()
            && self.company.is_none()
            && self.manager.is_none()
            && self.application.is_none()
            && self.created.is_none()
            && self.modified.is_none()
    }
}

impl DocumentSummary {
    fn new(file_name: &str, raw: &[u8]) -> Self {
        Self {
            file_name: file_name.to_string(),
            size: raw.len() as u64,
            metadata: DocumentMetadata::default(),
            container: ContainerKind::Unknown,
            format: DocumentFormat::Unknown,
            office_family: OfficeFamily::Unknown,
            encrypted: false,
            vba_project: false,
            xlm_macros: None,
            dde_indicators: false,
            dde: Vec::new(),
            exploits: Vec::new(),
            embedded_objects: 0,
            external_relationships: 0,
            recursive_signals: DocumentSignals::default(),
            part_count: None,
            stream_count: None,
            storage_count: None,
            warnings: Vec::new(),
            unsupported_features: Vec::new(),
            hints: Vec::new(),
        }
    }

    fn set_format(&mut self, format: DocumentFormat) {
        self.format = format;
        self.office_family = format.family();
    }
}

fn merge_xlm_signal(target: &mut Option<bool>, source: Option<bool>) {
    if source == Some(true) {
        *target = Some(true);
    } else if target.is_none() {
        *target = source;
    }
}

fn merge_recursive_signals(target: &mut DocumentSignals, source: &DocumentSignals) {
    target.vba_project |= source.vba_project;
    merge_xlm_signal(&mut target.xlm_macros, source.xlm_macros);
    target.dde_indicators |= source.dde_indicators;
    target.exploit_indicators |= source.exploit_indicators;
    target.embedded_objects += source.embedded_objects;
    target.external_relationships += source.external_relationships;
}

fn merge_child_recursive_signals(parent: &mut DocumentSummary, child: &DocumentSummary) {
    merge_recursive_signals(&mut parent.recursive_signals, &child.recursive_signals);
}

fn seed_recursive_signals_from_current(summary: &mut DocumentSummary) {
    summary.recursive_signals.vba_project |= summary.vba_project;
    merge_xlm_signal(
        &mut summary.recursive_signals.xlm_macros,
        summary.xlm_macros,
    );
    summary.recursive_signals.dde_indicators |= summary.dde_indicators;
    summary.recursive_signals.exploit_indicators |= !summary.exploits.is_empty();
    summary.recursive_signals.embedded_objects += summary.embedded_objects;
    summary.recursive_signals.external_relationships += summary.external_relationships;
}

pub fn analyze_document(path: &Path) -> Result<DocumentSummary> {
    analyze_document_with_options(path, &AnalysisOptions::default())
}

pub fn analyze_document_with_options(
    path: &Path,
    options: &AnalysisOptions,
) -> Result<DocumentSummary> {
    let mut raw = Vec::new();
    File::open(path)?.read_to_end(&mut raw)?;
    let name = path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("document");
    analyze_document_bytes_with_options(name, &raw, options)
}

pub fn analyze_document_bytes(file_name: &str, raw: &[u8]) -> Result<DocumentSummary> {
    analyze_document_bytes_with_options(file_name, raw, &AnalysisOptions::default())
}

pub fn analyze_document_bytes_with_options(
    file_name: &str,
    raw: &[u8],
    options: &AnalysisOptions,
) -> Result<DocumentSummary> {
    let mut summary = DocumentSummary::new(file_name, raw);

    // [MS-ONESTORE] 2.3.1 OneNote revision store files begin with
    // Header.guidFileType `{7B5C52E4-D88C-4DA7-AEB1-5378D02996D3}`.
    if crate::onenote::looks_like_onenote(raw) {
        analyze_onenote(raw, &mut summary, options)?;
    // [MS-CFB] Office binary documents and encrypted OOXML packages use CFB.
    } else if raw.starts_with(CFB_MAGIC) {
        analyze_cfb(raw, &mut summary, options)?;
    // [ECMA-376] OOXML and generic packages use ZIP/OPC.
    } else if raw.starts_with(ZIP_MAGIC) {
        analyze_zip(raw, &mut summary, options)?;
    // RTF 1.9.1 starts with the `{\rtf` header control sequence.
    } else if looks_like_rtf(raw) {
        analyze_rtf(raw, &mut summary, options);
    } else if crate::sylk::looks_like_sylk(raw) {
        analyze_sylk(raw, &mut summary, options)?;
    } else if looks_like_raw_biff_workbook(raw) {
        analyze_raw_biff_workbook(raw, &mut summary);
    // [MS-OLEDS] OLE 1.0 object wrapper bytes, such as RTF `\objdata`.
    } else if crate::ole::parse_ole_object(raw).is_some() {
        analyze_ole_object(raw, &mut summary, options);
    } else if looks_like_spreadsheet_xml(raw) {
        summary.container = ContainerKind::Xml;
        summary.set_format(DocumentFormat::SpreadsheetXml2003);
        // Excel 2003 XML Spreadsheet files can contain formulas and DDE-like
        // strings, but they are not BIFF/OOXML workbook packages with macro
        // sheets for the XLM workbook loader.
        summary.xlm_macros = Some(false);
        summary.dde = extract_spreadsheet_xml_dde(raw);
        summary.dde_indicators = !summary.dde.is_empty();
        summary.exploits.extend(extract_xml_exploits("xml", raw));
    } else if looks_like_word_xml(raw) {
        summary.container = ContainerKind::Xml;
        summary.set_format(DocumentFormat::WordXml);
        summary.dde = extract_flat_word_xml_dde(raw);
        summary.dde_indicators = !summary.dde.is_empty();
        summary.exploits.extend(extract_xml_exploits("xml", raw));
    } else if looks_like_xml(raw) {
        summary.container = ContainerKind::Xml;
        summary.exploits.extend(extract_xml_exploits("xml", raw));
    } else if crate::mime::looks_like_internet_message(file_name, raw) {
        summary.container = ContainerKind::Text;
        summary.set_format(DocumentFormat::InternetMessage);
        if let Some(message) = crate::mime::analyze_internet_message(raw) {
            summary.embedded_objects = count_mime_payload_parts(&message.root);
            summary.external_relationships = count_mail_url_indicators(&message);
            summary.exploits = extract_mime_exploits(raw, &message);
        }
    } else if looks_like_internet_shortcut(raw) {
        summary.container = ContainerKind::Text;
        summary.set_format(DocumentFormat::InternetShortcut);
        let text = String::from_utf8_lossy(&raw[..raw.len().min(MAX_SCAN_BYTES)]);
        if crate::internet_shortcut::parse_internet_shortcut(&text)
            .is_some_and(|shortcut| shortcut.mhtml_targets().is_some())
        {
            summary.warnings.push("Internet Shortcut routes a remote target through MHTML/x-usc and MSHTML; the remote response was not inspected, so this alone does not establish an exact CVE".to_string());
        }
        summary
            .exploits
            .extend(crate::exploit::detect_internet_shortcut_exploits(
                "internet-shortcut",
                &text,
            ));
    } else if crate::shell_link::looks_like_shell_link(raw) {
        summary.set_format(DocumentFormat::ShellLink);
        summary
            .exploits
            .extend(crate::exploit::detect_shell_link_exploits(
                "shell-link",
                raw,
            ));
    } else if looks_like_vba_source(file_name, raw) {
        summary.container = ContainerKind::Text;
        summary.set_format(DocumentFormat::VbaSource);
    } else if looks_like_csv(file_name, raw) {
        summary.container = ContainerKind::Csv;
        summary.set_format(DocumentFormat::Csv);
        summary.dde = extract_csv_dde(raw);
        summary.dde_indicators = !summary.dde.is_empty();
    }

    seed_recursive_signals_from_current(&mut summary);
    update_hints(&mut summary);
    Ok(summary)
}

fn analyze_onenote(
    raw: &[u8],
    summary: &mut DocumentSummary,
    options: &AnalysisOptions,
) -> Result<()> {
    summary.container = ContainerKind::OneNote;
    summary.set_format(DocumentFormat::OneNoteSection);
    match crate::onenote::analyze_onenote_bytes(raw, options.strict) {
        Ok(analysis) => {
            summary.embedded_objects = analysis.file_data_store_objects.len();
            summary.warnings.extend(analysis.warnings);
        }
        Err(error) if options.strict => return Err(DocuCoreError::Unsupported(error)),
        Err(error) => summary
            .warnings
            .push(format!("OneNote summary parse failed: {error}")),
    }
    Ok(())
}

fn count_mime_payload_parts(part: &crate::mime::MimePart) -> usize {
    let current = usize::from(
        part.filename.is_some()
            || part
                .content_disposition
                .as_deref()
                .is_some_and(|value| value.to_ascii_lowercase().contains("attachment")),
    );
    current
        + part
            .parts
            .iter()
            .map(count_mime_payload_parts)
            .sum::<usize>()
}

fn count_mail_url_indicators(message: &crate::mime::InternetMessage) -> usize {
    let mut urls = BTreeSet::new();
    for header in &message.headers {
        if looks_like_external_url(&header.value) {
            urls.insert(header.value.clone());
        }
    }
    collect_mime_urls(&message.root, &mut urls);
    urls.len()
}

fn collect_mime_urls(part: &crate::mime::MimePart, urls: &mut BTreeSet<String>) {
    if looks_like_external_url(&part.content_type) {
        urls.insert(part.content_type.clone());
    }
    if let Some(value) = &part.content_disposition
        && looks_like_external_url(value)
    {
        urls.insert(value.clone());
    }
    urls.extend(part.external_urls.iter().cloned());
    for child in &part.parts {
        collect_mime_urls(child, urls);
    }
}

fn looks_like_external_url(value: &str) -> bool {
    let value = value.to_ascii_lowercase();
    value.contains("http://") || value.contains("https://")
}

fn extract_mime_exploits(
    raw: &[u8],
    message: &crate::mime::InternetMessage,
) -> Vec<ExploitIndicator> {
    let mut exploits =
        crate::exploit::detect_mime_text_exploits("mail/message", &String::from_utf8_lossy(raw));
    collect_decoded_mime_exploits(&message.root, "mail/part", &mut exploits);
    deduplicate_exploits(exploits)
}

fn collect_decoded_mime_exploits(
    part: &crate::mime::MimePart,
    location: &str,
    exploits: &mut Vec<ExploitIndicator>,
) {
    if let Some(decoded) = &part.decoded_data {
        exploits.extend(crate::exploit::detect_mime_text_exploits(
            location,
            &String::from_utf8_lossy(decoded),
        ));
        if is_tnef_mime_part(part) || crate::tnef::looks_like_tnef(decoded) {
            exploits.extend(crate::exploit::detect_tnef_exploits(location, decoded));
        }
    }
    for (index, child) in part.parts.iter().enumerate() {
        collect_decoded_mime_exploits(child, &format!("{location}/{index}"), exploits);
    }
}

fn is_tnef_mime_part(part: &crate::mime::MimePart) -> bool {
    let content_type = part
        .content_type
        .split_once(';')
        .map(|(media_type, _)| media_type)
        .unwrap_or(&part.content_type)
        .trim()
        .to_ascii_lowercase();
    let filename = part
        .filename
        .as_deref()
        .unwrap_or_default()
        .to_ascii_lowercase();
    matches!(
        content_type.as_str(),
        "application/ms-tnef" | "application/vnd.ms-tnef"
    ) || filename == "winmail.dat"
}

fn deduplicate_exploits(exploits: Vec<ExploitIndicator>) -> Vec<ExploitIndicator> {
    let mut deduped = Vec::new();
    for exploit in exploits {
        if !deduped.iter().any(|existing: &ExploitIndicator| {
            existing.cve == exploit.cve && existing.location == exploit.location
        }) {
            deduped.push(exploit);
        }
    }
    deduped
}

fn analyze_sylk(
    raw: &[u8],
    summary: &mut DocumentSummary,
    options: &AnalysisOptions,
) -> Result<()> {
    summary.container = ContainerKind::Text;
    summary.set_format(DocumentFormat::Sylk);
    match crate::sylk::parse_sylk(raw) {
        Ok(workbook) => {
            let has_auto_name = workbook.names.iter().any(|name| {
                matches!(
                    name.name.to_ascii_lowercase().as_str(),
                    "auto_open" | "auto_close"
                )
            });
            summary.xlm_macros = Some(
                workbook.macro_sheet
                    || has_auto_name
                    || workbook.cells.iter().any(|cell| cell.formula.is_some()),
            );
        }
        Err(error) if options.strict => return Err(error),
        Err(error) => {
            summary
                .warnings
                .push(format!("SYLK summary parse failed: {error}"));
            summary.xlm_macros = None;
        }
    }
    Ok(())
}

fn analyze_rtf(raw: &[u8], summary: &mut DocumentSummary, options: &AnalysisOptions) {
    summary.container = ContainerKind::Rtf;
    summary.set_format(DocumentFormat::Rtf);

    if crate::rtf::has_tolerated_short_rtf_header(raw) {
        summary.warnings.push(
            "RTF header uses truncated `{\\rt` prefix; treating as RTF because `\\object` and `\\objdata` destinations were recovered".to_string(),
        );
    }

    if let Some(rtf) = crate::rtf::analyze_rtf_bytes(raw) {
        // RTF 1.9.1 `\object` groups may wrap more than one `\objdata`
        // destination, but `\objdata` is the payload-bearing destination that
        // actually stores embedded OLE bytes.
        summary.embedded_objects = rtf.objdata_groups;
    }
    for object in crate::rtf::extract_objdata(raw) {
        let object_name = format!("rtf/objdata[{}]", object.index.saturating_sub(1));
        if let Ok(child_summary) =
            analyze_document_bytes_with_options(&object_name, &object.bytes, options)
        {
            merge_child_recursive_signals(summary, &child_summary);
            summary
                .unsupported_features
                .extend(child_summary.unsupported_features);
        }
    }
    summary.dde.extend(extract_rtf_dde_fields(raw));
    summary.dde_indicators = !summary.dde.is_empty();
    summary.exploits.extend(extract_rtf_exploits_at("rtf", raw));
}

fn analyze_ole_object(raw: &[u8], summary: &mut DocumentSummary, options: &AnalysisOptions) {
    summary.container = ContainerKind::OleObject;
    summary.set_format(DocumentFormat::OleObject);
    let Some(object) = crate::ole::parse_ole_object(raw) else {
        return;
    };
    if object.data.is_empty() {
        return;
    }
    summary.embedded_objects += 1;
    if let Ok(child_summary) =
        analyze_document_bytes_with_options(&object.class_name, &object.data, options)
        && child_summary.format != DocumentFormat::Unknown
    {
        merge_child_recursive_signals(summary, &child_summary);
        summary
            .unsupported_features
            .extend(child_summary.unsupported_features);
    }
}

fn extract_rtf_exploits_at(location: &str, raw: &[u8]) -> Vec<ExploitIndicator> {
    let mut exploits = crate::exploit::detect_rtf_exploits(location, raw);
    let mut ole_dll_sideload_primitives = Vec::new();
    for object in crate::rtf::extract_objdata(raw) {
        let object_location = format!("{location}/objdata[{}]", object.index.saturating_sub(1));
        exploits.extend(crate::exploit::detect_flash_activex_exploits(
            &object_location,
            &object.bytes,
        ));
        exploits.extend(crate::exploit::detect_equation_editor_ole_exploits(
            &object_location,
            &object.bytes,
        ));
        exploits.extend(crate::exploit::detect_mscomctl_cve_2012_0158_ole_exploits(
            &object_location,
            &object.bytes,
        ));
        exploits.extend(crate::exploit::detect_mscomctl_cve_2012_1856_ole_exploits(
            &object_location,
            &object.bytes,
        ));
        exploits.extend(crate::exploit::detect_ole2link_cve_2017_0199_exploits(
            &object_location,
            &object.bytes,
        ));
        exploits.extend(crate::exploit::detect_ole2link_cve_2017_8570_exploits(
            &object_location,
            &object.bytes,
        ));
        exploits.extend(crate::exploit::detect_soap_wsdl_cve_2017_8759_ole_exploits(
            &object_location,
            &object.bytes,
        ));
        exploits.extend(
            crate::exploit::detect_device_moniker_cve_2016_0015_ole_exploits(
                &object_location,
                &object.bytes,
            ),
        );
        exploits.extend(crate::exploit::detect_windows_runtime_ole_com_exploits(
            &object_location,
            &object.bytes,
        ));
        exploits.extend(crate::exploit::detect_wordpad_cve_2023_36563_ole_exploits(
            &object_location,
            &object.bytes,
        ));
        exploits.extend(crate::exploit::detect_word_cve_2017_11826_ole_exploits(
            &object_location,
            &object.bytes,
        ));
        exploits.extend(
            crate::exploit::detect_shell_explorer_cve_2026_21509_ole_exploits(
                &object_location,
                &object.bytes,
            ),
        );
        ole_dll_sideload_primitives.extend(crate::exploit::collect_ole_dll_sideload_primitives(
            &object_location,
            &object.bytes,
        ));
    }
    exploits.extend(crate::exploit::detect_ole_dll_sideload_exploits(
        &ole_dll_sideload_primitives,
    ));
    exploits
}

fn extract_cfb_exploits(raw: &[u8]) -> Vec<ExploitIndicator> {
    let mut exploits = crate::exploit::detect_equation_editor_cfb_exploits("cfb", raw);
    exploits.extend(crate::exploit::detect_flash_activex_exploits("cfb", raw));
    exploits.extend(crate::exploit::detect_mscomctl_cve_2012_0158_cfb_exploits(
        "cfb", raw,
    ));
    exploits.extend(crate::exploit::detect_mscomctl_cve_2012_1856_cfb_exploits(
        "cfb", raw,
    ));
    exploits.extend(crate::exploit::detect_cve_2015_0097_local_zone_exploits(
        "cfb", raw,
    ));
    exploits.extend(crate::exploit::detect_ole2link_cve_2017_0199_cfb_exploits(
        "cfb", raw,
    ));
    exploits.extend(crate::exploit::detect_ole2link_cve_2017_8570_cfb_exploits(
        "cfb", raw,
    ));
    exploits.extend(crate::exploit::detect_soap_wsdl_cve_2017_8759_cfb_exploits(
        "cfb", raw,
    ));
    exploits.extend(crate::exploit::detect_device_moniker_cve_2016_0015_cfb_exploits("cfb", raw));
    exploits.extend(crate::exploit::detect_word_cve_2017_11826_cfb_exploits(
        "cfb", raw,
    ));
    exploits.extend(crate::exploit::detect_word_cve_2016_3316_cfb_exploits(
        "cfb", raw,
    ));
    exploits.extend(crate::exploit::detect_outlook_cve_2023_23397_cfb_exploits(
        "cfb", raw,
    ));
    exploits.extend(crate::exploit::detect_shell_explorer_cve_2026_21509_cfb_exploits("cfb", raw));
    let sideload_primitives = crate::exploit::collect_ole_dll_sideload_primitives("cfb", raw);
    exploits.extend(crate::exploit::detect_ole_dll_sideload_exploits(
        &sideload_primitives,
    ));
    exploits
}

fn extract_xml_exploits(location: &str, raw: &[u8]) -> Vec<ExploitIndicator> {
    let text = decode_package_text(&raw[..raw.len().min(MAX_SCAN_BYTES)]);
    crate::exploit::detect_xml_exploits(location, &text)
}

fn analyze_cfb(raw: &[u8], summary: &mut DocumentSummary, options: &AnalysisOptions) -> Result<()> {
    let mut compound = match cfb::CompoundFile::open(Cursor::new(raw)) {
        Ok(compound) => compound,
        Err(error) => return analyze_tolerant_cfb_summary(raw, summary, error, options),
    };
    summary.container = ContainerKind::Cfb;

    let root_clsid = crate::cfb::root_storage_clsid(raw);

    // [MS-OFFCRYPTO] encrypted OOXML stores `EncryptionInfo` and `EncryptedPackage`.
    if compound.is_stream("/EncryptionInfo") && compound.is_stream("/EncryptedPackage") {
        summary.container = ContainerKind::OoxmlEncryptedPackage;
        summary.encrypted = true;
        summary.set_format(DocumentFormat::OoxmlEncrypted);
    }

    if has_biff_workbook_stream(&compound) {
        summary.set_format(DocumentFormat::Xls);
        let workbook_bytes = read_biff_workbook_stream(&mut compound)?;
        let workbook_flags = scan_biff_workbook_stream_flags(&workbook_bytes);
        if workbook_flags.has_filepass {
            summary.encrypted = true;
        }
        summary.xlm_macros = if summary.encrypted {
            None
        } else {
            Some(workbook_flags.has_xlm_macros)
        };
        if !summary.encrypted {
            summary.dde.extend(extract_biff_dde_links(&workbook_bytes));
        }
        summary
            .exploits
            .extend(crate::exploit::detect_biff_exploits(
                "cfb/Workbook",
                &workbook_bytes,
            ));
    } else if compound.is_stream("/WordDocument") {
        summary.set_format(DocumentFormat::Doc);
        summary.encrypted = scan_word_document_encrypted(&mut compound).unwrap_or(false);
        if !summary.encrypted
            && let Ok(word_text) = crate::word::extract_word_document_text_bytes(raw)
        {
            summary
                .dde
                .extend(extract_cfb_word_dde_fields(&word_text.field_instructions));
        }
    } else if compound.is_stream("/PowerPoint Document") {
        summary.set_format(DocumentFormat::Ppt);
        summary.encrypted = scan_powerpoint_document_encrypted(&mut compound).unwrap_or(false);
    } else if let Some(format) = classify_cfb_root_clsid(root_clsid.as_deref()) {
        summary.set_format(format);
    }

    // OLE embedded Office objects may store the real document package in a
    // `/Package` stream while the root storage CLSID identifies the object
    // type, for example `Excel.SheetMacroEnabled.12`. Inspect the contained
    // package for the user-facing document format without changing the outer
    // container from CFB.
    if compound.is_stream("/Package") {
        let mut stream = compound.open_stream("/Package")?;
        let mut bytes = Vec::new();
        stream.read_to_end(&mut bytes)?;
        if let Ok(package_summary) = analyze_document_bytes_with_options("Package", &bytes, options)
            && package_summary.format != DocumentFormat::Unknown
        {
            summary.set_format(package_summary.format);
            summary.encrypted |= package_summary.encrypted;
            merge_child_recursive_signals(summary, &package_summary);
            summary
                .unsupported_features
                .extend(package_summary.unsupported_features);
        }
    }

    warn_cfb_root_clsid_mismatch(root_clsid.as_deref(), summary);

    let mut stream_paths = Vec::new();
    let mut stream_path_names = Vec::new();
    let mut stream_count = 0usize;
    let mut storage_count = 0usize;
    let mut ole_object_storages = BTreeSet::new();
    let mut outlook_attachment_storages = BTreeSet::new();
    for entry in compound.walk() {
        let path = entry.path().to_string_lossy().replace('\\', "/");
        if entry.is_stream() {
            stream_count += 1;
            stream_paths.push(PathBuf::from(entry.path()));
            stream_path_names.push(path.clone());
            let lower = path.to_ascii_lowercase();
            if lower.contains("vba") || lower.contains("_vba_project") {
                summary.vba_project = true;
            }
            if lower.contains("objectpool") || lower.contains("embeddings") {
                summary.embedded_objects += 1;
            }
            // [MS-OLEDS] 1.3.3/2.3: OLE2 embedded objects are CFB storages
            // that contain streams such as `\x01Ole`, `\x01Ole10Native`, and
            // presentation streams with the `\x02OlePres` prefix.
            if is_ole_object_stream_name(&lower)
                && let Some(parent) = path.rsplit_once('/').map(|(parent, _)| parent)
                && !parent.is_empty()
            {
                ole_object_storages.insert(parent.to_string());
            }
        } else if entry.is_storage() {
            storage_count += 1;
            // [MS-OXMSG] attachment objects are stored as child storages named
            // `__attach_version1.0_#NNNNNNNN` below the message root.
            if is_outlook_attachment_storage_name(&path.to_ascii_lowercase()) {
                outlook_attachment_storages.insert(path.clone());
            }
        }
    }
    summary.embedded_objects += ole_object_storages.len();
    summary.embedded_objects += outlook_attachment_storages.len();
    summary.stream_count = Some(stream_count);
    summary.storage_count = Some(storage_count);
    if !summary.vba_project && recovered_cfb_streams_have_vba_project(raw) {
        summary.vba_project = true;
    }
    if !summary.vba_project
        && cfb_paths_have_vba_project_candidate(stream_path_names.iter().map(String::as_str))
        && crate::vba::extract_vba_projects_bytes_with_options(
            "document",
            raw,
            &crate::vba::VbaExtractionOptions {
                project_codepage_hint: summary.metadata.codepage,
            },
        )
        .is_ok_and(|projects| !projects.is_empty())
    {
        // special case: malformed FAT/directory metadata can hide valid VBA
        // streams from the normal CFB walk while tolerant VBA extraction can
        // still recover the `dir`, module, and project streams.
        // sha256: d6b8ce8397d06d649bca003ded54e751fb35fa1b531c95cc603a8d8f22ffe845
        summary.vba_project = true;
    }
    if !summary.vba_project
        && summary.format == DocumentFormat::Ppt
        && crate::vba::powerpoint_cfb_has_vba_project(raw)
    {
        summary.vba_project = true;
    }

    read_cfb_metadata(&mut compound, summary)?;

    for path in stream_paths {
        if summary.format == DocumentFormat::Doc && path == Path::new("/WordDocument") {
            continue;
        }
        if scan_cfb_stream_for_dde(&mut compound, &path)? {
            summary.dde.push(DdeIndicator::new(
                DdeFormat::Cfb,
                path.to_string_lossy().replace('\\', "/"),
                DdeKind::ByteScan,
            ));
        }
    }
    summary.dde_indicators = !summary.dde.is_empty();
    summary.exploits.extend(extract_cfb_exploits(raw));

    Ok(())
}

fn is_ole_object_stream_name(lower_path: &str) -> bool {
    let name = lower_path.rsplit('/').next().unwrap_or(lower_path);
    name == "\u{0001}ole" || name.contains("ole10native") || name.starts_with("\u{0002}olepres")
}

fn is_outlook_attachment_storage_name(lower_path: &str) -> bool {
    lower_path
        .rsplit('/')
        .next()
        .is_some_and(|name| name.starts_with("__attach_version1.0_#"))
}

fn classify_cfb_root_clsid(root_clsid: Option<&str>) -> Option<DocumentFormat> {
    match root_clsid {
        // Office binary document root storage CLSIDs. Normally stream names
        // (`WordDocument`, `Workbook`, `PowerPoint Document`) classify these
        // first, but malformed CFB directory chains can make stream probing
        // unreliable while the root CLSID remains readable.
        // References:
        // - https://strontic.github.io/xcyclopedia/library/clsid_00020900-0000-0000-C000-000000000046.html
        // - https://strontic.github.io/xcyclopedia/library/clsid_00020906-0000-0000-C000-000000000046.html
        Some("00020900-0000-0000-C000-000000000046")
        | Some("00020906-0000-0000-C000-000000000046") => Some(DocumentFormat::Doc),
        // References:
        // - https://strontic.github.io/xcyclopedia/library/clsid_00020820-0000-0000-C000-000000000046.html
        Some("00020820-0000-0000-C000-000000000046") => Some(DocumentFormat::Xls),
        // References:
        // - https://strontic.github.io/xcyclopedia/library/clsid_64818D10-4F9B-11CF-86EA-00AA00B929E8.html
        Some("64818D10-4F9B-11CF-86EA-00AA00B929E8") => Some(DocumentFormat::Ppt),
        // PowerPoint 4.0 presentations are CFB containers with a `PP40`
        // stream and this root CLSID instead of the later `/PowerPoint
        // Document` stream.
        // References:
        // - https://justsolve.archiveteam.org/wiki/Microsoft_Compound_File
        // - https://ftp.zx.net.nz/pub/archive/ftp.microsoft.com/MISC/KB/en-us/228/995.HTM
        Some("00044851-0000-0000-C000-000000000046") => Some(DocumentFormat::Ppt),
        // PowerPoint add-in/wizard CFB root CLSID. These files may
        // carry VBA projects and PowerPoint storage streams without the normal
        // `/PowerPoint Document` stream used by `.ppt` presentations.
        // References:
        // - https://mailman.astron.com/pipermail/file/2022-May/000747.html
        Some("817246F0-720A-11CF-8718-00AA0060263B") => Some(DocumentFormat::Ppa),
        // Microsoft Publisher stores binary `.pub` files as CFB containers.
        // The root storage CLSID is the file-type discriminator, and Publisher
        // documents commonly carry `/Quill`, `/Escher`, `/Objects`, and `/VBA`
        // streams rather than `/WordDocument` or `/PowerPoint Document`.
        // References:
        // - https://windowsir.blogspot.com/2018/12/pub-file.html
        Some("00021200-0000-0000-00C0-000000000046")
        | Some("00021201-0000-0000-00C0-000000000046") => Some(DocumentFormat::Pub),
        // [MS-OXMSG] stores Outlook items as CFB containers. The root storage
        // CLSID distinguishes message (`.msg`) and template (`.oft`) files,
        // while message properties live in `__substg1.0_*` streams.
        // References:
        // - https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxmsg/
        Some("00020D0B-0000-0000-C000-000000000046") => Some(DocumentFormat::OutlookMsg),
        Some("0006F046-0000-0000-C000-000000000046") => Some(DocumentFormat::OutlookTemplate),
        Some(crate::oxmsg::OUTLOOK_FILE_ATTACHMENT_CLSID) => {
            Some(DocumentFormat::OutlookFileAttachment)
        }
        // Autodesk Inventor part documents are CFB containers that use
        // `RSeStorage`/`RSeEmbeddings`; embedded VBA projects may live under
        // that storage tree and should not make the top-level format "unknown".
        // References:
        // - https://forums.autodesk.com/t5/inventor-programming-forum/inventor-2016-weldment-define-clsid/td-p/9248445
        // - https://mailman.astron.com/pipermail/file/2023-August/001218.html
        Some("4D29B490-49B2-11D0-93C3-7E0706000000") => Some(DocumentFormat::AutodeskInventorPart),
        _ => None,
    }
}

fn warn_cfb_root_clsid_mismatch(root_clsid: Option<&str>, summary: &mut DocumentSummary) {
    let Some(clsid) = root_clsid else {
        return;
    };
    let Some(declared_format) = classify_cfb_root_clsid(Some(clsid)) else {
        return;
    };
    // [MS-CFB] 2.6.2: the root CLSID identifies the document's application.
    // Compare known families, not versions or template/add-in variants. A
    // missing class or an opaque encrypted package cannot establish a conflict.
    // https://learn.microsoft.com/en-us/openspecs/windows_protocols/ms-cfb/026fde6e-143d-41bf-a7da-c08b2130d50e
    let declared_family = declared_format.family();
    if declared_family != OfficeFamily::Unknown
        && summary.office_family != OfficeFamily::Unknown
        && declared_family != summary.office_family
    {
        summary.warnings.push(format!(
            "CFB root CLSID {clsid} identifies {declared_family}, but container contents identify {}; using the content-based format",
            summary.office_family,
        ));
    }
}

fn recovered_cfb_streams_have_vba_project(raw: &[u8]) -> bool {
    let paths = crate::cfb::recover_cfb_streams(raw)
        .into_iter()
        .map(|stream| stream.path.to_ascii_lowercase())
        .collect::<Vec<_>>();
    // special case: VBA storages can be orphaned from the CFB directory tree.
    // sha256: 42c9491a576ec29dac88698fd62972d6f42fb7286bd9e62d12b2a86f3e8b7634
    // sha256: 871beebb71290d040584fa7587c608b50e0d42e0f7657e10946de640ee4c3f1b
    paths.iter().any(|path| path == "/dir")
        && paths
            .iter()
            .any(|path| path == "/_vba_project" || path.ends_with("/_vba_project"))
}

fn cfb_paths_have_vba_project_candidate<'a>(paths: impl IntoIterator<Item = &'a str>) -> bool {
    let mut has_vba_dir = false;
    let mut has_root_dir = false;
    let mut has_root_vba_project = false;
    for path in paths {
        let lower = path.to_ascii_lowercase();
        has_vba_dir |= lower.ends_with("/vba/dir");
        has_root_dir |= lower == "/dir";
        has_root_vba_project |= lower == "/_vba_project";
    }
    has_vba_dir || (has_root_dir && has_root_vba_project)
}

fn analyze_tolerant_cfb_summary(
    raw: &[u8],
    summary: &mut DocumentSummary,
    error: std::io::Error,
    options: &AnalysisOptions,
) -> Result<()> {
    let Some(analysis) = crate::cfb::analyze_cfb(raw) else {
        return Err(error.into());
    };
    summary.container = ContainerKind::Cfb;
    summary.stream_count = Some(analysis.stream_count);
    summary.storage_count = Some(analysis.storage_count);
    summary.warnings.extend(analysis.warnings);
    let recovered_paths = analysis
        .entries
        .iter()
        .map(|entry| entry.path.as_str())
        .collect::<Vec<_>>();
    // special case: encrypted OOXML wrappers can have malformed FAT metadata
    // while the directory still exposes the [MS-OFFCRYPTO] streams needed to
    // classify and decrypt the package.
    // sha256: 2c085a1f806f8e03a2327b0cb6cb1dd8d1da132bc09f06f6b94cefff5c023cbc
    if recovered_paths.contains(&"/EncryptionInfo")
        && recovered_paths.contains(&"/EncryptedPackage")
    {
        summary.container = ContainerKind::OoxmlEncryptedPackage;
        summary.encrypted = true;
        summary.set_format(DocumentFormat::OoxmlEncrypted);
    }
    if let Some(format) = classify_cfb_root_clsid(analysis.root_clsid.as_deref()) {
        summary.set_format(format);
    }
    if !summary.vba_project
        && cfb_paths_have_vba_project_candidate(recovered_paths.iter().copied())
        && crate::vba::extract_vba_projects_bytes_with_options(
            "document",
            raw,
            &crate::vba::VbaExtractionOptions {
                project_codepage_hint: summary.metadata.codepage,
            },
        )
        .is_ok_and(|projects| !projects.is_empty())
    {
        // special case: malformed FAT/directory metadata can hide valid VBA
        // streams from the normal CFB walk while tolerant VBA extraction can
        // still recover the `dir`, module, and project streams.
        // sha256: d6b8ce8397d06d649bca003ded54e751fb35fa1b531c95cc603a8d8f22ffe845
        summary.vba_project = true;
    }
    if analysis.package.is_some() {
        summary.embedded_objects += 1;
    }
    if let Some(package) = analysis.embedded_package {
        summary.embedded_objects += 1;
        if let Ok(package_summary) =
            analyze_document_bytes_with_options("Package", &package.data, options)
            && package_summary.format != DocumentFormat::Unknown
        {
            summary.set_format(package_summary.format);
            summary.encrypted |= package_summary.encrypted;
            merge_child_recursive_signals(summary, &package_summary);
            summary
                .unsupported_features
                .extend(package_summary.unsupported_features);
        }
    }
    warn_cfb_root_clsid_mismatch(analysis.root_clsid.as_deref(), summary);
    summary.exploits.extend(extract_cfb_exploits(raw));
    Ok(())
}

fn scan_cfb_stream_for_dde(
    compound: &mut cfb::CompoundFile<Cursor<&[u8]>>,
    path: &Path,
) -> Result<bool> {
    if !is_cfb_dde_scan_stream(path) {
        return Ok(false);
    }
    let stream = compound.open_stream(path)?;
    let mut limited = stream.take(MAX_SCAN_BYTES as u64);
    let mut bytes = Vec::new();
    limited.read_to_end(&mut bytes)?;
    Ok(bytes_have_dde_indicator(&bytes))
}

fn is_cfb_dde_scan_stream(path: &Path) -> bool {
    let normalized = path.to_string_lossy().replace('\\', "/");
    let lower = normalized.to_ascii_lowercase();
    let name = lower.rsplit('/').next().unwrap_or(&lower);
    // DDE links in binary Office documents are normally exposed through
    // host document streams (`WordDocument`, `Workbook`/`Book`) or textual
    // companion streams. OLE payload/presentation streams such as
    // `Equation Native` and `OlePres*` are arbitrary binary data and are too
    // noisy for byte-level DDE markers.
    matches!(name, "worddocument" | "workbook" | "book")
        || name.ends_with(".xml")
        || name.ends_with(".rels")
        || name.ends_with(".txt")
        || name.contains("link")
}

fn scan_word_document_encrypted(compound: &mut cfb::CompoundFile<Cursor<&[u8]>>) -> Result<bool> {
    // [MS-DOC] FibBase flags at WordDocument offset 0x0A include `fEncrypted`
    // at bit 8. Encrypted binary Word files keep the CFB and FIB visible while
    // table/document content bytes are not meaningful without decryption.
    let mut stream = compound.open_stream("/WordDocument")?;
    let mut header = [0u8; 12];
    stream.read_exact(&mut header)?;
    Ok(u16::from_le_bytes([header[0x0a], header[0x0b]]) & 0x0100 != 0)
}

fn scan_powerpoint_document_encrypted(
    compound: &mut cfb::CompoundFile<Cursor<&[u8]>>,
) -> Result<bool> {
    let Some(bytes) = read_cfb_stream_bytes(compound, "/Current User")? else {
        return Ok(false);
    };
    if bytes.len() < 20 {
        return Ok(false);
    }
    // [MS-PPT] 2.3.2 CurrentUserAtom.headerToken SHOULD be 0xF3D1C4DF in
    // encrypted files; unencrypted files normally use 0xE391C05F.
    if read_u16_at(&bytes, 2) == Some(0x0FF6) && read_u32_at(&bytes, 12) == Some(0xF3D1_C4DF) {
        return Ok(true);
    }
    // special case: some WPS-authored binary presentations keep an
    // unencrypted CurrentUserAtom header token but still use the encrypted
    // UserEditAtom shape where recLen includes encryptSessionPersistIdRef.
    // sha256: 3c465729e75c3c644ad1c1e4fe621314fda5e3204b900a04c6f39af42777bc05
    let Some(document) = read_cfb_stream_bytes(compound, "/PowerPoint Document")? else {
        return Ok(false);
    };
    // [MS-PPT] CurrentUserAtom begins after an 8-byte RecordHeader and stores
    // offsetToCurrentEdit after size and headerToken.
    let Some(current_edit_offset) = read_u32_at(&bytes, 16).map(|value| value as usize) else {
        return Ok(false);
    };
    Ok(
        read_u16_at(&document, current_edit_offset + 2) == Some(0x0FF5)
            && read_u32_at(&document, current_edit_offset + 4) == Some(0x0000_0020),
    )
}

fn analyze_zip(raw: &[u8], summary: &mut DocumentSummary, options: &AnalysisOptions) -> Result<()> {
    let mut package = ZipPackage::new(raw)?;
    summary.part_count = Some(package.len());

    let names = package.names()?;
    // [ECMA-376] OPC packages carry a root `[Content_Types].xml` part.
    let has_content_types = names
        .iter()
        .any(|name| name == crate::ooxml::CONTENT_TYPES_PART);
    let has_ooxml_parts = has_content_types || crate::ooxml::has_office_main_part(&names);
    summary.container = if has_ooxml_parts {
        ContainerKind::OoxmlZip
    } else {
        ContainerKind::Zip
    };
    if !has_ooxml_parts {
        summary.set_format(DocumentFormat::Zip);
        summary.warnings.extend(package.into_warnings());
        return Ok(());
    }
    if !has_content_types {
        summary.warnings.push(
            "OPC package has no readable [Content_Types].xml; inferred Office format from part names"
                .to_string(),
        );
    }

    let content_types = package
        .read_text(crate::ooxml::CONTENT_TYPES_PART)?
        .unwrap_or_default();
    summary.set_format(format_from_content_types(&content_types, &names));
    if summary.format == DocumentFormat::Unknown {
        if options.strict {
            return Err(DocuCoreError::Unsupported(
                "OPC package has [Content_Types].xml but no recognized Office main or auxiliary part"
                    .to_string(),
            ));
        }
        summary.unsupported_features.push(UnsupportedFeature::new(
            "OPC/[Content_Types].xml",
            "ooxml-main-part",
            "package has [Content_Types].xml but no recognized Office main or auxiliary part",
        ));
        summary.warnings.push(
            "ZIP package has [Content_Types].xml but no recognized Office main part".to_string(),
        );
    }

    read_ooxml_metadata(&mut package, summary)?;

    let mut ole_package_links = Vec::new();
    let mut ole_package_embedded_files = Vec::new();
    let mut ole_dll_sideload_primitives = Vec::new();
    for name in &names {
        let lower = name.to_ascii_lowercase();
        let normalized_lower = lower.replace('\\', "/");
        if (normalized_lower.contains("/activex/") || normalized_lower.contains("/embeddings/"))
            && normalized_lower.ends_with(".bin")
            && let Some(bytes) = package.read_bytes_limited(name, MAX_SCAN_BYTES)?
        {
            summary
                .exploits
                .extend(crate::exploit::detect_flash_activex_exploits(name, &bytes));
        }
        if lower.ends_with("vbaproject.bin") {
            summary.vba_project = true;
        }
        if crate::vba::is_ooxml_embedded_document_name(&lower)
            && let Some(bytes) = package.read_bytes(name)?
        {
            if let Ok(child_summary) = analyze_document_bytes_with_options(name, &bytes, options) {
                merge_child_recursive_signals(summary, &child_summary);
            } else if crate::vba::extract_vba_projects_bytes_with_options(
                name,
                &bytes,
                &crate::vba::VbaExtractionOptions {
                    project_codepage_hint: summary.metadata.codepage,
                },
            )
            .is_ok_and(|projects| !projects.is_empty())
            {
                summary.recursive_signals.vba_project = true;
            }
        }
        if normalized_lower.contains("/embeddings/") || normalized_lower.contains("/active") {
            summary.embedded_objects += 1;
        }
        if normalized_lower.contains("/embeddings/")
            && let Some(bytes) = package.read_bytes_limited(name, MAX_SCAN_BYTES)?
        {
            ole_package_links.extend(crate::exploit::collect_ole_package_link_targets(
                name, &bytes,
            ));
            ole_package_embedded_files.extend(crate::exploit::collect_ole_package_embedded_files(
                name, &bytes,
            ));
            ole_dll_sideload_primitives.extend(
                crate::exploit::collect_ole_dll_sideload_primitives(name, &bytes),
            );
        }
        if normalized_lower.contains("/macrosheets/")
            || normalized_lower.contains("/xlmacrosheets/")
        {
            summary.xlm_macros = Some(true);
        }
    }

    if content_types.contains("xlMacrosheet") || content_types.contains("xlIntlMacrosheet") {
        summary.xlm_macros = Some(true);
    }
    summary
        .exploits
        .extend(crate::exploit::detect_ole_package_cve_2014_4114_links(
            &ole_package_links,
        ));
    summary
        .exploits
        .extend(crate::exploit::detect_ole_package_embedded_file_exploits(
            &ole_package_embedded_files,
        ));
    summary
        .exploits
        .extend(crate::exploit::detect_ole_dll_sideload_exploits(
            &ole_dll_sideload_primitives,
        ));

    for name in names.iter().filter(|name| name.ends_with(".rels")) {
        let Some(text) = package.read_text(name)? else {
            continue;
        };
        let inspection = inspect_relationships(name, &text);
        summary.external_relationships += inspection.external_count;
        summary.embedded_objects += inspection.embedded_count;
        if inspection.has_xlm {
            summary.xlm_macros = Some(true);
        }
        summary.dde.extend(inspection.dde);

        let relationships = crate::ooxml::parse_relationships(name, &text);
        let source_parts = relationships
            .iter()
            .filter(|relationship| relationship.source != "/")
            .map(|relationship| relationship.source.clone())
            .collect::<BTreeSet<_>>();
        for source_part in source_parts {
            let Some(source_xml) = package.read_text(&source_part)? else {
                continue;
            };
            summary
                .exploits
                .extend(crate::exploit::detect_ooxml_relationship_exploits(
                    &source_part,
                    &source_xml,
                    &relationships,
                ));
        }
    }

    for name in names.iter().filter(|name| is_textual_part(name)) {
        let Some(bytes) = package.read_bytes_limited(name, MAX_SCAN_BYTES)? else {
            continue;
        };
        let text = decode_package_text(&bytes);
        summary
            .exploits
            .extend(crate::exploit::detect_xml_exploits(name, &text));
    }

    for name in names.iter().filter(|name| is_ooxml_rtf_part(name)) {
        let Some(bytes) = package.read_bytes_limited(name, MAX_SCAN_BYTES)? else {
            continue;
        };
        // ECMA-376 Word `aFChunk` relationships may import RTF bodies such as
        // `word/afchunk.rtf`; run the same strict RTF predicates on the part so
        // OOXML wrappers do not hide RTF exploit records.
        summary.dde.extend(extract_rtf_dde_fields(&bytes));
        summary
            .exploits
            .extend(extract_rtf_exploits_at(name, &bytes));
    }

    for name in names.iter().filter(|name| is_xlsb_worksheet_part(name)) {
        let Some(bytes) = package.read_bytes_limited(name, MAX_SCAN_BYTES)? else {
            continue;
        };
        summary
            .exploits
            .extend(crate::exploit::detect_xlsb_exploits(name, &bytes));
    }

    for name in names.iter().filter(|name| is_dde_scan_part(name)) {
        let Some(bytes) = package.read_bytes_limited(name, MAX_SCAN_BYTES)? else {
            continue;
        };
        if is_textual_part(name) {
            let text = decode_package_text(&bytes);
            let mut parsed = extract_ooxml_text_dde(name, &text);
            if parsed.is_empty() && relationship_text_has_dde_indicator(&text) {
                parsed.push(DdeIndicator::new(
                    DdeFormat::Ooxml,
                    name.to_string(),
                    DdeKind::ByteScan,
                ));
            }
            summary.dde.extend(parsed);
        } else {
            let mut parsed = if is_xlsb_external_link_part(name) {
                extract_xlsb_dde_links(name, &bytes)
            } else {
                Vec::new()
            };
            if parsed.is_empty() && bytes_have_dde_indicator(&bytes) {
                parsed = extract_binary_dde_references(name, &bytes);
                if parsed.is_empty() {
                    parsed.push(DdeIndicator::new(
                        DdeFormat::Ooxml,
                        name.to_string(),
                        DdeKind::ByteScan,
                    ));
                }
            }
            summary.dde.extend(parsed);
        }
    }
    summary.dde_indicators = !summary.dde.is_empty();

    if summary.format.is_excel() && summary.xlm_macros.is_none() {
        summary.xlm_macros = Some(false);
    }

    summary.warnings.extend(package.into_warnings());
    Ok(())
}

struct ZipPackage<'a> {
    source: ZipPackageSource<'a>,
    warnings: Vec<String>,
}

enum ZipPackageSource<'a> {
    Archive {
        archive: ZipArchive<Cursor<&'a [u8]>>,
    },
    LocalHeaders(LocalZipPackage),
}

impl<'a> ZipPackage<'a> {
    fn new(raw: &'a [u8]) -> Result<Self> {
        match ZipArchive::new(Cursor::new(raw)) {
            Ok(archive) => Ok(Self {
                source: ZipPackageSource::Archive { archive },
                warnings: Vec::new(),
            }),
            Err(error) => {
                // APPNOTE local headers are sometimes still recoverable when
                // the central directory is malformed or truncated.
                // special case: malformed OOXML ZIP package should still expose readable parts.
                // sha256: 1c1287d2b02c5636b26f48460c7d299ad3dfbb1dfe7430504e4c830921826bd7
                let package = LocalZipPackage::parse(raw)?;
                let mut warnings = Vec::new();
                warnings.push(format!(
                    "ZIP central-directory parsing failed ({error}); recovered entries from local file headers"
                ));
                Ok(Self {
                    source: ZipPackageSource::LocalHeaders(package),
                    warnings,
                })
            }
        }
    }

    fn len(&self) -> usize {
        match &self.source {
            ZipPackageSource::Archive { archive } => archive.len(),
            ZipPackageSource::LocalHeaders(package) => package.entries.len(),
        }
    }

    fn names(&mut self) -> Result<Vec<String>> {
        match &mut self.source {
            ZipPackageSource::Archive { archive } => zip_names(archive),
            ZipPackageSource::LocalHeaders(package) => Ok(package
                .entries
                .iter()
                .map(|entry| entry.name.clone())
                .collect()),
        }
    }

    fn read_text(&mut self, name: &str) -> Result<Option<String>> {
        let Some(bytes) = self.read_bytes_limited(name, MAX_SCAN_BYTES)? else {
            return Ok(None);
        };
        Ok(Some(decode_package_text(&bytes)))
    }

    fn read_bytes(&mut self, name: &str) -> Result<Option<Vec<u8>>> {
        match &mut self.source {
            ZipPackageSource::Archive { archive } => {
                read_zip_bytes(archive, name, &mut self.warnings)
            }
            ZipPackageSource::LocalHeaders(package) => {
                Ok(package.entry(name).map(|bytes| bytes.to_vec()))
            }
        }
    }

    fn read_bytes_limited(&mut self, name: &str, limit: usize) -> Result<Option<Vec<u8>>> {
        match &mut self.source {
            ZipPackageSource::Archive { archive } => {
                read_zip_bytes_limited(archive, name, limit, &mut self.warnings)
            }
            ZipPackageSource::LocalHeaders(package) => Ok(package.entry(name).map(|bytes| {
                if bytes.len() > limit {
                    bytes[..limit].to_vec()
                } else {
                    bytes.to_vec()
                }
            })),
        }
    }

    fn into_warnings(self) -> Vec<String> {
        let mut seen = BTreeSet::new();
        self.warnings
            .into_iter()
            .filter(|warning| seen.insert(warning.clone()))
            .collect()
    }
}

struct LocalZipPackage {
    entries: Vec<crate::ooxml::ZipLocalFileEntry>,
}

impl LocalZipPackage {
    fn parse(raw: &[u8]) -> Result<Self> {
        let entries = crate::ooxml::recover_zip_local_file_entries(raw, Some(MAX_SCAN_BYTES));
        if entries.is_empty() {
            return Err(DocuCoreError::InvalidInput(
                "ZIP local file headers could not be recovered".to_string(),
            ));
        }
        Ok(Self { entries })
    }

    fn entry(&self, name: &str) -> Option<&[u8]> {
        self.entries
            .iter()
            .find(|entry| entry.name == name)
            .map(|entry| entry.bytes.as_slice())
    }
}

fn analyze_raw_biff_workbook(bytes: &[u8], summary: &mut DocumentSummary) {
    summary.container = ContainerKind::Biff;
    summary.set_format(DocumentFormat::Xls);
    let workbook_flags = scan_biff_workbook_stream_flags(bytes);
    summary.encrypted = workbook_flags.has_filepass;
    summary.xlm_macros = if summary.encrypted {
        None
    } else {
        Some(workbook_flags.has_xlm_macros)
    };
    if !summary.encrypted {
        summary.dde.extend(extract_biff_dde_links(bytes));
        summary.dde_indicators = !summary.dde.is_empty();
    }
    summary
        .exploits
        .extend(crate::exploit::detect_biff_exploits("biff", bytes));
}

fn read_cfb_metadata(
    compound: &mut cfb::CompoundFile<Cursor<&[u8]>>,
    summary: &mut DocumentSummary,
) -> Result<()> {
    if let Some(bytes) = read_cfb_stream_bytes(compound, SUMMARY_INFORMATION_STREAM)? {
        apply_summary_information(&bytes, &mut summary.metadata);
    }
    if let Some(bytes) = read_cfb_stream_bytes(compound, DOCUMENT_SUMMARY_INFORMATION_STREAM)? {
        apply_document_summary_information(&bytes, &mut summary.metadata);
    }
    Ok(())
}

fn read_cfb_stream_bytes(
    compound: &mut cfb::CompoundFile<Cursor<&[u8]>>,
    path: &str,
) -> Result<Option<Vec<u8>>> {
    if !compound.is_stream(path) {
        return Ok(None);
    }
    let mut stream = compound.open_stream(path)?;
    let mut bytes = Vec::new();
    stream.read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}

fn zip_names(archive: &mut ZipArchive<Cursor<&[u8]>>) -> Result<Vec<String>> {
    let mut names = Vec::new();
    for index in 0..archive.len() {
        names.push(archive.by_index(index)?.name().replace('\\', "/"));
    }
    Ok(names)
}

fn read_zip_bytes(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    warnings: &mut Vec<String>,
) -> Result<Option<Vec<u8>>> {
    let Some(index) = zip_entry_index(archive, name)? else {
        return Ok(None);
    };
    let mut file = archive.by_index(index)?;
    let mut bytes = Vec::new();
    if let Err(error) = file.read_to_end(&mut bytes) {
        if is_zip_checksum_error(&error) && !bytes.is_empty() {
            warnings.push(format!(
                "ZIP entry {name} failed checksum validation; recovered streamed bytes"
            ));
            return Ok(Some(bytes));
        }
        if is_zip_read_recoverable_as_missing(&error) {
            warnings.push(format!("ZIP entry {name} could not be read: {error}"));
            return Ok(None);
        }
        if bytes.is_empty() {
            warnings.push(format!("ZIP entry {name} could not be read: {error}"));
            return Ok(None);
        }
        if !is_zip_checksum_error(&error) {
            return Err(error.into());
        }
        warnings.push(format!(
            "ZIP entry {name} failed checksum validation with no recovered bytes"
        ));
        return Ok(None);
    }
    Ok(Some(bytes))
}

fn read_zip_bytes_limited(
    archive: &mut ZipArchive<Cursor<&[u8]>>,
    name: &str,
    limit: usize,
    warnings: &mut Vec<String>,
) -> Result<Option<Vec<u8>>> {
    let Some(index) = zip_entry_index(archive, name)? else {
        return Ok(None);
    };
    let file = archive.by_index(index)?;
    let mut limited = file.take(limit as u64);
    let mut bytes = Vec::new();
    if let Err(error) = limited.read_to_end(&mut bytes) {
        if is_zip_checksum_error(&error) && !bytes.is_empty() {
            // Some malformed OOXML samples have valid deflated data but
            // fail the ZIP checksum after streaming.
            // special case: checksum failure after successful streaming can hide VBA.
            // sha256: 055b347321cd4f49e250c4c7c400e880c8aa5b4037f54ff49437c21e64192f96
            warnings.push(format!(
                "ZIP entry {name} failed checksum validation; recovered streamed bytes"
            ));
            return Ok(Some(bytes));
        }
        if is_zip_read_recoverable_as_missing(&error) {
            warnings.push(format!("ZIP entry {name} could not be read: {error}"));
            return Ok(None);
        }
        if bytes.is_empty() {
            warnings.push(format!("ZIP entry {name} could not be read: {error}"));
            return Ok(None);
        }
        if !is_zip_checksum_error(&error) {
            return Err(error.into());
        }
        warnings.push(format!(
            "ZIP entry {name} failed checksum validation with no recovered bytes"
        ));
        return Ok(None);
    }
    Ok(Some(bytes))
}

fn zip_entry_index(archive: &mut ZipArchive<Cursor<&[u8]>>, name: &str) -> Result<Option<usize>> {
    for index in 0..archive.len() {
        let file = archive.by_index(index)?;
        if file.name().replace('\\', "/") == name {
            return Ok(Some(index));
        }
    }
    Ok(None)
}

fn format_from_content_types(content_types: &str, names: &[String]) -> DocumentFormat {
    crate::ooxml::format_from_content_types(content_types, names)
}

#[derive(Clone, Debug, Default)]
struct RelationshipInspection {
    external_count: usize,
    has_xlm: bool,
    dde: Vec<DdeIndicator>,
    embedded_count: usize,
}

fn inspect_relationships(rels_name: &str, text: &str) -> RelationshipInspection {
    // [ECMA-376] OPC `.rels` parts describe relationships and TargetMode.
    let parsed_as_xml = roxmltree::Document::parse(text).is_ok();
    let relationships = crate::ooxml::parse_relationships(rels_name, text);
    if parsed_as_xml {
        let mut inspection = RelationshipInspection::default();
        for relationship in relationships {
            if relationship.is_external() {
                inspection.external_count += 1;
            }
            let combined = format!("{} {}", relationship.relationship_type, relationship.target);
            if relationship.kind.is_xlm_macro()
                || combined.contains("xlMacrosheet")
                || combined.contains("xlIntlMacrosheet")
            {
                inspection.has_xlm = true;
            }
            if relationship.kind.is_embedded_object() {
                inspection.embedded_count += 1;
            }
            if relationship.kind.is_dde_related()
                || relationship_text_has_dde_indicator(&relationship.relationship_type)
                || relationship_text_has_dde_indicator(&relationship.target)
            {
                let target = relationship.target;
                let mut indicator = DdeIndicator::new(
                    DdeFormat::Ooxml,
                    rels_name.to_string(),
                    DdeKind::Relationship,
                )
                .with_target(target.clone())
                .with_expression(format!(
                    "{} {}",
                    relationship.id, relationship.relationship_type
                ));
                if let Some(payload) = crate::dde::parse_dde_reference(&target) {
                    indicator = indicator.with_payload(payload);
                }
                inspection.dde.push(indicator);
            }
        }
        inspection
    } else {
        let mut inspection = RelationshipInspection {
            external_count: text.matches("TargetMode=\"External\"").count()
                + text.matches("TargetMode='External'").count(),
            has_xlm: text.contains("xlMacrosheet") || text.contains("xlIntlMacrosheet"),
            dde: Vec::new(),
            embedded_count: text.matches("oleObject").count() + text.matches("package").count(),
        };
        if relationship_text_has_dde_indicator(text) {
            inspection.dde.push(
                DdeIndicator::new(
                    DdeFormat::Ooxml,
                    rels_name.to_string(),
                    DdeKind::MalformedRelationship,
                )
                .with_expression(text.chars().take(200).collect::<String>()),
            );
        }
        inspection
    }
}

#[derive(Clone, Debug)]
struct BiffDdeLink {
    supbook_index: usize,
    application: String,
    topic: String,
    emitted: bool,
}

fn extract_biff_dde_links(bytes: &[u8]) -> Vec<DdeIndicator> {
    let mut indicators = Vec::new();
    let mut encoding = BiffTextEncoding::default();
    let mut biff = BiffVersion::Biff8;
    let mut supbook_index = 0usize;
    let mut extern_name_index = 0usize;
    let mut current_link: Option<BiffDdeLink> = None;

    for record in BiffRecordIter::new(bytes) {
        let Ok(record) = record else {
            break;
        };
        if let Some(version) = parse_biff_version(record.typ, record.data) {
            biff = version;
        }
        match record.typ {
            RECORD_CODE_PAGE => {
                if let Some(parsed_encoding) = parse_biff_codepage(record.data) {
                    encoding = parsed_encoding;
                }
            }
            RECORD_SUPBOOK => {
                if let Some(link) = current_link.take()
                    && !link.emitted
                {
                    indicators.push(biff_dde_indicator(
                        &link,
                        None,
                        biff_supbook_location(&link),
                    ));
                }
                supbook_index += 1;
                current_link = parse_biff_dde_supbook(record.data, encoding, biff).map(
                    |(application, topic)| BiffDdeLink {
                        supbook_index,
                        application,
                        topic,
                        emitted: false,
                    },
                );
            }
            RECORD_EXTERN_NAME => {
                extern_name_index += 1;
                let Some(link) = current_link.as_mut() else {
                    continue;
                };
                let Ok(Some(item)) = parse_biff_extern_name_record(record.data, encoding, biff)
                else {
                    continue;
                };
                let location = format!(
                    "{}/ExternName[{extern_name_index}]",
                    biff_supbook_location(link)
                );
                indicators.push(biff_dde_indicator(link, Some(item), location));
                link.emitted = true;
            }
            _ => {}
        }
    }

    if let Some(link) = current_link
        && !link.emitted
    {
        indicators.push(biff_dde_indicator(
            &link,
            None,
            biff_supbook_location(&link),
        ));
    }

    indicators
}

fn parse_biff_dde_supbook(
    data: &[u8],
    encoding: BiffTextEncoding,
    biff: BiffVersion,
) -> Option<(String, String)> {
    if data.len() < 3 || biff.is_pre_biff8() || u16::from_le_bytes(data[..2].try_into().ok()?) != 0
    {
        return None;
    }
    // BIFF8 DDE/OLE external links use a SupBook record with ctab=0 and an
    // XLUnicodeString path. DDE paths store application and topic separated by
    // the control character 0x03, followed by ExternName records for items.
    let path = parse_biff_string(&data[2..], encoding, biff).ok()?;
    if let Some(separator) = path.find('\u{0003}') {
        let application = path[..separator].trim().to_string();
        let topic = path[separator + 1..].trim().to_string();
        return (!application.is_empty() && !topic.is_empty()).then_some((application, topic));
    }
    let payload = crate::dde::parse_dde_reference(&path)?;
    Some((payload.application?, payload.topic?))
}

fn biff_dde_indicator(link: &BiffDdeLink, item: Option<String>, location: String) -> DdeIndicator {
    let mut expression = format!("{}|{}", link.application, link.topic);
    if let Some(item) = &item {
        expression.push('!');
        expression.push_str(item);
    }
    DdeIndicator::new(DdeFormat::Biff, location, DdeKind::Link)
        .with_expression(expression)
        .with_payload(crate::dde::DdePayload {
            application: Some(link.application.clone()),
            topic: Some(link.topic.clone()),
            item,
            auto: None,
        })
}

fn biff_supbook_location(link: &BiffDdeLink) -> String {
    format!("Workbook/SupBook[{}]", link.supbook_index)
}

fn extract_xlsb_dde_links(part_name: &str, bytes: &[u8]) -> Vec<DdeIndicator> {
    let mut indicators = Vec::new();
    let mut link: Option<(String, String)> = None;
    let mut item_index = 0usize;

    for record in XlsbRecordIter::new(bytes) {
        let Ok(record) = record else {
            break;
        };
        match record.typ {
            XLSB_BRT_BEGIN_SUP_BOOK => {
                link = parse_xlsb_dde_supbook(record.data);
            }
            XLSB_BRT_BEGIN_DDE_ITEM => {
                let Some((application, topic)) = &link else {
                    continue;
                };
                let Ok((item, _)) = decode_xlsb_wide_string(record.data) else {
                    continue;
                };
                item_index += 1;
                indicators.push(xlsb_dde_indicator(
                    part_name,
                    application,
                    topic,
                    Some(item),
                    item_index,
                ));
            }
            _ => {}
        }
    }

    if indicators.is_empty()
        && let Some((application, topic)) = link
    {
        indicators.push(xlsb_dde_indicator(
            part_name,
            &application,
            &topic,
            None,
            item_index,
        ));
    }

    indicators
}

fn parse_xlsb_dde_supbook(data: &[u8]) -> Option<(String, String)> {
    let sbt = u16::from_le_bytes(data.get(..2)?.try_into().ok()?);
    if sbt != XLSB_EXTERNAL_REFERENCE_DDE {
        return None;
    }
    // [MS-XLSB] BrtBeginSupBook stores the ExternalReferenceType (`sbt`).
    // For DDE (`0x0001`), string1 is the server and string2 is the topic.
    let (application, first_len) = decode_xlsb_wide_string(&data[2..]).ok()?;
    let (topic, _) = decode_xlsb_wide_string(&data[2 + first_len..]).ok()?;
    let application = application.trim().to_string();
    let topic = topic.trim().to_string();
    (!application.is_empty() && !topic.is_empty()).then_some((application, topic))
}

fn xlsb_dde_indicator(
    part_name: &str,
    application: &str,
    topic: &str,
    item: Option<String>,
    item_index: usize,
) -> DdeIndicator {
    let location = if item.is_some() {
        format!("{part_name}/DdeItem[{item_index}]")
    } else {
        format!("{part_name}/BrtBeginSupBook")
    };
    let mut expression = format!("{application}|{topic}");
    if let Some(item) = &item {
        expression.push('!');
        expression.push_str(item);
    }
    DdeIndicator::new(DdeFormat::Xlsb, location, DdeKind::Link)
        .with_expression(expression)
        .with_payload(crate::dde::DdePayload {
            application: Some(application.to_string()),
            topic: Some(topic.to_string()),
            item,
            auto: None,
        })
}

fn extract_rtf_dde_fields(raw: &[u8]) -> Vec<DdeIndicator> {
    crate::rtf::extract_field_instructions(raw)
        .into_iter()
        .flat_map(|field| {
            let location = format!("rtf/fldinst@{}", field.source_offset);
            crate::dde::parse_dde_field_instructions(&field.text)
                .into_iter()
                .map(move |instruction| {
                    DdeIndicator::new(DdeFormat::Rtf, location.clone(), DdeKind::Field)
                        .with_expression(instruction.expression)
                        .with_payload(instruction.payload)
                })
        })
        .collect()
}

fn extract_text_dde_fields(format: DdeFormat, location: &str, text: &str) -> Vec<DdeIndicator> {
    crate::dde::parse_dde_field_instructions(text)
        .into_iter()
        .map(|instruction| {
            DdeIndicator::new(format, location.to_string(), DdeKind::Field)
                .with_expression(instruction.expression)
                .with_payload(instruction.payload)
        })
        .collect()
}

fn extract_cfb_word_dde_fields(fields: &[crate::word::WordFieldInstruction]) -> Vec<DdeIndicator> {
    fields
        .iter()
        .flat_map(|field| {
            let location = format!("/WordDocument#field@{}", field.start_char);
            crate::dde::parse_dde_field_instructions(&field.text)
                .into_iter()
                .map(move |instruction| {
                    DdeIndicator::new(DdeFormat::Cfb, location.clone(), DdeKind::Field)
                        .with_expression(instruction.expression)
                        .with_payload(instruction.payload)
                })
        })
        .collect()
}

fn extract_ooxml_text_dde(part_name: &str, text: &str) -> Vec<DdeIndicator> {
    extract_xml_word_and_link_dde(part_name, text, DdeFormat::Ooxml, true)
}

fn extract_word_xml_text_dde(part_name: &str, text: &str) -> Vec<DdeIndicator> {
    extract_xml_word_and_link_dde(part_name, text, DdeFormat::WordXml, false)
}

fn extract_xml_word_and_link_dde(
    part_name: &str,
    text: &str,
    format: DdeFormat,
    include_dde_links: bool,
) -> Vec<DdeIndicator> {
    let mut indicators = Vec::new();
    let Ok(document) = roxmltree::Document::parse(text) else {
        return indicators;
    };

    let instr_text = document
        .descendants()
        .filter(|node| {
            node.is_element() && node.tag_name().name().eq_ignore_ascii_case("instrText")
        })
        .filter_map(|node| node.text())
        .collect::<Vec<_>>();
    if !instr_text.is_empty() {
        indicators.extend(
            extract_text_dde_fields(
                format,
                &format!("{part_name}#instrText"),
                &instr_text.join(" "),
            )
            .into_iter(),
        );
    }

    for node in document.descendants().filter(|node| {
        node.is_element() && node.tag_name().name().eq_ignore_ascii_case("fldSimple")
    }) {
        if let Some(instruction) = attr_value(node, "instr") {
            indicators.extend(extract_text_dde_fields(
                format,
                &format!("{part_name}#fldSimple"),
                instruction,
            ));
        }
    }

    for indicator in extract_ooxml_word_field_dde(part_name, &document, format) {
        push_unique_dde_indicator(&mut indicators, indicator);
    }

    if !include_dde_links {
        return indicators;
    }

    for node in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name().eq_ignore_ascii_case("ddeLink"))
    {
        let application = attr_value(node, "ddeService").map(ToOwned::to_owned);
        let topic = attr_value(node, "ddeTopic").map(ToOwned::to_owned);
        if application.is_none() && topic.is_none() {
            continue;
        }
        let items = node
            .descendants()
            .filter(|child| {
                child.is_element() && child.tag_name().name().eq_ignore_ascii_case("ddeItem")
            })
            .filter_map(|child| attr_value(child, "name").map(ToOwned::to_owned))
            .collect::<Vec<_>>();
        if items.is_empty() {
            indicators.push(
                DdeIndicator::new(
                    DdeFormat::Ooxml,
                    format!("{part_name}#ddeLink"),
                    DdeKind::Link,
                )
                .with_payload(crate::dde::DdePayload {
                    application: application.clone(),
                    topic: topic.clone(),
                    item: None,
                    auto: None,
                }),
            );
        } else {
            for item in items {
                indicators.push(
                    DdeIndicator::new(
                        DdeFormat::Ooxml,
                        format!("{part_name}#ddeLink"),
                        DdeKind::Link,
                    )
                    .with_payload(crate::dde::DdePayload {
                        application: application.clone(),
                        topic: topic.clone(),
                        item: Some(item),
                        auto: None,
                    }),
                );
            }
        }
    }

    indicators
}

fn extract_ooxml_word_field_dde(
    part_name: &str,
    document: &roxmltree::Document<'_>,
    format: DdeFormat,
) -> Vec<DdeIndicator> {
    let mut indicators = Vec::new();
    let mut fields = BTreeMap::new();

    // WordprocessingML stores complex field instructions in `w:instrText` and
    // simple nested fields in `w:fldSimple/@w:instr`. Resolve only the field
    // indirection needed to expose DDE payloads: `SET` variables, `REF`
    // substitutions, and decimal `QUOTE` fragments.
    for paragraph in document
        .descendants()
        .filter(|node| node.is_element() && node.tag_name().name().eq_ignore_ascii_case("p"))
    {
        let mut instruction = String::new();
        for child in paragraph.children() {
            append_ooxml_word_field_text(child, &fields, &mut instruction);
        }
        let instruction = instruction.trim();
        if instruction.is_empty() {
            continue;
        }
        if let Some((name, value)) = parse_ooxml_set_field(instruction) {
            fields.insert(name.to_ascii_lowercase(), value);
        }
        for indicator in
            extract_text_dde_fields(format, &format!("{part_name}#wordField"), instruction)
        {
            push_unique_dde_indicator(&mut indicators, indicator);
        }
    }

    indicators
}

fn append_ooxml_word_field_text(
    node: roxmltree::Node<'_, '_>,
    fields: &BTreeMap<String, String>,
    output: &mut String,
) {
    if !node.is_element() {
        return;
    }

    let tag = node.tag_name().name();
    if tag.eq_ignore_ascii_case("instrText") {
        if let Some(text) = node.text() {
            output.push_str(text);
        }
        return;
    }
    if tag.eq_ignore_ascii_case("fldSimple") {
        if let Some(instruction) = attr_value(node, "instr") {
            if let Some(value) = evaluate_ooxml_word_field_instruction(instruction, fields) {
                output.push_str(&value);
            } else {
                output.push_str(instruction);
            }
        }
        return;
    }

    for child in node.children() {
        append_ooxml_word_field_text(child, fields, output);
    }
}

fn evaluate_ooxml_word_field_instruction(
    instruction: &str,
    fields: &BTreeMap<String, String>,
) -> Option<String> {
    let tokens = field_instruction_tokens(instruction);
    let function = tokens.first()?;
    if function.eq_ignore_ascii_case("QUOTE") {
        return decode_ooxml_quote_field(&tokens[1..]);
    }
    if function.eq_ignore_ascii_case("REF") {
        let name = tokens.get(1)?;
        return fields
            .get(&name.to_ascii_lowercase())
            .map(|value| quote_word_field_argument(value));
    }
    None
}

fn decode_ooxml_quote_field(tokens: &[String]) -> Option<String> {
    let mut decoded = String::new();
    for token in tokens {
        let codepoint = token.parse::<u32>().ok()?;
        decoded.push(char::from_u32(codepoint)?);
    }
    Some(decoded)
}

fn parse_ooxml_set_field(instruction: &str) -> Option<(String, String)> {
    let tokens = field_instruction_tokens(instruction);
    if tokens.len() < 3 || !tokens[0].eq_ignore_ascii_case("SET") {
        return None;
    }
    Some((tokens[1].clone(), tokens[2..].join(" ")))
}

fn field_instruction_tokens(text: &str) -> Vec<String> {
    let mut tokens = Vec::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch.is_whitespace() {
            continue;
        }
        if ch == '"' {
            let mut value = String::new();
            for current in chars.by_ref() {
                if current == '"' {
                    break;
                }
                value.push(current);
            }
            tokens.push(value);
            continue;
        }

        let mut value = String::from(ch);
        while let Some(current) = chars.peek().copied() {
            if current.is_whitespace() {
                break;
            }
            value.push(current);
            chars.next();
        }
        tokens.push(value);
    }
    tokens
}

fn quote_word_field_argument(value: &str) -> String {
    format!("\"{}\"", value.replace('"', "\\\""))
}

fn push_unique_dde_indicator(indicators: &mut Vec<DdeIndicator>, candidate: DdeIndicator) {
    if !indicators.iter().any(|existing| {
        existing.format == candidate.format
            && existing.kind == candidate.kind
            && existing.target == candidate.target
            && existing.expression == candidate.expression
            && existing.application == candidate.application
            && existing.topic == candidate.topic
            && existing.item == candidate.item
            && existing.auto == candidate.auto
    }) {
        indicators.push(candidate);
    }
}

fn attr_value<'a, 'input>(node: roxmltree::Node<'a, 'input>, name: &str) -> Option<&'a str> {
    node.attributes()
        .find(|attribute| attribute.name().eq_ignore_ascii_case(name))
        .map(|attribute| attribute.value())
}

fn extract_binary_dde_references(part_name: &str, bytes: &[u8]) -> Vec<DdeIndicator> {
    let mut indicators = Vec::new();
    for text in binary_text_candidates(bytes) {
        if let Some(payload) = crate::dde::parse_dde_reference(&text) {
            indicators.push(
                DdeIndicator::new(DdeFormat::Ooxml, part_name.to_string(), DdeKind::Formula)
                    .with_expression(text)
                    .with_payload(payload),
            );
        }
    }
    indicators
}

fn binary_text_candidates(bytes: &[u8]) -> Vec<String> {
    let mut values = Vec::new();
    let ascii = String::from_utf8_lossy(bytes).into_owned();
    values.extend(split_printable_candidates(&ascii));
    if bytes.len() >= 4 {
        let utf16 = bytes
            .chunks_exact(2)
            .map(|chunk| u16::from_le_bytes([chunk[0], chunk[1]]))
            .collect::<Vec<_>>();
        values.extend(split_printable_candidates(&String::from_utf16_lossy(
            &utf16,
        )));
    }
    values
}

fn split_printable_candidates(text: &str) -> Vec<String> {
    text.split(|ch: char| ch.is_control())
        .map(str::trim)
        .filter(|value| value.len() >= 5 && value.contains('|'))
        .map(ToOwned::to_owned)
        .collect()
}

fn relationship_text_has_dde_indicator(text: &str) -> bool {
    let lower = text.to_ascii_lowercase();
    lower.contains("relationships/dde")
        || lower.contains("ddeserver")
        || lower.contains("ddeservice")
        || lower.contains("ddelink")
        || bytes_have_dde_indicator(text.as_bytes())
}

fn decode_package_text(bytes: &[u8]) -> String {
    if let Some(stripped) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(stripped).into_owned();
    }
    if let Some(stripped) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        return decode_utf16_units(stripped, true);
    }
    if let Some(stripped) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        return decode_utf16_units(stripped, false);
    }
    // [XML] 4.3.3: XML entities may signal UTF-16 without a BOM through the
    // byte pattern of the XML declaration (`00 3C 00 3F` for big-endian,
    // `3C 00 3F 00` for little-endian). OOXML parts are XML and may legally
    // use either encoding.
    if bytes.starts_with(&[0x00, 0x3C, 0x00, 0x3F]) {
        return decode_utf16_units(bytes, true);
    }
    if bytes.starts_with(&[0x3C, 0x00, 0x3F, 0x00]) {
        return decode_utf16_units(bytes, false);
    }
    String::from_utf8_lossy(bytes).into_owned()
}

fn decode_utf16_units(bytes: &[u8], big_endian: bool) -> String {
    let words = bytes
        .chunks_exact(2)
        .map(|chunk| {
            if big_endian {
                u16::from_be_bytes([chunk[0], chunk[1]])
            } else {
                u16::from_le_bytes([chunk[0], chunk[1]])
            }
        })
        .collect::<Vec<_>>();
    String::from_utf16_lossy(&words)
}

fn read_ooxml_metadata(package: &mut ZipPackage<'_>, summary: &mut DocumentSummary) -> Result<()> {
    if let Some(core_xml) = package.read_text("docProps/core.xml")? {
        apply_core_properties(&core_xml, &mut summary.metadata);
    }
    if let Some(app_xml) = package.read_text("docProps/app.xml")? {
        apply_app_properties(&app_xml, &mut summary.metadata);
    }
    Ok(())
}

fn apply_core_properties(text: &str, metadata: &mut DocumentMetadata) {
    // [ECMA-376] Core File Properties part uses Dublin Core element names.
    let Ok(document) = roxmltree::Document::parse(text) else {
        return;
    };
    for node in document.descendants().filter(|node| node.is_element()) {
        let value = node.text().map(clean_property_string);
        match node.tag_name().name() {
            "title" => assign_if_some(&mut metadata.title, value),
            "subject" => assign_if_some(&mut metadata.subject, value),
            "creator" => assign_if_some(&mut metadata.author, value),
            "lastModifiedBy" => assign_if_some(&mut metadata.last_saved_by, value),
            "created" => assign_if_some(&mut metadata.created, value),
            "modified" => assign_if_some(&mut metadata.modified, value),
            _ => {}
        }
    }
}

fn apply_app_properties(text: &str, metadata: &mut DocumentMetadata) {
    // [ECMA-376] Extended File Properties part stores Application/Company/Manager.
    let Ok(document) = roxmltree::Document::parse(text) else {
        return;
    };
    for node in document.descendants().filter(|node| node.is_element()) {
        let value = node.text().map(clean_property_string);
        match node.tag_name().name() {
            "Application" => assign_if_some(&mut metadata.application, value),
            "Company" => assign_if_some(&mut metadata.company, value),
            "Manager" => assign_if_some(&mut metadata.manager, value),
            _ => {}
        }
    }
}

fn apply_summary_information(bytes: &[u8], metadata: &mut DocumentMetadata) {
    // [MS-OLEPS] SummaryInformation property ids: codepage=1, title=2, author=4.
    let properties = parse_property_set(bytes);
    if let Some(codepage) = property_i16(&properties, 1).map(|value| value as u16) {
        metadata.codepage = Some(codepage);
    }
    let codepage = metadata.codepage;
    assign_if_some(
        &mut metadata.title,
        property_string(&properties, 2, codepage),
    );
    assign_if_some(
        &mut metadata.subject,
        property_string(&properties, 3, codepage),
    );
    assign_if_some(
        &mut metadata.author,
        property_string(&properties, 4, codepage),
    );
    assign_if_some(
        &mut metadata.last_saved_by,
        property_string(&properties, 8, codepage),
    );
    assign_if_some(
        &mut metadata.application,
        property_string(&properties, 18, codepage),
    );
    assign_if_some(&mut metadata.created, property_filetime(&properties, 12));
    assign_if_some(&mut metadata.modified, property_filetime(&properties, 13));
}

fn apply_document_summary_information(bytes: &[u8], metadata: &mut DocumentMetadata) {
    // [MS-OLEPS] DocumentSummaryInformation property ids: manager=14, company=15.
    let properties = parse_property_set(bytes);
    if metadata.codepage.is_none() {
        metadata.codepage = property_i16(&properties, 1).map(|value| value as u16);
    }
    let codepage = metadata.codepage;
    assign_if_some(
        &mut metadata.company,
        property_string(&properties, 15, codepage),
    );
    assign_if_some(
        &mut metadata.manager,
        property_string(&properties, 14, codepage),
    );
}

#[derive(Clone, Copy)]
struct RawProperty<'a> {
    kind: u16,
    data: &'a [u8],
}

fn parse_property_set(bytes: &[u8]) -> Vec<(u32, RawProperty<'_>)> {
    // [MS-OLEPS] PropertySetStream header starts with byte order 0xFFFE.
    if read_u16_at(bytes, 0) != Some(0xFFFE) {
        return Vec::new();
    }
    let Some(section_count) = read_u32_at(bytes, 24) else {
        return Vec::new();
    };
    if section_count == 0 {
        return Vec::new();
    }
    let Some(section_offset) = read_u32_at(bytes, 44).map(|value| value as usize) else {
        return Vec::new();
    };
    let Some(property_count_offset) = section_offset.checked_add(4) else {
        return Vec::new();
    };
    let Some(property_count) =
        read_u32_at(bytes, property_count_offset).map(|value| value as usize)
    else {
        return Vec::new();
    };
    let Some(table_start) = section_offset.checked_add(8) else {
        return Vec::new();
    };
    let Some(table_bytes) = bytes.len().checked_sub(table_start) else {
        return Vec::new();
    };
    // [MS-OLEPS] 2.20 PropertySet contains an array of 8-byte
    // PropertyIdentifierAndOffset entries. A malformed stream may declare a
    // much larger count than the stream can physically hold; treat that as an
    // invalid property table instead of walking billions of absent entries.
    if property_count > table_bytes / 8 {
        return Vec::new();
    }
    let mut properties = Vec::new();
    for index in 0..property_count {
        let Some(entry_offset) = index
            .checked_mul(8)
            .and_then(|offset| table_start.checked_add(offset))
        else {
            break;
        };
        let Some(property_id) = read_u32_at(bytes, entry_offset) else {
            continue;
        };
        let Some(value_offset_offset) = entry_offset.checked_add(4) else {
            continue;
        };
        let Some(value_offset) =
            read_u32_at(bytes, value_offset_offset).map(|value| value as usize)
        else {
            continue;
        };
        let Some(absolute) = section_offset.checked_add(value_offset) else {
            continue;
        };
        let Some(kind) = read_u16_at(bytes, absolute) else {
            continue;
        };
        let Some(data_start) = absolute.checked_add(4) else {
            continue;
        };
        if data_start <= bytes.len() {
            properties.push((
                property_id,
                RawProperty {
                    kind,
                    data: &bytes[data_start..],
                },
            ));
        }
    }
    properties
}

fn property_i16(properties: &[(u32, RawProperty<'_>)], id: u32) -> Option<i16> {
    let property = property(properties, id)?;
    match property.kind {
        0x0002 => read_u16_at(property.data, 0).map(|value| value as i16),
        0x0003 => read_u32_at(property.data, 0).map(|value| value as i32 as i16),
        _ => None,
    }
}

fn property_string(
    properties: &[(u32, RawProperty<'_>)],
    id: u32,
    codepage: Option<u16>,
) -> Option<String> {
    let property = property(properties, id)?;
    match property.kind {
        // [MS-OLEPS] VT_LPSTR.
        0x001E => read_lpstr(property.data, codepage),
        // [MS-OLEPS] VT_LPWSTR.
        0x001F => read_lpwstr(property.data),
        _ => None,
    }
}

fn property_filetime(properties: &[(u32, RawProperty<'_>)], id: u32) -> Option<String> {
    let property = property(properties, id)?;
    // [MS-OLEPS] VT_FILETIME stores a 64-bit Windows FILETIME timestamp.
    if property.kind != 0x0040 {
        return None;
    }
    let raw = read_u64_at(property.data, 0)?;
    format_filetime(raw)
}

fn property<'a>(properties: &'a [(u32, RawProperty<'a>)], id: u32) -> Option<RawProperty<'a>> {
    properties
        .iter()
        .find_map(|(property_id, property)| (*property_id == id).then_some(*property))
}

fn read_lpstr(bytes: &[u8], codepage: Option<u16>) -> Option<String> {
    let length = read_u32_at(bytes, 0)? as usize;
    let end = 4usize.checked_add(length)?.min(bytes.len());
    let raw = bytes.get(4..end)?;
    let raw = trim_trailing_nuls(raw);
    if raw.is_empty() {
        return None;
    }
    let text = decode_codepage_string(raw, codepage);
    non_empty(text)
}

fn read_lpwstr(bytes: &[u8]) -> Option<String> {
    let char_count = read_u32_at(bytes, 0)? as usize;
    let byte_count = char_count.checked_mul(2)?;
    let end = 4usize.checked_add(byte_count)?.min(bytes.len());
    let raw = bytes.get(4..end)?;
    let mut words = Vec::new();
    for chunk in raw.chunks_exact(2) {
        let value = u16::from_le_bytes([chunk[0], chunk[1]]);
        if value == 0 {
            break;
        }
        words.push(value);
    }
    non_empty(String::from_utf16_lossy(&words))
}

fn decode_codepage_string(bytes: &[u8], codepage: Option<u16>) -> String {
    if codepage == Some(65001) {
        return String::from_utf8_lossy(bytes).into_owned();
    }
    let label = codepage.and_then(codepage_label);
    let Some(label) = label else {
        return String::from_utf8_lossy(bytes).into_owned();
    };
    let Some(encoding) = Encoding::for_label(label.as_bytes()) else {
        return String::from_utf8_lossy(bytes).into_owned();
    };
    let (text, _, _) = encoding.decode(bytes);
    text.into_owned()
}

fn codepage_label(codepage: u16) -> Option<&'static str> {
    match codepage {
        874 => Some("windows-874"),
        932 => Some("shift_jis"),
        936 => Some("gbk"),
        949 => Some("euc-kr"),
        950 => Some("big5"),
        1250 => Some("windows-1250"),
        1251 => Some("windows-1251"),
        1252 => Some("windows-1252"),
        1253 => Some("windows-1253"),
        1254 => Some("windows-1254"),
        1255 => Some("windows-1255"),
        1256 => Some("windows-1256"),
        1257 => Some("windows-1257"),
        1258 => Some("windows-1258"),
        _ => None,
    }
}

fn format_filetime(value: u64) -> Option<String> {
    if value == 0 {
        return None;
    }
    let total_seconds = (value / 10_000_000) as i64;
    let unix_seconds = total_seconds.checked_sub(11_644_473_600)?;
    let nanos = ((value % 10_000_000) * 100) as u32;
    let timestamp = DateTime::<Utc>::from_timestamp(unix_seconds, nanos)?;
    Some(timestamp.format("%d.%m.%Y %H:%M:%S UTC").to_string())
}

fn trim_trailing_nuls(bytes: &[u8]) -> &[u8] {
    let mut end = bytes.len();
    while end > 0 && bytes[end - 1] == 0 {
        end -= 1;
    }
    &bytes[..end]
}

fn clean_property_string(text: &str) -> String {
    text.trim_matches(char::from(0)).trim().to_string()
}

fn assign_if_some(target: &mut Option<String>, value: Option<String>) {
    if target.is_none() {
        *target = value.and_then(non_empty);
    }
}

fn non_empty(text: String) -> Option<String> {
    let trimmed = text.trim().to_string();
    (!trimmed.is_empty()).then_some(trimmed)
}

fn is_textual_part(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.ends_with(".xml") || lower.ends_with(".rels") || lower.ends_with(".txt")
}

fn is_ooxml_rtf_part(name: &str) -> bool {
    name.to_ascii_lowercase().ends_with(".rtf")
}

fn is_dde_scan_part(name: &str) -> bool {
    if is_textual_part(name) {
        return true;
    }
    // [MS-XLSB] external link data is stored in binary package parts such as
    // `xl/externalLinks/externalLink1.bin`; DDE formulas may surface there as
    // UTF-16LE strings rather than XML text.
    is_xlsb_external_link_part(name)
}

fn is_xlsb_external_link_part(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    lower.contains("/externallinks/") && lower.ends_with(".bin")
}

fn is_xlsb_worksheet_part(name: &str) -> bool {
    let lower = name.replace('\\', "/").to_ascii_lowercase();
    lower.starts_with("xl/worksheets/") && lower.ends_with(".bin")
}

fn read_u16_at(bytes: &[u8], offset: usize) -> Option<u16> {
    let data = bytes.get(offset..offset.checked_add(2)?)?;
    Some(u16::from_le_bytes([data[0], data[1]]))
}

fn read_u32_at(bytes: &[u8], offset: usize) -> Option<u32> {
    let data = bytes.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_le_bytes([data[0], data[1], data[2], data[3]]))
}

fn read_u64_at(bytes: &[u8], offset: usize) -> Option<u64> {
    let data = bytes.get(offset..offset.checked_add(8)?)?;
    Some(u64::from_le_bytes([
        data[0], data[1], data[2], data[3], data[4], data[5], data[6], data[7],
    ]))
}

fn update_hints(summary: &mut DocumentSummary) {
    let embedded_objects_drive_dynamic_trace = summary.format != DocumentFormat::OneNoteSection
        && summary.recursive_signals.embedded_objects > 0;
    let has_dynamic_surface = summary.recursive_signals.xlm_macros == Some(true)
        || summary.recursive_signals.vba_project
        || summary.recursive_signals.dde_indicators
        || embedded_objects_drive_dynamic_trace
        || summary.recursive_signals.external_relationships > 0;
    if has_dynamic_surface {
        summary.hints.push(
            "Dynamic document surfaces found; run `docu-emul <file>` for a unified behavior trace"
                .to_string(),
        );
    }
    if summary.format == DocumentFormat::OneNoteSection && summary.embedded_objects > 0 {
        summary.hints.push(
            "OneNote embedded files found; run `docu-file <file>` to inspect FileDataStore objects"
                .to_string(),
        );
    }
    if summary.xlm_macros == Some(true) {
        summary
            .hints
            .push("XLM macro sheets found; run `docu-xlm trace <file>` for a trace".to_string());
    } else if summary.recursive_signals.xlm_macros == Some(true) {
        summary.hints.push(
            "XLM macro sheets found in embedded content; run `docu-xlm trace <file>` for a trace"
                .to_string(),
        );
    } else if summary.format.is_excel() && summary.xlm_macros.is_none() {
        summary
            .hints
            .push("Excel workbook detected; use `docu-xlm trace <file>` if XLM entry points are suspected".to_string());
    }
    if summary.vba_project {
        summary.hints.push(
            "VBA project found; run `docu-vba <file>` to print or unpack modules".to_string(),
        );
    } else if summary.recursive_signals.vba_project {
        summary.hints.push(
            "VBA project found in embedded content; run `docu-vba <file>` to print or unpack modules"
                .to_string(),
        );
    } else if summary.format == DocumentFormat::VbaSource {
        summary
            .hints
            .push("VBA source module found; run `docu-vba <file>` to parse it".to_string());
    }
    if summary.encrypted {
        summary
            .hints
            .push("Encrypted Office package detected; recover or provide a password before deep inspection".to_string());
    }
    if summary.recursive_signals.external_relationships > 0 {
        summary
            .hints
            .push("External relationships found; review remote template/link behavior".to_string());
    }
}

fn looks_like_rtf(raw: &[u8]) -> bool {
    crate::rtf::looks_like_rtf(raw)
}

fn looks_like_xml(raw: &[u8]) -> bool {
    let raw = raw.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(raw);
    let prefix = raw
        .iter()
        .copied()
        .skip_while(|byte| byte.is_ascii_whitespace())
        .take(64)
        .collect::<Vec<_>>();
    prefix.starts_with(b"<?xml") || prefix.starts_with(b"<")
}

fn looks_like_spreadsheet_xml(raw: &[u8]) -> bool {
    if !looks_like_xml(raw) {
        return false;
    }
    let scan = String::from_utf8_lossy(&raw[..raw.len().min(MAX_SCAN_BYTES)]);
    scan.contains("urn:schemas-microsoft-com:office:spreadsheet")
        || scan.contains("<Workbook") && scan.contains("schemas-microsoft-com:office:excel")
}

fn looks_like_word_xml(raw: &[u8]) -> bool {
    if !looks_like_xml(raw) {
        return false;
    }
    let scan = String::from_utf8_lossy(&raw[..raw.len().min(MAX_SCAN_BYTES)]);
    scan.contains("progid=\"Word.Document\"")
        || scan.contains("schemas.microsoft.com/office/word/2003/wordml")
        || scan.contains("schemas.openxmlformats.org/wordprocessingml/2006/main")
        || (scan.contains("schemas.microsoft.com/office/2006/xmlPackage")
            && scan.contains("/word/document.xml"))
}

fn extract_flat_word_xml_dde(raw: &[u8]) -> Vec<DdeIndicator> {
    let text = decode_package_text(&raw[..raw.len().min(MAX_SCAN_BYTES)]);
    extract_word_xml_text_dde("word-xml", &text)
}

fn extract_spreadsheet_xml_dde(raw: &[u8]) -> Vec<DdeIndicator> {
    let text = String::from_utf8_lossy(&raw[..raw.len().min(MAX_SCAN_BYTES)]);
    let Ok(document) = roxmltree::Document::parse(&text) else {
        return Vec::new();
    };
    let mut indicators = Vec::new();
    for node in document.descendants() {
        if node.is_element()
            && node.tag_name().name() == "Path"
            && let Some(text) = node.text()
            && looks_like_dde_reference_text(text)
        {
            let target = text.trim().to_string();
            let mut indicator = DdeIndicator::new(
                DdeFormat::SpreadsheetXml,
                "ExcelWorkbook/SupBook/Path",
                DdeKind::Path,
            )
            .with_target(target.clone());
            if let Some(payload) = crate::dde::parse_dde_reference(&target) {
                indicator = indicator.with_payload(payload);
            }
            indicators.push(indicator);
        }
        for attribute in node.attributes() {
            if attribute.name().eq_ignore_ascii_case("Formula")
                && looks_like_dde_reference_text(attribute.value())
            {
                let expression = attribute.value().to_string();
                let mut indicator = DdeIndicator::new(
                    DdeFormat::SpreadsheetXml,
                    node.tag_name().name(),
                    DdeKind::Formula,
                )
                .with_expression(expression.clone());
                if let Some(payload) = crate::dde::parse_dde_reference(&expression) {
                    indicator = indicator.with_payload(payload);
                }
                indicators.push(indicator);
            }
        }
    }
    indicators
}

fn extract_csv_dde(raw: &[u8]) -> Vec<DdeIndicator> {
    let text = String::from_utf8_lossy(&raw[..raw.len().min(MAX_SCAN_BYTES)]);
    let mut indicators = Vec::new();
    for (row_index, line) in text.lines().enumerate() {
        for (column_index, cell) in split_csv_like_cells(line).into_iter().enumerate() {
            if !looks_like_dde_reference_text(&cell) {
                continue;
            }
            let Some(payload) = crate::dde::parse_dde_reference(&cell) else {
                continue;
            };
            indicators.push(
                DdeIndicator::new(
                    DdeFormat::Csv,
                    format!("row[{row_index}]/cell[{column_index}]"),
                    DdeKind::Formula,
                )
                .with_expression(cell)
                .with_payload(payload),
            );
        }
    }
    indicators
}

fn split_csv_like_cells(line: &str) -> Vec<String> {
    let mut cells = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '"' {
            if quoted && chars.peek().is_some_and(|next| *next == '"') {
                cell.push(ch);
                chars.next();
            } else {
                quoted = !quoted;
            }
            continue;
        }
        if !quoted && matches!(ch, ',' | '\t') {
            cells.push(cell.trim().to_string());
            cell.clear();
            continue;
        }
        cell.push(ch);
    }
    cells.push(cell.trim().to_string());
    cells
}

fn looks_like_dde_reference_text(text: &str) -> bool {
    let value = text.trim();
    // XML Spreadsheet stores formulas in `ss:Formula`; Excel DDE references
    // use the `application|topic!item` grammar inside formulas and external
    // workbook metadata such as `ExcelWorkbook/SupBook/Path`.
    value.contains('|') && value.contains('!')
        || (value.contains('|') && value.to_ascii_lowercase().contains("cmd"))
}

fn looks_like_internet_shortcut(raw: &[u8]) -> bool {
    let Some(text) = text_prefix(raw) else {
        return false;
    };
    crate::internet_shortcut::looks_like_internet_shortcut_text(&text)
}

fn looks_like_csv(file_name: &str, raw: &[u8]) -> bool {
    let extension = Path::new(file_name)
        .extension()
        .and_then(|extension| extension.to_str())
        .map(|extension| extension.to_ascii_lowercase());
    if raw.iter().take(512).any(|byte| *byte == 0) {
        return false;
    }
    let scan = String::from_utf8_lossy(&raw[..raw.len().min(4096)]);
    let Some(extension) = extension else {
        return csv_text_has_dde_formula(&scan);
    };
    if extension == "csv" {
        return true;
    }
    if !matches!(extension.as_str(), "tsv" | "txt") {
        return false;
    }
    scan.contains(',') || scan.contains('\t') || scan.lines().count() > 2
}

fn csv_text_has_dde_formula(text: &str) -> bool {
    text.lines()
        .take(16)
        .flat_map(split_csv_like_cells)
        .any(|cell| {
            looks_like_dde_reference_text(&cell) && crate::dde::parse_dde_reference(&cell).is_some()
        })
}

fn looks_like_vba_source(file_name: &str, raw: &[u8]) -> bool {
    let lower_name = file_name.to_ascii_lowercase();
    let source_extension = lower_name.ends_with(".vba")
        || lower_name.ends_with(".bas")
        || lower_name.ends_with(".cls")
        || lower_name.ends_with(".frm");
    let Some(text) = text_prefix(raw) else {
        return false;
    };
    let lower = text.to_ascii_lowercase();
    let has_vba_construct = lower.contains("attribute vb_name")
        || lower.contains("option explicit")
        || lower.contains("\nsub ")
        || lower.contains("\rsub ")
        || lower.contains("\nfunction ")
        || lower.contains("\rfunction ")
        || lower.contains("\nprivate sub ")
        || lower.contains("\npublic sub ")
        || lower.contains("\nprivate function ")
        || lower.contains("\npublic function ");
    let has_vba_end = lower.contains("end sub") || lower.contains("end function");
    (source_extension && has_vba_construct) || (has_vba_construct && has_vba_end)
}

fn text_prefix(raw: &[u8]) -> Option<String> {
    let sample = raw.get(..raw.len().min(MAX_SCAN_BYTES))?;
    if sample.contains(&0) {
        return None;
    }
    Some(String::from_utf8_lossy(sample).into_owned())
}

fn contains_ascii_ci(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() {
        return false;
    }
    haystack
        .windows(needle.len())
        .any(|window| window.eq_ignore_ascii_case(needle))
}

fn bytes_have_dde_indicator(bytes: &[u8]) -> bool {
    for needle in [
        b"DDEAUTO".as_slice(),
        b"cmd|".as_slice(),
        b"cmd /c".as_slice(),
        b"powershell|".as_slice(),
    ] {
        if contains_ascii_ci(bytes, needle) || contains_utf16le_ascii_ci(bytes, needle) {
            return true;
        }
    }
    if is_probably_text(bytes) {
        for needle in [b"DDE ".as_slice(), b"DDE\t".as_slice(), b"DDE(".as_slice()] {
            if contains_ascii_ci(bytes, needle) {
                return true;
            }
        }
    }
    false
}

fn is_probably_text(bytes: &[u8]) -> bool {
    let sample = &bytes[..bytes.len().min(4096)];
    if sample.is_empty() {
        return false;
    }
    let nul_count = sample.iter().filter(|byte| **byte == 0).count();
    if nul_count * 20 > sample.len() {
        return false;
    }
    let control_count = sample
        .iter()
        .filter(|byte| matches!(byte, 0x00..=0x08 | 0x0b | 0x0c | 0x0e..=0x1f))
        .count();
    control_count * 10 <= sample.len()
}

fn contains_utf16le_ascii_ci(haystack: &[u8], needle: &[u8]) -> bool {
    if needle.is_empty() || haystack.len() < needle.len() * 2 {
        return false;
    }
    let mut encoded = Vec::with_capacity(needle.len() * 2);
    for byte in needle {
        encoded.push(byte.to_ascii_lowercase());
        encoded.push(0);
    }
    haystack.windows(encoded.len()).any(|window| {
        window
            .chunks_exact(2)
            .zip(encoded.chunks_exact(2))
            .all(|(left, right)| left[0].to_ascii_lowercase() == right[0] && left[1] == right[1])
    })
}

#[cfg(test)]
mod cfb_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ooxml::{
        DOCX_DOCUMENT_CT, DOTM_DOCUMENT_CT, DOTX_DOCUMENT_CT, POTM_PRESENTATION_CT,
        POTX_PRESENTATION_CT, PPAM_PRESENTATION_CT, PPSM_PRESENTATION_CT, PPSX_PRESENTATION_CT,
        XLAM_WORKBOOK_CT, XLTM_WORKBOOK_CT, XLTX_WORKBOOK_CT, XPS_FIXED_DOCUMENT_SEQUENCE_CT,
    };

    fn test_host() -> String {
        ["example", "test"].join(".")
    }

    fn test_ipv4(parts: [&str; 4]) -> String {
        parts.join(".")
    }

    fn test_cmd_exe() -> String {
        ["c", "md", ".", "exe"].concat()
    }

    fn test_cmd() -> String {
        ["c", "md"].concat()
    }

    fn test_launcher_name() -> String {
        ["ie", "diag", "cmd", ".exe"].concat()
    }

    #[test]
    fn document_formats_expose_conventional_file_extensions() {
        assert_eq!(DocumentFormat::Docm.extension(), Some("docm"));
        assert_eq!(DocumentFormat::Xlsb.extension(), Some("xlsb"));
        assert_eq!(DocumentFormat::Ppam.extension(), Some("ppam"));
        assert_eq!(DocumentFormat::InternetShortcut.extension(), Some("url"));
        assert_eq!(DocumentFormat::ShellLink.extension(), Some("lnk"));
        assert_eq!(DocumentFormat::OfficeTheme.extension(), Some("thmx"));
        assert_eq!(DocumentFormat::SpreadsheetXml2003.extension(), Some("xml"));
        assert_eq!(DocumentFormat::OoxmlEncrypted.extension(), None);
        assert_eq!(DocumentFormat::OleObject.extension(), None);
        assert_eq!(DocumentFormat::Unknown.extension(), None);
    }

    #[test]
    fn document_formats_expose_corpus_format_labels() {
        assert_eq!(DocumentFormat::Docm.corpus_format_label(), Some("docm"));
        assert_eq!(
            DocumentFormat::SpreadsheetXml2003.corpus_format_label(),
            Some("spreadsheet-xml-2003")
        );
        assert_eq!(
            DocumentFormat::OfficeTheme.corpus_format_label(),
            Some("office-theme")
        );
        assert_eq!(
            DocumentFormat::OoxmlEncrypted.corpus_format_label(),
            Some("encrypted-ooxml")
        );
        assert_eq!(
            DocumentFormat::OleObject.corpus_format_label(),
            Some("ole-object")
        );
        assert_eq!(
            DocumentFormat::InternetShortcut.corpus_format_label(),
            Some("url")
        );
        assert_eq!(DocumentFormat::ShellLink.corpus_format_label(), Some("lnk"));
        assert_eq!(DocumentFormat::Unknown.corpus_format_label(), None);
    }

    #[test]
    fn raw_ole_object_detection_uses_ole_object_container_and_format() {
        let summary = analyze_document_bytes("object.bin", &equation_ole_object_bytes()).unwrap();

        assert_eq!(summary.container, ContainerKind::OleObject);
        assert_eq!(summary.format, DocumentFormat::OleObject);
        assert_eq!(summary.office_family, OfficeFamily::Unknown);
    }

    #[test]
    fn rtf_detection_uses_word_family() {
        let summary = analyze_document_bytes("sample.rtf", br"{\rtf1\ansi test}").unwrap();

        assert_eq!(summary.container, ContainerKind::Rtf);
        assert_eq!(summary.format, DocumentFormat::Rtf);
        assert_eq!(summary.office_family, OfficeFamily::Word);
    }

    #[test]
    fn rtf_detection_counts_embedded_objdata() {
        let summary =
            analyze_document_bytes("sample.rtf", br"{\rtf1{\object{\objdata 4142{\*\x 43}}}}")
                .unwrap();

        assert_eq!(summary.embedded_objects, 1);
    }

    #[test]
    fn rtf_ole_objdata_inherits_nested_ooxml_activex_exploits() {
        let ooxml = ooxml_osf_sandbox_activex_package_for_detect_test();
        let ole = ole_object_bytes_with_payload("Word.Document.12", &ooxml);
        let mut rtf = String::from("{\\rtf1{\\object{\\objdata ");
        for byte in ole {
            rtf.push_str(&format!("{byte:02x}"));
        }
        rtf.push_str("}}}");

        let summary = analyze_document_bytes("sample.rtf", rtf.as_bytes()).unwrap();

        assert_eq!(summary.container, ContainerKind::Rtf);
        assert_eq!(summary.format, DocumentFormat::Rtf);
        assert!(summary.recursive_signals.exploit_indicators);
    }

    #[test]
    fn short_rtf_header_detection_emits_tolerant_warning() {
        let summary =
            analyze_document_bytes("sample.rtf", br"{\rt{\object{\objdata 4142}}}").unwrap();

        assert_eq!(summary.container, ContainerKind::Rtf);
        assert_eq!(summary.format, DocumentFormat::Rtf);
        assert_eq!(summary.embedded_objects, 1);
        assert!(
            summary.warnings.iter().any(|warning| {
                warning.contains("truncated `{\\rt` prefix")
                    && warning.contains("`\\object`")
                    && warning.contains("`\\objdata`")
            }),
            "expected tolerated short RTF header warning, got {:?}",
            summary.warnings
        );
    }

    #[test]
    fn internet_shortcut_mhtml_routing_does_not_prove_a_cve() {
        let target = format!(
            "{}{}{}{}",
            "ht",
            "tps://",
            test_host(),
            "/te/Books_A0UJKO.pdf"
        );
        let raw = format!(
            "[InternetShortcut]\r\n\
            URL=mhtml:{target}!x-usc:{target}\r\n"
        );

        let summary = analyze_document_bytes("Books_A0UJKO.pdf.url", raw.as_bytes()).unwrap();

        assert_eq!(summary.container, ContainerKind::Text);
        assert_eq!(summary.format, DocumentFormat::InternetShortcut);
        assert_eq!(summary.office_family, OfficeFamily::Unknown);
        assert!(summary.exploits.is_empty());
        assert!(summary.warnings.iter().any(|w| w.contains("MHTML/x-usc")));
    }

    #[test]
    fn internet_shortcut_detection_extracts_cve_2024_21412_chain() {
        let raw = format!(
            "[InternetShortcut]\r\n\
            URL={}{}{}{}\r\n\
            IconFile=C:\\Windows\\System32\\imageres.dll\r\n\
            IconIndex=126\r\n",
            "fi",
            "le://",
            test_ipv4(["192", "168", "1", "70"]),
            "/pictures/2.url"
        );

        let summary = analyze_document_bytes("invoice_2024-03-20.pdf.url", raw.as_bytes()).unwrap();

        assert_eq!(summary.container, ContainerKind::Text);
        assert_eq!(summary.format, DocumentFormat::InternetShortcut);
        assert_eq!(summary.exploits.len(), 1);
        assert_eq!(
            summary.exploits[0].cve,
            crate::exploit::ExploitCve::Cve202421412
        );
    }

    #[test]
    fn internet_message_tnef_attachment_extracts_cve_2015_6172() {
        use base64::Engine;

        let tnef = tnef_badwinmail_bytes_for_detect_test(&cfb_payload_for_detect_test());
        let encoded = base64::engine::general_purpose::STANDARD.encode(tnef);
        let raw = format!(
            "From: a@example.test\r\n\
             To: b@example.test\r\n\
             Subject: TNEF\r\n\
             MIME-Version: 1.0\r\n\
             Content-Type: multipart/mixed; boundary=\"b\"\r\n\
             \r\n\
             --b\r\n\
             Content-Type: text/plain\r\n\
             \r\n\
             hello\r\n\
             --b\r\n\
             Content-Type: application/ms-tnef; name=\"winmail.dat\"\r\n\
             Content-Disposition: attachment; filename=\"winmail.dat\"\r\n\
             Content-Transfer-Encoding: base64\r\n\
             \r\n\
             {encoded}\r\n\
             --b--\r\n"
        );

        let summary = analyze_document_bytes("message.eml", raw.as_bytes()).unwrap();

        assert_eq!(summary.container, ContainerKind::Text);
        assert_eq!(summary.format, DocumentFormat::InternetMessage);
        assert_eq!(summary.exploits.len(), 1);
        assert_eq!(
            summary.exploits[0].cve,
            crate::exploit::ExploitCve::Cve20156172
        );
    }

    #[test]
    fn internet_shortcut_detection_extracts_cve_2023_36025_zip_member_chain() {
        let raw = format!(
            "[InternetShortcut]\r\n\
            URL={}{}{}{}\r\n\
            IDList=\r\n",
            "fi",
            "le://",
            ["example", "invalid"].join("."),
            "/test.zip/test.vbs"
        );

        let summary = analyze_document_bytes("testing.url", raw.as_bytes()).unwrap();

        assert_eq!(summary.container, ContainerKind::Text);
        assert_eq!(summary.format, DocumentFormat::InternetShortcut);
        assert_eq!(summary.exploits.len(), 1);
        assert_eq!(
            summary.exploits[0].cve,
            crate::exploit::ExploitCve::Cve202336025
        );
    }

    #[test]
    fn internet_shortcut_detection_extracts_cve_2025_33053_working_directory_chain() {
        let raw = format!(
            "[InternetShortcut]\r\n\
            URL=C:\\Program Files\\Internet Explorer\\{}\r\n\
            WorkingDirectory=\\\\{}@ssl@443\\DavWWWRoot\\OSYxaOjr\r\n\
            ShowCommand=7\r\n",
            test_launcher_name(),
            test_host()
        );

        let summary = analyze_document_bytes(
            "TLM.005_TELESKOPIK_MAST_HASAR_BILDIRIM_RAPORU.pdf.url",
            raw.as_bytes(),
        )
        .unwrap();

        assert_eq!(summary.container, ContainerKind::Text);
        assert_eq!(summary.format, DocumentFormat::InternetShortcut);
        assert_eq!(summary.exploits.len(), 1);
        assert_eq!(
            summary.exploits[0].cve,
            crate::exploit::ExploitCve::Cve202533053
        );
    }

    #[test]
    fn internet_shortcut_detection_extracts_cve_2024_43451_smb_chain() {
        let raw = format!(
            "[InternetShortcut]\r\n\
            URL=\\\\{}\\share\r\n\
            IconIndex=32\r\n\
            IconFile=C:\\Windows\\System32\\shell32.dll\r\n",
            test_ipv4(["192", "0", "2", "10"])
        );

        let summary = analyze_document_bytes("certificate.url", raw.as_bytes()).unwrap();

        assert_eq!(summary.container, ContainerKind::Text);
        assert_eq!(summary.format, DocumentFormat::InternetShortcut);
        assert_eq!(summary.exploits.len(), 1);
        assert_eq!(
            summary.exploits[0].cve,
            crate::exploit::ExploitCve::Cve202443451
        );
    }

    #[test]
    fn internet_shortcut_detection_accepts_self_describing_shortcut_without_extension() {
        let target = format!("{}{}{}{}", "ht", "tps://", test_host(), "/a.html");
        let raw = format!(
            "[InternetShortcut]\r\n\
            URL=mhtml:{target}!x-usc:{target}\r\n"
        );

        let summary = analyze_document_bytes("message.txt", raw.as_bytes()).unwrap();

        assert_eq!(summary.container, ContainerKind::Text);
        assert_eq!(summary.format, DocumentFormat::InternetShortcut);
        assert!(summary.exploits.is_empty());
        assert!(summary.warnings.iter().any(|w| w.contains("MHTML/x-usc")));
    }

    #[test]
    fn xml_detection_accepts_utf8_bom_prefix() {
        let raw = b"\xef\xbb\xbf<?xml version=\"1.0\"?><root><child/></root>";

        let summary = analyze_document_bytes("generic.xml", raw).unwrap();

        assert_eq!(summary.container, ContainerKind::Xml);
        assert_eq!(summary.format, DocumentFormat::Unknown);
    }

    #[test]
    fn ooxml_altchunk_rtf_parts_are_scanned_for_exact_exploits() {
        use std::io::Write;
        use zip::ZipWriter;
        use zip::write::SimpleFileOptions;

        let mut rtf = String::from("{\\rtf1{\\listoverride\\listid1094795585\\listoverridecount25");
        for _ in 0..26 {
            rtf.push_str("{\\lfolevel}");
        }
        rtf.push_str("}}");

        let mut raw = Vec::new();
        {
            let mut zip = ZipWriter::new(Cursor::new(&mut raw));
            let options = SimpleFileOptions::default();
            zip.start_file("[Content_Types].xml", options).unwrap();
            zip.write_all(
                format!(
                    r#"<?xml version="1.0"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="{DOCX_DOCUMENT_CT}"/>
  <Override PartName="/word/afchunk.rtf" ContentType="application/rtf"/>
</Types>"#
                )
                .as_bytes(),
            )
            .unwrap();
            zip.start_file("word/document.xml", options).unwrap();
            zip.write_all(
                br#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><w:body><w:altChunk r:id="rId1"/></w:body></w:document>"#,
            )
            .unwrap();
            zip.start_file("word/_rels/document.xml.rels", options)
                .unwrap();
            zip.write_all(
                br#"<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/aFChunk" Target="afchunk.rtf"/></Relationships>"#,
            )
            .unwrap();
            zip.start_file("word/afchunk.rtf", options).unwrap();
            zip.write_all(rtf.as_bytes()).unwrap();
            zip.finish().unwrap();
        }

        let summary = analyze_document_bytes("altchunk.docx", &raw).unwrap();

        assert_eq!(summary.container, ContainerKind::OoxmlZip);
        assert_eq!(summary.format, DocumentFormat::Docx);
        assert!(
            summary.exploits.iter().any(|indicator| {
                indicator.cve == crate::exploit::ExploitCve::Cve20141761
                    && indicator.location == "word/afchunk.rtf"
            }),
            "expected CVE-2014-1761 evidence from word/afchunk.rtf, got {:?}",
            summary.exploits
        );
    }

    #[test]
    fn raw_biff_workbook_is_excel_document() {
        let mut workbook = Vec::new();
        workbook.extend_from_slice(&0x0409u16.to_le_bytes());
        workbook.extend_from_slice(&6u16.to_le_bytes());
        workbook.extend_from_slice(&0x0400u16.to_le_bytes());
        workbook.extend_from_slice(&0x0100u16.to_le_bytes());
        workbook.extend_from_slice(&0x113Du16.to_le_bytes());
        workbook.extend_from_slice(&crate::biff::RECORD_FILE_PASS.to_le_bytes());
        workbook.extend_from_slice(&4u16.to_le_bytes());
        workbook.extend_from_slice(&[0x59, 0xB3, 0x0A, 0x9A]);

        let summary = analyze_document_bytes("book.xlw", &workbook).unwrap();

        assert_eq!(summary.container, ContainerKind::Biff);
        assert_eq!(summary.format, DocumentFormat::Xls);
        assert_eq!(summary.office_family, OfficeFamily::Excel);
        assert!(summary.encrypted);
        assert_eq!(summary.xlm_macros, None);
    }

    #[test]
    fn powerpoint4_root_clsid_is_presentation() {
        assert_eq!(
            classify_cfb_root_clsid(Some("00044851-0000-0000-C000-000000000046")),
            Some(DocumentFormat::Ppt)
        );
    }

    #[test]
    fn cfb_vba_extraction_gate_requires_vba_project_paths() {
        assert!(cfb_paths_have_vba_project_candidate(["/VBA/dir"]));
        assert!(cfb_paths_have_vba_project_candidate([
            "/dir",
            "/_VBA_PROJECT"
        ]));
        assert!(!cfb_paths_have_vba_project_candidate([
            "/dir",
            "/WordDocument"
        ]));
        assert!(!cfb_paths_have_vba_project_candidate([
            "/ObjectPool/_123456789",
            "/SummaryInformation"
        ]));
    }

    #[test]
    fn ole_property_set_rejects_declared_count_beyond_stream_length() {
        let mut bytes = vec![0; 80];
        bytes[0..2].copy_from_slice(&0xFFFEu16.to_le_bytes());
        bytes[24..28].copy_from_slice(&1u32.to_le_bytes());
        bytes[44..48].copy_from_slice(&48u32.to_le_bytes());
        bytes[52..56].copy_from_slice(&u32::MAX.to_le_bytes());
        bytes[56..60].copy_from_slice(&1u32.to_le_bytes());
        bytes[60..64].copy_from_slice(&16u32.to_le_bytes());
        bytes[64..66].copy_from_slice(&0x0002u16.to_le_bytes());
        bytes[68..70].copy_from_slice(&1252u16.to_le_bytes());

        assert!(parse_property_set(&bytes).is_empty());
    }

    #[test]
    fn opc_content_types_detect_templates_addins_and_xps() {
        let cases = [
            (XLTM_WORKBOOK_CT, DocumentFormat::Xltm, &[][..]),
            (XLTX_WORKBOOK_CT, DocumentFormat::Xltx, &[][..]),
            (XLAM_WORKBOOK_CT, DocumentFormat::Xlam, &[][..]),
            (DOTM_DOCUMENT_CT, DocumentFormat::Dotm, &[][..]),
            (DOTX_DOCUMENT_CT, DocumentFormat::Dotx, &[][..]),
            (PPSM_PRESENTATION_CT, DocumentFormat::Ppsm, &[][..]),
            (PPSX_PRESENTATION_CT, DocumentFormat::Ppsx, &[][..]),
            (POTM_PRESENTATION_CT, DocumentFormat::Potm, &[][..]),
            (POTX_PRESENTATION_CT, DocumentFormat::Potx, &[][..]),
            (PPAM_PRESENTATION_CT, DocumentFormat::Ppam, &[][..]),
            (
                XPS_FIXED_DOCUMENT_SEQUENCE_CT,
                DocumentFormat::Xps,
                &["FixedDocSeq.fdseq"][..],
            ),
        ];

        for (content_type, expected, names) in cases {
            assert_eq!(
                format_from_content_types(
                    &format!(r#"<Override ContentType="{content_type}"/>"#),
                    &names
                        .iter()
                        .map(|name| name.to_string())
                        .collect::<Vec<_>>()
                ),
                expected,
                "{content_type}"
            );
        }
    }

    #[test]
    fn unsupported_ooxml_package_emits_machine_readable_feature() {
        use std::io::Write;
        use zip::ZipWriter;
        use zip::write::SimpleFileOptions;

        let mut raw = Vec::new();
        {
            let mut zip = ZipWriter::new(Cursor::new(&mut raw));
            let options = SimpleFileOptions::default();
            zip.start_file("[Content_Types].xml", options).unwrap();
            zip.write_all(
                br#"<?xml version="1.0"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Override PartName="/custom/part.bin" ContentType="application/octet-stream"/>
</Types>"#,
            )
            .unwrap();
            zip.start_file("custom/part.bin", options).unwrap();
            zip.write_all(b"payload").unwrap();
            zip.finish().unwrap();
        }

        let summary = analyze_document_bytes("unknown-opc.zip", &raw).unwrap();

        assert_eq!(summary.container, ContainerKind::OoxmlZip);
        assert_eq!(summary.format, DocumentFormat::Unknown);
        assert_eq!(summary.unsupported_features.len(), 1);
        assert_eq!(summary.unsupported_features[0].feature, "ooxml-main-part");
    }

    #[test]
    fn spreadsheet_xml_detects_dde_formula_references() {
        let raw = br#"<?xml version="1.0"?>
<Workbook xmlns="urn:schemas-microsoft-com:office:spreadsheet"
 xmlns:ss="urn:schemas-microsoft-com:office:spreadsheet">
 <ExcelWorkbook xmlns="urn:schemas-microsoft-com:office:excel">
  <SupBook><Path>cmd|/c calc.exe</Path></SupBook>
 </ExcelWorkbook>
 <Worksheet ss:Name="Sheet1">
  <Table><Row><Cell ss:Formula="=cmd|'/c calc.exe'!A1"/></Row></Table>
 </Worksheet>
</Workbook>"#;

        let summary = analyze_document_bytes("dde.xml", raw).unwrap();

        assert_eq!(summary.format, DocumentFormat::SpreadsheetXml2003);
        assert_eq!(summary.xlm_macros, Some(false));
        assert!(summary.dde_indicators);
        assert_eq!(summary.dde.len(), 2);
        assert!(
            summary
                .dde
                .iter()
                .any(|indicator| indicator.kind == DdeKind::Path)
        );
        assert!(
            summary
                .dde
                .iter()
                .any(|indicator| indicator.kind == DdeKind::Formula)
        );
        let path = summary
            .dde
            .iter()
            .find(|indicator| indicator.kind == DdeKind::Path)
            .expect("expected path DDE indicator");
        assert_eq!(path.application.as_deref(), Some("cmd"));
        assert_eq!(path.topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(path.item, None);
        let formula = summary
            .dde
            .iter()
            .find(|indicator| indicator.kind == DdeKind::Formula)
            .expect("expected formula DDE indicator");
        assert_eq!(formula.application.as_deref(), Some("cmd"));
        assert_eq!(formula.topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(formula.item.as_deref(), Some("A1"));
    }

    #[test]
    fn csv_detects_dde_formula_references() {
        let raw = br#"name,payload
sample,"=cmd|'/k \..\..\..\Windows\System32\calc.exe'!A0"
"#;

        let summary = analyze_document_bytes(
            "f8043ca569fd67ea76bf06b07567c4f6b4534e548689d40f6c80ddad4ba7fd92",
            raw,
        )
        .unwrap();

        assert_eq!(summary.container, ContainerKind::Csv);
        assert_eq!(summary.format, DocumentFormat::Csv);
        assert!(summary.dde_indicators);
        assert_eq!(summary.dde.len(), 1);
        let indicator = &summary.dde[0];
        assert_eq!(indicator.format, DdeFormat::Csv);
        assert_eq!(indicator.kind, DdeKind::Formula);
        assert_eq!(indicator.application.as_deref(), Some("cmd"));
        assert_eq!(
            indicator.topic.as_deref(),
            Some(r#"/k \..\..\..\Windows\System32\calc.exe"#)
        );
        assert_eq!(indicator.item.as_deref(), Some("A0"));
    }

    #[test]
    fn cfb_word_dde_recovery_ignores_plain_prose() {
        let indicators = extract_cfb_word_dde_fields(&[]);
        assert!(indicators.is_empty());

        let indicators = extract_cfb_word_dde_fields(&[crate::word::WordFieldInstruction {
            text: format!(r#"DDEAUTO {} "/c calc.exe" A1"#, test_cmd()),
            start_char: 7,
        }]);
        assert_eq!(indicators.len(), 1);
        assert_eq!(indicators[0].location, "/WordDocument#field@7");
        assert_eq!(indicators[0].application.as_deref(), Some("cmd"));
        assert_eq!(indicators[0].topic.as_deref(), Some("/c calc.exe"));
    }

    #[test]
    fn flat_word_xml_detects_dde_field_references() {
        let raw = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<?mso-application progid="Word.Document"?>
<w:wordDocument xmlns:w="http://schemas.microsoft.com/office/word/2003/wordml">
  <w:body><w:p>
    <w:r><w:fldChar w:fldCharType="begin"/></w:r>
    <w:r><w:instrText>DDEAUTO c:\\windows\\system32\\{} "/k calc.exe"</w:instrText></w:r>
    <w:r><w:fldChar w:fldCharType="separate"/></w:r>
    <w:r><w:t>!Unerwartetes Ende des Ausdrucks</w:t></w:r>
    <w:r><w:fldChar w:fldCharType="end"/></w:r>
  </w:p></w:body>
</w:wordDocument>"#,
            test_cmd_exe()
        );

        let summary = analyze_document_bytes("dde.xml", raw.as_bytes()).unwrap();

        assert_eq!(summary.container, ContainerKind::Xml);
        assert_eq!(summary.format, DocumentFormat::WordXml);
        assert_eq!(summary.office_family, OfficeFamily::Word);
        assert!(summary.dde_indicators);
        assert_eq!(summary.dde.len(), 1);
        assert_eq!(summary.dde[0].format, DdeFormat::WordXml);
        assert_eq!(summary.dde[0].kind, DdeKind::Field);
        let expected_application = format!(r#"c:\\windows\\system32\\{}"#, test_cmd_exe());
        assert_eq!(
            summary.dde[0].application.as_deref(),
            Some(expected_application.as_str())
        );
        assert_eq!(summary.dde[0].topic.as_deref(), Some("/k calc.exe"));
        assert_eq!(summary.dde[0].item, None);
    }

    #[test]
    fn rtf_dde_field_extracts_payload_parts() {
        let raw = format!(
            r#"{{\rtf1{{\field{{\*\fldinst DDEAUTO "{}" "/c calc.exe" "A1"}}{{\fldrslt x}}}}}}"#,
            test_cmd()
        );

        let summary = analyze_document_bytes("dde.rtf", raw.as_bytes()).unwrap();

        assert_eq!(summary.format, DocumentFormat::Rtf);
        assert!(summary.dde_indicators);
        assert_eq!(summary.dde.len(), 1);
        let indicator = &summary.dde[0];
        assert_eq!(indicator.format, DdeFormat::Rtf);
        assert_eq!(indicator.kind, DdeKind::Field);
        assert_eq!(indicator.application.as_deref(), Some("cmd"));
        assert_eq!(indicator.topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(indicator.item.as_deref(), Some("A1"));
        assert_eq!(indicator.auto, Some(true));
    }

    #[test]
    fn ooxml_word_field_extracts_payload_parts() {
        let text = format!(
            r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body><w:p><w:r><w:instrText>DDEAUTO "{}" "/c calc.exe" "A1"</w:instrText></w:r></w:p></w:body>
</w:document>"#,
            test_cmd()
        );

        let indicators = extract_ooxml_text_dde("word/document.xml", &text);

        assert_eq!(indicators.len(), 1);
        assert_eq!(indicators[0].kind, DdeKind::Field);
        assert_eq!(indicators[0].application.as_deref(), Some("cmd"));
        assert_eq!(indicators[0].topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(indicators[0].item.as_deref(), Some("A1"));
        assert_eq!(indicators[0].auto, Some(true));
    }

    #[test]
    fn ooxml_word_quote_ref_field_extracts_payload_parts() {
        let text = r#"<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:body>
    <w:p>
      <w:r><w:instrText> SET c "</w:instrText></w:r>
      <w:fldSimple w:instr=" QUOTE 99 109 100 46 101 120 101 "/>
      <w:r><w:instrText>" </w:instrText></w:r>
    </w:p>
    <w:p>
      <w:r><w:instrText> SET d "</w:instrText></w:r>
      <w:fldSimple w:instr=" QUOTE 47 99 32 99 97 108 99 46 101 120 101 "/>
      <w:r><w:instrText>" </w:instrText></w:r>
    </w:p>
    <w:p>
      <w:r><w:instrText> SET e "</w:instrText></w:r>
      <w:fldSimple w:instr=" QUOTE 102 111 114 32 115 101 99 117 114 105 116 121 32 114 101 97 115 111 110 115 "/>
      <w:r><w:instrText>" </w:instrText></w:r>
    </w:p>
    <w:p>
      <w:r><w:instrText> DDE </w:instrText></w:r>
      <w:fldSimple w:instr=" REF c "/>
      <w:r><w:instrText> </w:instrText></w:r>
      <w:fldSimple w:instr=" REF d "/>
      <w:r><w:instrText> </w:instrText></w:r>
      <w:fldSimple w:instr=" REF e "/>
    </w:p>
  </w:body>
</w:document>"#;

        let indicators = extract_ooxml_text_dde("word/document.xml", text);

        assert_eq!(indicators.len(), 1);
        assert_eq!(indicators[0].kind, DdeKind::Field);
        let expected_application = test_cmd_exe();
        assert_eq!(
            indicators[0].application.as_deref(),
            Some(expected_application.as_str())
        );
        assert_eq!(indicators[0].topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(indicators[0].item.as_deref(), Some("for security reasons"));
        assert_eq!(indicators[0].auto, Some(false));
        let expected_expression = format!(
            r#"DDE "{}" "/c calc.exe" "for security reasons""#,
            test_cmd_exe()
        );
        assert_eq!(
            indicators[0].expression.as_deref(),
            Some(expected_expression.as_str())
        );
    }

    #[test]
    fn ooxml_external_dde_link_extracts_payload_parts() {
        let text = format!(
            r#"<externalLink xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main">
  <ddeLink ddeService="{}" ddeTopic="/c calc.exe">
    <ddeItems><ddeItem name="A1"/></ddeItems>
  </ddeLink>
</externalLink>"#,
            test_cmd()
        );

        let indicators = extract_ooxml_text_dde("xl/externalLinks/externalLink1.xml", &text);

        assert_eq!(indicators.len(), 1);
        assert_eq!(indicators[0].kind, DdeKind::Link);
        assert_eq!(indicators[0].application.as_deref(), Some("cmd"));
        assert_eq!(indicators[0].topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(indicators[0].item.as_deref(), Some("A1"));
    }

    #[test]
    fn biff_supbook_dde_link_extracts_extern_name_items() {
        fn record(typ: u16, data: &[u8]) -> Vec<u8> {
            let mut bytes = Vec::new();
            bytes.extend_from_slice(&typ.to_le_bytes());
            bytes.extend_from_slice(&(data.len() as u16).to_le_bytes());
            bytes.extend_from_slice(data);
            bytes
        }

        fn extern_name(name: &str) -> Vec<u8> {
            let mut data = vec![0; 6];
            data.push(name.len() as u8);
            data.push(0);
            data.extend_from_slice(name.as_bytes());
            data
        }

        let mut supbook = Vec::new();
        supbook.extend_from_slice(&0u16.to_le_bytes());
        supbook.extend_from_slice(&15u16.to_le_bytes());
        supbook.push(0);
        supbook.extend_from_slice(test_cmd().as_bytes());
        supbook.extend_from_slice(b"\x03/c calc.exe");

        let mut stream = Vec::new();
        stream.extend(record(0x0809, &0x0600u16.to_le_bytes()));
        stream.extend(record(RECORD_SUPBOOK, &supbook));
        stream.extend(record(RECORD_EXTERN_NAME, &extern_name("A1")));
        stream.extend(record(RECORD_EXTERN_NAME, &extern_name("StdDocumentName")));

        let indicators = extract_biff_dde_links(&stream);

        assert_eq!(indicators.len(), 2);
        assert!(indicators.iter().all(|indicator| {
            indicator.format == DdeFormat::Biff && indicator.kind == DdeKind::Link
        }));
        assert_eq!(indicators[0].application.as_deref(), Some("cmd"));
        assert_eq!(indicators[0].topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(indicators[0].item.as_deref(), Some("A1"));
        assert_eq!(indicators[1].item.as_deref(), Some("StdDocumentName"));
    }

    #[test]
    fn xlsb_external_link_dde_extracts_payload_parts() {
        fn record(typ: u16, data: &[u8]) -> Vec<u8> {
            let mut bytes = Vec::new();
            if typ < 0x80 {
                bytes.push(typ as u8);
            } else {
                bytes.push(((typ & 0x7F) as u8) | 0x80);
                bytes.push((typ >> 7) as u8);
            }
            bytes.push(data.len() as u8);
            bytes.extend_from_slice(data);
            bytes
        }

        fn wide(text: &str) -> Vec<u8> {
            let mut bytes = Vec::new();
            let utf16 = text.encode_utf16().collect::<Vec<_>>();
            bytes.extend_from_slice(&(utf16.len() as u32).to_le_bytes());
            for unit in utf16 {
                bytes.extend_from_slice(&unit.to_le_bytes());
            }
            bytes
        }

        let mut supbook = XLSB_EXTERNAL_REFERENCE_DDE.to_le_bytes().to_vec();
        supbook.extend(wide(&test_cmd()));
        supbook.extend(wide("/c calc.exe"));

        let mut stream = record(XLSB_BRT_BEGIN_SUP_BOOK, &supbook);
        stream.extend(record(XLSB_BRT_BEGIN_DDE_ITEM, &wide("_xlbgnm.A1")));
        stream.extend(record(XLSB_BRT_BEGIN_DDE_ITEM, &wide("StdDocumentName")));

        let indicators = extract_xlsb_dde_links("xl/externalLinks/externalLink1.bin", &stream);

        assert_eq!(indicators.len(), 2);
        assert!(indicators.iter().all(|indicator| {
            indicator.format == DdeFormat::Xlsb && indicator.kind == DdeKind::Link
        }));
        assert_eq!(indicators[0].application.as_deref(), Some("cmd"));
        assert_eq!(indicators[0].topic.as_deref(), Some("/c calc.exe"));
        assert_eq!(indicators[0].item.as_deref(), Some("_xlbgnm.A1"));
        assert_eq!(indicators[1].item.as_deref(), Some("StdDocumentName"));
    }

    #[test]
    fn empty_ooxml_relationships_do_not_count_opc_namespace_as_embedding() {
        let text = r#"<?xml version="1.0"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"></Relationships>"#;

        let inspection = inspect_relationships("_rels/.rels", text);
        assert_eq!(inspection.external_count, 0);
        assert!(!inspection.has_xlm);
        assert!(inspection.dde.is_empty());
        assert_eq!(inspection.embedded_count, 0);
    }

    #[test]
    fn ooxml_relationship_dde_detection_does_not_match_embedded_text() {
        let text = format!(
            r#"<?xml version="1.0"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/oleObject" Target="{}{}{}" TargetMode="External"/>
</Relationships>"#,
            "ht",
            "tps://",
            ["example", "invalid"].join(".") + "/embedded-simple-2007.doc"
        );

        let inspection = inspect_relationships("ppt/slides/_rels/slide1.xml.rels", &text);
        assert_eq!(inspection.external_count, 1);
        assert_eq!(inspection.embedded_count, 1);
        assert!(inspection.dde.is_empty());
    }

    #[test]
    fn binary_cfb_payload_dde_scan_ignores_bare_marker_noise() {
        let path = Path::new("/Equation Native");
        assert!(!is_cfb_dde_scan_stream(path));

        let mut binary = vec![0, 1, 2, 3, b'D', b'D', b'E', b' ', 0xff, 0xfe, 4, 5];
        binary.extend_from_slice(&[0; 128]);
        assert!(!bytes_have_dde_indicator(&binary));
        assert!(bytes_have_dde_indicator(b"field DDEAUTO cmd|'/c calc.exe'"));
    }

    #[test]
    fn ooxml_dde_scan_does_not_match_plain_hidden_text() {
        let text = br#"<w:document><w:t>hidden</w:t></w:document>"#;

        assert!(!bytes_have_dde_indicator(text));
    }

    #[test]
    fn package_text_decoder_handles_utf16be_xml_without_bom() {
        let text = r#"<?xml version="1.0" encoding="UTF-16BE"?><w:t>DDEAUTO cmd</w:t>"#;
        let bytes = text
            .encode_utf16()
            .flat_map(u16::to_be_bytes)
            .collect::<Vec<_>>();

        let decoded = decode_package_text(&bytes);

        assert!(decoded.starts_with("<?xml"));
        assert!(relationship_text_has_dde_indicator(&decoded));
    }

    #[test]
    fn dde_scan_does_not_match_random_binary_substring() {
        let bytes = b"\xa4Z\x04(\xba[_\xe1\x9a\xb4\xa9!\xdda[+Dde\x96M\xc2t";

        assert!(!bytes_have_dde_indicator(bytes));
    }

    #[test]
    fn classifies_cfb_root_clsids() {
        assert_eq!(
            classify_cfb_root_clsid(Some("00021201-0000-0000-00C0-000000000046")),
            Some(DocumentFormat::Pub)
        );
        assert_eq!(
            classify_cfb_root_clsid(Some("00020D0B-0000-0000-C000-000000000046")),
            Some(DocumentFormat::OutlookMsg)
        );
        assert_eq!(
            classify_cfb_root_clsid(Some(crate::oxmsg::OUTLOOK_FILE_ATTACHMENT_CLSID)),
            Some(DocumentFormat::OutlookFileAttachment)
        );
        assert_eq!(
            classify_cfb_root_clsid(Some("4D29B490-49B2-11D0-93C3-7E0706000000")),
            Some(DocumentFormat::AutodeskInventorPart)
        );
        assert_eq!(classify_cfb_root_clsid(None), None);
    }

    fn equation_ole_object_bytes() -> Vec<u8> {
        ole_object_bytes_with_payload("Equation.3", &[])
    }

    fn ole_object_bytes_with_payload(class_name: &str, payload: &[u8]) -> Vec<u8> {
        let mut ole = Vec::new();
        ole.extend(0x0000_0501u32.to_le_bytes());
        ole.extend(2u32.to_le_bytes());
        push_ole_string(&mut ole, class_name);
        push_ole_string(&mut ole, "");
        push_ole_string(&mut ole, "");
        ole.extend((payload.len() as u32).to_le_bytes());
        ole.extend(payload);
        ole
    }

    fn ooxml_osf_sandbox_activex_package_for_detect_test() -> Vec<u8> {
        use std::io::{Cursor, Write};
        use zip::ZipWriter;
        use zip::write::SimpleFileOptions;

        let mut raw = Vec::new();
        {
            let mut zip = ZipWriter::new(Cursor::new(&mut raw));
            let options = SimpleFileOptions::default();
            zip.start_file("[Content_Types].xml", options).unwrap();
            write!(
                zip,
                r#"<?xml version="1.0" encoding="UTF-8"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Override PartName="/word/document.xml" ContentType="{}"/>
  <Override PartName="/word/activeX/activeX39.xml" ContentType="application/vnd.ms-office.activeX+xml"/>
</Types>"#,
                DOCX_DOCUMENT_CT
            )
            .unwrap();
            zip.start_file("word/document.xml", options).unwrap();
            zip.write_all(br#"<?xml version="1.0"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"/>"#)
                .unwrap();
            zip.start_file("word/activeX/activeX39.xml", options)
                .unwrap();
            zip.write_all(br#"<?xml version="1.0"?>
<ax:ocx ax:classid="{cddbcc7c-be18-4a58-9cbf-d62a012272ce}" ax:persistence="persistStorage" r:id="rId1" xmlns:ax="http://schemas.microsoft.com/office/2006/activeX" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"/>"#)
                .unwrap();
            zip.start_file("word/activeX/_rels/activeX39.xml.rels", options)
                .unwrap();
            zip.write_all(br#"<?xml version="1.0"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.microsoft.com/office/2006/relationships/activeXControlBinary" Target="ActiveX1.bin"/></Relationships>"#)
                .unwrap();
            zip.start_file("word/activeX/ActiveX1.bin", options)
                .unwrap();
            zip.write_all(b"state").unwrap();
            zip.finish().unwrap();
        }
        raw
    }

    fn tnef_badwinmail_bytes_for_detect_test(payload: &[u8]) -> Vec<u8> {
        let mut raw = Vec::from(crate::tnef::TNEF_SIGNATURE.as_slice());
        raw.extend_from_slice(&0u16.to_le_bytes());
        append_tnef_attribute_for_detect_test(
            &mut raw,
            crate::tnef::LEVEL_ATTACHMENT,
            crate::tnef::ATT_ATTACH_REND_DATA,
            crate::tnef::ATTACH_TYPE_OLE,
            &[
                0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0xff, 0xff, 0xff, 0xff, 0x00, 0x00, 0x00, 0x00,
            ],
        );
        append_tnef_attribute_for_detect_test(
            &mut raw,
            crate::tnef::LEVEL_ATTACHMENT,
            crate::tnef::ATT_ATTACHMENT,
            0x0006,
            payload,
        );
        raw
    }

    fn append_tnef_attribute_for_detect_test(
        raw: &mut Vec<u8>,
        level: u8,
        name: u16,
        attr_type: u16,
        data: &[u8],
    ) {
        raw.push(level);
        raw.extend_from_slice(&name.to_le_bytes());
        raw.extend_from_slice(&attr_type.to_le_bytes());
        raw.extend_from_slice(&(data.len() as u32).to_le_bytes());
        raw.extend_from_slice(data);
        raw.extend_from_slice(&0u16.to_le_bytes());
    }

    fn cfb_payload_for_detect_test() -> Vec<u8> {
        let mut payload = Vec::from([0xd0, 0xcf, 0x11, 0xe0, 0xa1, 0xb1, 0x1a, 0xe1]);
        payload.resize(64, 0);
        payload
    }

    fn push_ole_string(bytes: &mut Vec<u8>, value: &str) {
        let len = value.len() as u32 + 1;
        bytes.extend(len.to_le_bytes());
        bytes.extend(value.as_bytes());
        bytes.push(0);
    }
}
