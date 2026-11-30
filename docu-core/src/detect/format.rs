use std::fmt;

use serde::Serialize;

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
