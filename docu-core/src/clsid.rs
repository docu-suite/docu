//! CLSID inventory for OLE/COM objects found in Office documents.
//!
//! [MS-CFB] 2.6.1 stores a CLSID in each directory entry. Office malware often
//! hides interesting payload surfaces behind embedded OLE storages, so we keep
//! this catalog close to the CFB/OLE parsers and expose references separately
//! from vulnerability notes.
// Helpful discovery databases for inventory and fallback per-CLSID references:
// - https://strontic.github.io/xcyclopedia/index-com-objects.html#index
// - https://web.archive.org/web/*/https://uuid.pirate-server.com/*
// - https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv
// - https://gist.github.com/inaz2/5fa3ca02f4e8204a7dd4d4b50fd0c13f
// - https://misc.daniel-marschall.de/projects/guid_analysis/guid.txt

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ClsidInfo {
    pub clsid: &'static str,
    pub name: &'static str,
    pub references: &'static [&'static str],
    pub notes: &'static [&'static str],
}

pub fn lookup_clsid(value: &str) -> Option<&'static ClsidInfo> {
    let normalized = normalize_clsid_string(value)?;
    CLSID_CATALOG
        .iter()
        .find(|entry| entry.clsid.eq_ignore_ascii_case(&normalized))
}

pub fn lookup_ole_class_clsid(value: &str) -> Option<&'static ClsidInfo> {
    // OLE 1.0 object wrappers store a class name/ProgID separately from any
    // nested CFB root storage CLSID. In malformed RTF exploit objects, the
    // wrapper class can remain meaningful even when the nested CFB directory is
    // partially corrupt.
    // special case: malformed Equation Editor RTF objects keep `Equation.2`
    // or `Equation.3` in the OLE wrapper while the nested CFB directory cannot
    // be trusted.
    // sha256: fd1fe4df7fc421e6d87ac648632aa1169e966b651faf434016d4de2698c869a1
    // sha256: e5a44febaf818f5acde033abdc531596cd57a536db492cea0d595ff7f43f0199
    let clsid = match value.trim().to_ascii_lowercase().as_str() {
        "equation.2" | "equation.3" => "0002CE02-0000-0000-C000-000000000046",
        "ole2link" => "00000300-0000-0000-C000-000000000046",
        "package" => "0003000C-0000-0000-C000-000000000046",
        _ => return None,
    };
    lookup_clsid(clsid)
}

pub fn normalize_clsid_string(value: &str) -> Option<String> {
    let mut text = value.trim();
    if text.starts_with('{') && text.ends_with('}') && text.len() >= 2 {
        text = &text[1..text.len() - 1];
    }
    let mut normalized = text.to_ascii_uppercase();
    if normalized.len() == 32 && normalized.chars().all(|ch| ch.is_ascii_hexdigit()) {
        normalized.insert(8, '-');
        normalized.insert(13, '-');
        normalized.insert(18, '-');
        normalized.insert(23, '-');
    }
    if normalized.len() != 36 {
        return None;
    }
    for (index, ch) in normalized.chars().enumerate() {
        let is_hyphen = matches!(index, 8 | 13 | 18 | 23);
        if is_hyphen != (ch == '-') {
            return None;
        }
        if !is_hyphen && !ch.is_ascii_hexdigit() {
            return None;
        }
    }
    Some(normalized)
}

pub static CLSID_CATALOG: &[ClsidInfo] = &[
    ClsidInfo {
        clsid: "00000300-0000-0000-C000-000000000046",
        name: "StdOleLink",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00000300-0000-0000-C000-000000000046.html",
        ],
        notes: &["embedded OLE object"],
    },
    ClsidInfo {
        clsid: "00000303-0000-0000-C000-000000000046",
        name: "File Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00000303-0000-0000-C000-000000000046.html",
        ],
        notes: &["moniker object"],
    },
    ClsidInfo {
        clsid: "00000304-0000-0000-C000-000000000046",
        name: "Item Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00000304-0000-0000-C000-000000000046.html",
        ],
        notes: &["moniker object"],
    },
    ClsidInfo {
        clsid: "00000305-0000-0000-C000-000000000046",
        name: "Anti Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00000305-0000-0000-C000-000000000046.html",
        ],
        notes: &["moniker object"],
    },
    ClsidInfo {
        clsid: "00000306-0000-0000-C000-000000000046",
        name: "Pointer Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00000306-0000-0000-C000-000000000046.html",
        ],
        notes: &["moniker object"],
    },
    ClsidInfo {
        clsid: "00000308-0000-0000-C000-000000000046",
        name: "Packager Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00000308-0000-0000-C000-000000000046.html",
        ],
        notes: &["moniker object"],
    },
    ClsidInfo {
        clsid: "00000309-0000-0000-C000-000000000046",
        name: "Composite Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00000309-0000-0000-C000-000000000046.html",
        ],
        notes: &["moniker object"],
    },
    ClsidInfo {
        clsid: "0000031A-0000-0000-C000-000000000046",
        name: "Class Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_0000031A-0000-0000-C000-000000000046.html",
        ],
        notes: &["moniker object"],
    },
    ClsidInfo {
        clsid: "00000535-0000-0010-8000-00AA006D2EA4",
        name: "ADODB.Recordset",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00000535-0000-0010-8000-00AA006D2EA4.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "00000FE0-8804-4CA8-8868-36F59DEFD14D",
        name: "ZED! encrypted container",
        references: &[],
        notes: &["encrypted container"],
    },
    ClsidInfo {
        clsid: "0002034C-0000-0000-C000-000000000046",
        name: "OutlookAttachMoniker",
        references: &["https://misc.daniel-marschall.de/projects/guid_analysis/guid.txt"],
        notes: &["Outlook moniker"],
    },
    ClsidInfo {
        clsid: "0002034E-0000-0000-C000-000000000046",
        name: "OutlookMessageMoniker",
        references: &["https://misc.daniel-marschall.de/projects/guid_analysis/guid.txt"],
        notes: &["Outlook moniker"],
    },
    ClsidInfo {
        clsid: "00020810-0000-0000-C000-000000000046",
        name: "Microsoft Excel.Sheet.5",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00020810-0000-0000-C000-000000000046.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "00020811-0000-0000-C000-000000000046",
        name: "Microsoft Excel.Chart.5",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00020811-0000-0000-C000-000000000046.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "00020820-0000-0000-C000-000000000046",
        name: "Microsoft Excel 97-2003 Worksheet",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00020820-0000-0000-C000-000000000046.html",
        ],
        notes: &["ProgID: Excel.Sheet.8"],
    },
    ClsidInfo {
        clsid: "00020821-0000-0000-C000-000000000046",
        name: "Microsoft Excel.Chart.8",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00020821-0000-0000-C000-000000000046.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "00020830-0000-0000-C000-000000000046",
        name: "Microsoft Excel.Sheet.12",
        references: &[
            "https://github.com/apache/poi/blob/aa268199243921dd0d9e1dc8d96cc06331280c94/poi/src/main/java/org/apache/poi/hpsf/ClassIDPredefined.java#L46",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "00020832-0000-0000-C000-000000000046",
        name: "Microsoft Excel macro-enabled worksheet",
        references: &[
            "https://github.com/apache/poi/blob/aa268199243921dd0d9e1dc8d96cc06331280c94/poi/src/main/java/org/apache/poi/hpsf/ClassIDPredefined.java#L48",
        ],
        notes: &["ProgID: Excel.SheetMacroEnabled.12"],
    },
    ClsidInfo {
        clsid: "00020833-0000-0000-C000-000000000046",
        name: "Microsoft Excel binary macro-enabled worksheet",
        references: &[
            "https://github.com/apache/poi/blob/aa268199243921dd0d9e1dc8d96cc06331280c94/poi/src/main/java/org/apache/poi/hpsf/ClassIDPredefined.java#L50",
        ],
        notes: &["ProgID: Excel.SheetBinaryMacroEnabled.12"],
    },
    ClsidInfo {
        clsid: "00020900-0000-0000-C000-000000000046",
        name: "Microsoft Word 6.0-7.0 Document",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00020900-0000-0000-C000-000000000046.html",
        ],
        notes: &["ProgID: Word.Document.6"],
    },
    ClsidInfo {
        clsid: "00020906-0000-0000-C000-000000000046",
        name: "Microsoft Word 97-2003 Document",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00020906-0000-0000-C000-000000000046.html",
        ],
        notes: &["ProgID: Word.Document.8"],
    },
    ClsidInfo {
        clsid: "00020907-0000-0000-C000-000000000046",
        name: "Microsoft Word Picture",
        references: &["https://misc.daniel-marschall.de/projects/guid_analysis/guid.txt"],
        notes: &["ProgID: Word.Picture.8"],
    },
    ClsidInfo {
        clsid: "00020C01-0000-0000-C000-000000000046",
        name: "OLE Package Object",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00020C01-0000-0000-C000-000000000046.html",
        ],
        notes: &["may contain and run an embedded file"],
    },
    ClsidInfo {
        clsid: "00020D0B-0000-0000-C000-000000000046",
        name: "Outlook 97-2003 Item",
        references: &[
            "https://learn.microsoft.com/en-us/answers/questions/1922694/distinguish-compound-file-binary-format",
            "https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxmsg/",
            "https://stackoverflow.com/questions/7957827/is-there-a-difference-between-the-outlook-msg-and-oft-file-formats",
        ],
        notes: &["MSG CFB root CLSID"],
    },
    ClsidInfo {
        clsid: "0006F031-0000-0000-C000-000000000046",
        name: "Outlook File Attachment",
        references: &[
            "https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxmsg/",
            "https://wikileaks.org/ciav7p1/cms/page_13762811.html",
        ],
        notes: &["ProgID: Outlook.FileAttach"],
    },
    ClsidInfo {
        clsid: "00021401-0000-0000-C000-000000000046",
        name: "Windows Shell Link",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00021401-0000-0000-C000-000000000046.html",
        ],
        notes: &["LNK shortcut file"],
    },
    ClsidInfo {
        clsid: "00021200-0000-0000-00C0-000000000046",
        name: "Microsoft Publisher 95 Document",
        references: &["https://filext.com/file-extension/PUB"],
        notes: &["Publisher CFB root CLSID"],
    },
    ClsidInfo {
        clsid: "00021201-0000-0000-00C0-000000000046",
        name: "Microsoft Publisher 97-2013 Document",
        references: &[
            "https://windowsir.blogspot.com/2018/12/pub-file.html",
            "https://filext.com/file-extension/PUB",
        ],
        notes: &["Publisher CFB root CLSID"],
    },
    ClsidInfo {
        clsid: "00021700-0000-0000-C000-000000000046",
        name: "Microsoft Equation 2.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L60",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "00022601-0000-0000-C000-000000000046",
        name: "OLE Package Object",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00022601-0000-0000-C000-000000000046.html",
        ],
        notes: &["may contain and run an embedded file"],
    },
    ClsidInfo {
        clsid: "00022602-0000-0000-C000-000000000046",
        name: "OLE Package Object",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00022602-0000-0000-C000-000000000046.html",
        ],
        notes: &["may contain and run an embedded file"],
    },
    ClsidInfo {
        clsid: "00022603-0000-0000-C000-000000000046",
        name: "OLE Package Object",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_00022603-0000-0000-C000-000000000046.html",
        ],
        notes: &["may contain and run an embedded file"],
    },
    ClsidInfo {
        clsid: "0002CE02-0000-0000-C000-000000000046",
        name: "Microsoft Equation 3.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L64",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "0002CE03-0000-0000-C000-000000000046",
        name: "MathType Equation Object",
        references: &[],
        notes: &[],
    },
    ClsidInfo {
        clsid: "00044851-0000-0000-C000-000000000046",
        name: "Microsoft PowerPoint 4.0 Presentation",
        references: &[
            "https://justsolve.archiveteam.org/wiki/Microsoft_Compound_File",
            "https://ftp.zx.net.nz/pub/archive/ftp.microsoft.com/MISC/KB/en-us/228/995.HTM",
        ],
        notes: &["PowerPoint 4.0 PPT"],
    },
    ClsidInfo {
        clsid: "0006F046-0000-0000-C000-000000000046",
        name: "Outlook 97-2003 Item Template",
        references: &[
            "https://learn.microsoft.com/en-us/answers/questions/1922694/distinguish-compound-file-binary-format",
            "https://learn.microsoft.com/en-us/openspecs/exchange_server_protocols/ms-oxmsg/",
            "https://stackoverflow.com/questions/7957827/is-there-a-difference-between-the-outlook-msg-and-oft-file-formats",
        ],
        notes: &["OFT CFB root CLSID"],
    },
    ClsidInfo {
        clsid: "0003000B-0000-0000-C000-000000000046",
        name: "Microsoft Equation",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L69",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "0003000C-0000-0000-C000-000000000046",
        name: "OLE Package Object",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_0003000C-0000-0000-C000-000000000046.html",
        ],
        notes: &["may contain and run an embedded file"],
    },
    ClsidInfo {
        clsid: "0003000D-0000-0000-C000-000000000046",
        name: "OLE Package Object",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_0003000D-0000-0000-C000-000000000046.html",
        ],
        notes: &["may contain and run an embedded file"],
    },
    ClsidInfo {
        clsid: "0003000E-0000-0000-C000-000000000046",
        name: "OLE Package Object",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_0003000E-0000-0000-C000-000000000046.html",
        ],
        notes: &["may contain and run an embedded file"],
    },
    ClsidInfo {
        clsid: "0004A6B0-0000-0000-C000-000000000046",
        name: "Microsoft Equation 2.0",
        references: &[],
        notes: &["source marks this mapping as unconfirmed"],
    },
    ClsidInfo {
        clsid: "000C1082-0000-0000-C000-000000000046",
        name: "MSI Transform",
        references: &[],
        notes: &["MST file"],
    },
    ClsidInfo {
        clsid: "000C1084-0000-0000-C000-000000000046",
        name: "MSI Windows Installer Package",
        references: &[],
        notes: &["MSI file"],
    },
    ClsidInfo {
        clsid: "000C1086-0000-0000-C000-000000000046",
        name: "MSI Patch Package",
        references: &[],
        notes: &["MSP file"],
    },
    ClsidInfo {
        clsid: "048EB43E-2059-422F-95E0-557DA96038AF",
        name: "Microsoft PowerPoint.Slide.12",
        references: &["https://misc.daniel-marschall.de/projects/guid_analysis/guid.txt"],
        notes: &[],
    },
    ClsidInfo {
        clsid: "05741520-C4EB-440A-AC3F-9643BBC9F847",
        name: "otkloadr.WRLoader",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L11",
            "https://github.com/cuckoosandbox/community/blob/14864b9fa2ba2576ca11887caf37616eaec6d941/modules/signatures/windows/office.py#L332",
        ],
        notes: &["can be used to bypass ASLR after another exploit"],
    },
    ClsidInfo {
        clsid: "06290BD2-48AA-11D2-8432-006008C3FBFC",
        name: "scriptletfile",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_06290BD2-48AA-11D2-8432-006008C3FBFC.html",
            "https://support.microsoft.com/en-us/topic/security-settings-for-com-objects-in-office-b08a031c-0ab8-3796-b8ec-a89f9dbb443d",
        ],
        notes: &["factory bindable using IPersistMoniker"],
    },
    ClsidInfo {
        clsid: "06290BD3-48AA-11D2-8432-006008C3FBFC",
        name: "Script Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_06290BD3-48AA-11D2-8432-006008C3FBFC.html",
            "https://support.microsoft.com/en-us/topic/security-settings-for-com-objects-in-office-b08a031c-0ab8-3796-b8ec-a89f9dbb443d",
        ],
        notes: &["moniker to a Windows Script Component"],
    },
    ClsidInfo {
        clsid: "0CF774D0-F077-11D1-B1BC-00C04F86C324",
        name: "HTML.HostEncode",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_0CF774D0-F077-11D1-B1BC-00C04F86C324.html",
        ],
        notes: &["scrrun.dll HTML file host encode object"],
    },
    ClsidInfo {
        clsid: "0D43FE01-F093-11CF-8940-00A0C9054228",
        name: "Scripting.FileSystemObject",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_0D43FE01-F093-11CF-8940-00A0C9054228.html",
        ],
        notes: &["scrrun.dll FileSystemObject"],
    },
    ClsidInfo {
        clsid: "0E59F1D5-1FBE-11D0-8FF2-00A0D10038BC",
        name: "MSScriptControl.ScriptControl",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L398",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "1461A561-24E8-4BA3-8D4A-FFEEF980556B",
        name: "BCSAddin.Connect",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L20",
        ],
        notes: &["potential MS16-014/CVE-2016-0042 relation; CLSID alone is not exact evidence"],
    },
    ClsidInfo {
        clsid: "14CE31DC-ABC2-484C-B061-CF3416AED8FF",
        name: "WUAEXT.DLL loader",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_14ce31dc-abc2-484c-b061-cf3416aed8ff.html",
        ],
        notes: &["loads WUAEXT.DLL"],
    },
    ClsidInfo {
        clsid: "18A06B6B-2F3F-4E2B-A611-52BE631B2D22",
        name: "Word.DocumentMacroEnabled.12",
        references: &[
            "https://github.com/apache/poi/blob/aa268199243921dd0d9e1dc8d96cc06331280c94/poi/src/main/java/org/apache/poi/hpsf/ClassIDPredefined.java#L66",
        ],
        notes: &["DOCM"],
    },
    ClsidInfo {
        clsid: "1D8A9B47-3A28-4CE2-8A4B-BD34E45BCEEB",
        name: "UPnP.DescriptionDocument",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_1d8a9b47-3a28-4ce2-8a4b-bd34e45bceeb.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "1EFB6596-857C-11D1-B16A-00C0F0283628",
        name: "MSCOMCTL.TabStrip",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L172",
            "https://github.com/cuckoosandbox/community/blob/14864b9fa2ba2576ca11887caf37616eaec6d941/modules/signatures/windows/office.py#L326",
            "https://github.com/cuckoosandbox/community/blob/14864b9fa2ba2576ca11887caf37616eaec6d941/modules/signatures/windows/office.py#L328",
        ],
        notes: &["often used for heap spray"],
    },
    ClsidInfo {
        clsid: "233C1507-6A77-46A4-9443-F871F945D258",
        name: "Shockwave Control Object",
        references: &[
            "https://support.microsoft.com/en-us/topic/security-settings-for-com-objects-in-office-b08a031c-0ab8-3796-b8ec-a89f9dbb443d",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "23CE100B-1390-49D6-BA00-F17D3AEE149C",
        name: "UmOutlookAddin.UmEvmCtrl",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L49",
        ],
        notes: &["potential MS16-014/CVE-2016-0042 relation; CLSID alone is not exact evidence"],
    },
    ClsidInfo {
        clsid: "29131539-2EED-1069-BF5D-00DD011186B7",
        name: "IBM/Lotus Notes COM interface",
        references: &[],
        notes: &["provided by NLSXBE.DLL"],
    },
    ClsidInfo {
        clsid: "3018609E-CDBC-47E8-A255-809D46BAA319",
        name: "SSCE DropTable Listener Object",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L1107",
        ],
        notes: &["can be used to bypass ASLR after another exploit"],
    },
    ClsidInfo {
        clsid: "3050F4D8-98B5-11CF-BB82-00AA00BDCE0B",
        name: "HTML Application",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_3050f4d8-98B5-11CF-BB82-00AA00BDCE0B.html",
            "https://support.microsoft.com/en-us/topic/security-settings-for-com-objects-in-office-b08a031c-0ab8-3796-b8ec-a89f9dbb443d",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "33BD73C2-7BB4-48F4-8DBC-82B8B313AE16",
        name: "osf.SandboxManager",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L105",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "33FD0563-D81A-4393-83CC-0195B1DA2F91",
        name: "UPnP.DescriptionDocumentEx",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_33fd0563-d81a-4393-83cc-0195b1da2f91.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "394C052E-B830-11D0-9A86-00C04FD8DBF7",
        name: "ELSEXT.DLL loader",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_394C052E-B830-11D0-9A86-00C04FD8DBF7.html",
        ],
        notes: &["loads ELSEXT.DLL"],
    },
    ClsidInfo {
        clsid: "3BA59FA5-41BF-4820-98E4-04645A806698",
        name: "osf.SandboxContent",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L104",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "41B9BE05-B3AF-460C-BF0B-2CDD44A093B1",
        name: "Search.XmlContentFilter",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_41B9BE05-B3AF-460C-BF0B-2CDD44A093B1.html",
        ],
        notes: &["potential exploit document; CVE not identified in source"],
    },
    ClsidInfo {
        clsid: "4315D437-5B8C-11D0-BD3B-00A0C911CE86",
        name: "Device Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_4315D437-5B8C-11D0-BD3B-00A0C911CE86.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "44F9A03B-A3EC-4F3B-9364-08E0007F21DF",
        name: "Control.TaskSymbol",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_44F9A03B-A3EC-4F3B-9364-08E0007F21DF.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "46E31370-3F7A-11CE-BED6-00AA00611080",
        name: "Forms.MultiPage",
        references: &[
            "https://learn.microsoft.com/en-us/dotnet/api/microsoft.vbe.interop.forms.multipageclass",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "4D29B490-49B2-11D0-93C3-7E0706000000",
        name: "Autodesk Inventor Part Document",
        references: &[
            "https://forums.autodesk.com/t5/inventor-programming-forum/inventor-2016-weldment-define-clsid/td-p/9248445",
            "https://mailman.astron.com/pipermail/file/2023-August/001218.html",
        ],
        notes: &["Inventor CFB root CLSID"],
    },
    ClsidInfo {
        clsid: "4D3263E4-CAB7-11D2-802A-0080C703929C",
        name: "AutoCAD 2000-2002 Document",
        references: &[],
        notes: &[],
    },
    ClsidInfo {
        clsid: "5E4405B0-5374-11CE-8E71-0020AF04B1D7",
        name: "AutoCAD R14 Document",
        references: &[],
        notes: &[],
    },
    ClsidInfo {
        clsid: "64818D10-4F9B-11CF-86EA-00AA00B929E8",
        name: "Microsoft PowerPoint.Show.8",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_64818D10-4F9B-11CF-86EA-00AA00B929E8.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "64818D11-4F9B-11CF-86EA-00AA00B929E8",
        name: "Microsoft PowerPoint.Slide.8",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_64818D11-4F9B-11CF-86EA-00AA00B929E8.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "66833FE6-8583-11D1-B16A-00C0F0283628",
        name: "MSCOMCTL.Toolbar",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L160",
            "https://github.com/cuckoosandbox/community/blob/14864b9fa2ba2576ca11887caf37616eaec6d941/modules/signatures/windows/office.py#L327",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "6A221957-2D85-42A7-8E19-BE33950D1DEB",
        name: "AutoCAD 2013 Document",
        references: &[],
        notes: &[],
    },
    ClsidInfo {
        clsid: "6AD4AE40-2FF1-4D88-B27A-F76FC7B40440",
        name: "BCSAddin.ManageSolutionHelper",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L21",
        ],
        notes: &["potential MS16-014/CVE-2016-0042 relation; CLSID alone is not exact evidence"],
    },
    ClsidInfo {
        clsid: "6E182020-F460-11CE-9BCD-00AA00608E01",
        name: "Forms.Frame",
        references: &[
            "https://learn.microsoft.com/en-us/dotnet/api/microsoft.vbe.interop.forms.frameclass",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "799ED9EA-FB5E-11D1-B7D6-00C04FC2AAE2",
        name: "Microsoft.VbaAddin",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L87",
        ],
        notes: &["potential MS16-014/CVE-2016-0042 relation; CLSID alone is not exact evidence"],
    },
    ClsidInfo {
        clsid: "79EAC9D0-BAF9-11CE-8C82-00AA004BA90B",
        name: "StdHlink",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_79eac9d0-baf9-11ce-8c82-00aa004ba90b.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "79EAC9D1-BAF9-11CE-8C82-00AA004BA90B",
        name: "StdHlinkBrowseContext",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_79eac9d1-baf9-11ce-8c82-00aa004ba90b.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "79EAC9E0-BAF9-11CE-8C82-00AA004BA90B",
        name: "URL Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_79eac9e0-baf9-11ce-8c82-00aa004ba90b.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "79EAC9E2-BAF9-11CE-8C82-00AA004BA90B",
        name: "HTTP Asynchronous Pluggable Protocol Handler",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_79eac9e2-baf9-11ce-8c82-00aa004ba90b.html",
        ],
        notes: &["http: protocol"],
    },
    ClsidInfo {
        clsid: "79EAC9E3-BAF9-11CE-8C82-00AA004BA90B",
        name: "FTP Asynchronous Pluggable Protocol Handler",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_79eac9e3-baf9-11ce-8c82-00aa004ba90b.html",
        ],
        notes: &["ftp: protocol"],
    },
    ClsidInfo {
        clsid: "79EAC9E5-BAF9-11CE-8C82-00AA004BA90B",
        name: "HTTPS Asynchronous Pluggable Protocol Handler",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_79eac9e5-baf9-11ce-8c82-00aa004ba90b.html",
        ],
        notes: &["https: protocol"],
    },
    ClsidInfo {
        clsid: "79EAC9E6-BAF9-11CE-8C82-00AA004BA90B",
        name: "MK Asynchronous Pluggable Protocol Handler",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_79eac9e6-baf9-11ce-8c82-00aa004ba90b.html",
        ],
        notes: &["mk: protocol"],
    },
    ClsidInfo {
        clsid: "79EAC9E7-BAF9-11CE-8C82-00AA004BA90B",
        name: "File Asynchronous Pluggable Protocol Handler",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_79eac9e7-baf9-11ce-8c82-00aa004ba90b.html",
        ],
        notes: &["file: and local: protocols"],
    },
    ClsidInfo {
        clsid: "7AABBB95-79BE-4C0F-8024-EB6AF271231C",
        name: "AutoCAD 2007-2009 Document",
        references: &[],
        notes: &[],
    },
    ClsidInfo {
        clsid: "85131630-480C-11D2-B1F9-00C04F86C324",
        name: "JSFile.HostEncode",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_85131630-480C-11D2-B1F9-00C04F86C324.html",
        ],
        notes: &["scrrun.dll JS file host encode object"],
    },
    ClsidInfo {
        clsid: "85131631-480C-11D2-B1F9-00C04F86C324",
        name: "VBSFile.HostEncode",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_85131631-480C-11D2-B1F9-00C04F86C324.html",
            "https://support.microsoft.com/en-us/topic/security-settings-for-com-objects-in-office-b08a031c-0ab8-3796-b8ec-a89f9dbb443d",
        ],
        notes: &["scrrun.dll VBS file host encode object"],
    },
    ClsidInfo {
        clsid: "8627E73B-B5AA-4643-A3B0-570EDA17E3E7",
        name: "UmOutlookAddin.ButtonBar",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L50",
        ],
        notes: &["potential MS16-014/CVE-2016-0042 relation; CLSID alone is not exact evidence"],
    },
    ClsidInfo {
        clsid: "88D969E5-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.DOMDocument.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L2992",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969E9-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.DSOControl.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L2996",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969E6-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.FreeThreadedDOMDocument.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L2993",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969F5-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.MXDigitalSignature.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L3004",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969F0-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.MXHTMLWriter.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L3002",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969F1-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.MXNamespaceManager.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L3003",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969EF-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.MXXMLWriter.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L3001",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969EE-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.SAXAttributes.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L3000",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969EC-8B8B-4C3D-859E-AF6CD158BE0F",
        name: "Msxml2.SAXXMLReader.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L2999",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969EB-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.ServerXMLHTTP.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L2998",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969EA-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.XMLHTTP.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L2997",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969E7-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.XMLSchemaCache.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L2994",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D969E8-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.XSLTemplate.5.0",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L2995",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "88D96A0C-F192-11D4-A65F-0040963251E5",
        name: "Msxml2.SAXXMLReader.6.0",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_88d96a0c-f192-11d4-a65f-0040963251e5.html",
        ],
        notes: &["msxml6.dll"],
    },
    ClsidInfo {
        clsid: "8E75D913-3D21-11D2-85C4-080009A0C626",
        name: "AutoCAD 2004-2006 Document",
        references: &[],
        notes: &[],
    },
    ClsidInfo {
        clsid: "9181DC5F-E07D-418A-ACA6-8EEA1ECB8E9E",
        name: "MSCOMCTL.TreeCtrl",
        references: &[
            "https://learn.microsoft.com/en-us/security-updates/securitybulletins/2012/ms12-027",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "975797FC-4E2A-11D0-B702-00C04FD8DBF7",
        name: "ELSEXT.DLL loader",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_975797FC-4E2A-11D0-B702-00C04FD8DBF7.html",
        ],
        notes: &["loads ELSEXT.DLL"],
    },
    ClsidInfo {
        clsid: "978C9E23-D4B0-11CE-BF2D-00AA003F40D0",
        name: "Forms.Label",
        references: &[
            "https://learn.microsoft.com/en-us/dotnet/api/microsoft.vbe.interop.forms.labelclass",
        ],
        notes: &["Microsoft Forms 2.0 Label"],
    },
    ClsidInfo {
        clsid: "996BF5E0-8044-4650-ADEB-0B013914E99C",
        name: "MSCOMCTL.ListViewCtrl",
        references: &[
            "https://learn.microsoft.com/en-us/security-updates/securitybulletins/2012/ms12-027",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "9C38ED61-D565-4728-AEEE-C80952F0ECDE",
        name: "Virtual Disk Service Loader",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_9C38ED61-D565-4728-AEEE-C80952F0ECDE.html",
        ],
        notes: &[
            "vdsldr.exe",
            "related to Microsoft Office Click-to-Run issue",
        ],
    },
    ClsidInfo {
        clsid: "A08A033D-1A75-4AB6-A166-EAD02F547959",
        name: "otkloadr WRAssembly Object",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L10",
            "https://github.com/cuckoosandbox/community/blob/14864b9fa2ba2576ca11887caf37616eaec6d941/modules/signatures/windows/office.py#L333",
        ],
        notes: &["can be used to bypass ASLR after another exploit"],
    },
    ClsidInfo {
        clsid: "B54F3741-5B07-11CF-A4B0-00AA004A55E8",
        name: "VBScript Language",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_B54F3741-5B07-11cf-A4B0-00AA004A55E8.html",
            "https://support.microsoft.com/en-us/topic/security-settings-for-com-objects-in-office-b08a031c-0ab8-3796-b8ec-a89f9dbb443d",
        ],
        notes: &["vbscript.dll", "ProgIDs: VBS, VBScript"],
    },
    ClsidInfo {
        clsid: "B801CA65-A1FC-11D0-85AD-444553540000",
        name: "Adobe Acrobat Document",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L3938",
        ],
        notes: &["PDF file"],
    },
    ClsidInfo {
        clsid: "BDD1F04B-858B-11D1-B16A-00C0F0283628",
        name: "MSCOMCTL.ListViewCtrl",
        references: &[
            "https://learn.microsoft.com/en-us/security-updates/securitybulletins/2012/ms12-027",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "C08AFD90-F2A1-11D1-8455-00A0C91F3880",
        name: "ShellBrowserWindow",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_c08afd90-f2a1-11d1-8455-00a0c91f3880.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "C62A69F0-16DC-11CE-9E98-00AA00574A4F",
        name: "Forms.Form",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L4255",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "C74190B6-8589-11D1-B16A-00C0F0283628",
        name: "MSCOMCTL.TreeCtrl",
        references: &[
            "https://learn.microsoft.com/en-us/security-updates/securitybulletins/2012/ms12-027",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "CCD068CD-1260-4AEA-B040-A87974EB3AEF",
        name: "UmOutlookAddin.RoomsCTP",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L55",
        ],
        notes: &["potential MS16-014/CVE-2016-0042 relation; CLSID alone is not exact evidence"],
    },
    ClsidInfo {
        clsid: "CDDBCC7C-BE18-4A58-9CBF-D62A012272CE",
        name: "osf.Sandbox",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L103",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "CDF1C8AA-2D25-43C7-8AFE-01F73A3C66DA",
        name: "UmOutlookAddin.InspectorContext",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L53",
        ],
        notes: &["potential MS16-014/CVE-2016-0042 relation; CLSID alone is not exact evidence"],
    },
    ClsidInfo {
        clsid: "CF4F55F4-8F87-4D47-80BB-5808164BB3F8",
        name: "Microsoft PowerPoint.Show.12",
        references: &[
            "https://github.com/apache/poi/blob/aa268199243921dd0d9e1dc8d96cc06331280c94/poi/src/main/java/org/apache/poi/hpsf/ClassIDPredefined.java#L76",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "D27CDB6E-AE6D-11CF-96B8-444553540000",
        name: "Shockwave Flash Object",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_D27CDB6E-AE6D-11cf-96B8-444553540000.html",
            "https://support.microsoft.com/en-us/topic/security-settings-for-com-objects-in-office-b08a031c-0ab8-3796-b8ec-a89f9dbb443d",
        ],
        notes: &["source notes many possible CVEs without naming specific IDs"],
    },
    ClsidInfo {
        clsid: "D27CDB70-AE6D-11CF-96B8-444553540000",
        name: "Shockwave Flash Object",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_D27CDB70-AE6D-11cf-96B8-444553540000.html",
            "https://support.microsoft.com/en-us/topic/security-settings-for-com-objects-in-office-b08a031c-0ab8-3796-b8ec-a89f9dbb443d",
        ],
        notes: &["source notes many possible CVEs without naming specific IDs"],
    },
    ClsidInfo {
        clsid: "D50FED35-0A08-4B17-B3E0-A8DD0EDE375D",
        name: "UmOutlookAddin.PlayOnPhoneDlg",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L54",
        ],
        notes: &["potential MS16-014/CVE-2016-0042 relation; CLSID alone is not exact evidence"],
    },
    ClsidInfo {
        clsid: "D7053240-CE69-11CD-A777-00DD01143C57",
        name: "Forms.CommandButton",
        references: &[
            "https://learn.microsoft.com/en-us/dotnet/api/microsoft.vbe.interop.forms.commandbuttonclass",
        ],
        notes: &["Microsoft Forms 2.0 CommandButton"],
    },
    ClsidInfo {
        clsid: "D70E31AD-2614-49F2-B0FC-ACA781D81F3E",
        name: "AutoCAD 2010-2012 Document",
        references: &[],
        notes: &[],
    },
    ClsidInfo {
        clsid: "D93CE8B5-3BF8-462C-A03F-DED2730078BA",
        name: "WUAEXT.DLL loader",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_D93CE8B5-3BF8-462C-A03F-DED2730078BA.html",
        ],
        notes: &["loads WUAEXT.DLL"],
    },
    ClsidInfo {
        clsid: "DF630910-1C1D-11D0-AE36-8C0F5E000000",
        name: "pythoncomloader27.dll",
        references: &[
            "https://support.microsoft.com/en-us/topic/security-settings-for-com-objects-in-office-b08a031c-0ab8-3796-b8ec-a89f9dbb443d",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "DFEAF541-F3E1-4C24-ACAC-99C30715084A",
        name: "Silverlight Object",
        references: &[
            "https://support.microsoft.com/en-us/topic/security-settings-for-com-objects-in-office-b08a031c-0ab8-3796-b8ec-a89f9dbb443d",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "E5CA59F5-57C4-4DD8-9BD6-1DEEEDD27AF4",
        name: "InkEd.InkEdit",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_E5CA59F5-57C4-4DD8-9BD6-1DEEEDD27AF4.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "E8CC4CBE-FDFF-11D0-B865-00A0C9081C1D",
        name: "MSDAORA.1",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L4936",
        ],
        notes: &["loads OCI.DLL and OCIW32.DLL"],
    },
    ClsidInfo {
        clsid: "E8CC4CBF-FDFF-11D0-B865-00A0C9081C1D",
        name: "OCI.DLL loader",
        references: &[
            "https://gist.github.com/olafhartong/980e9cd51925ff06a5a3fdfb24fb96c2/16253a7ac2f7ae1ecf338790236297d6b28efa9f#file-windows-clsid-csv-L4937",
        ],
        notes: &["loads OCI.DLL"],
    },
    ClsidInfo {
        clsid: "EAB22AC3-30C1-11CF-A7EB-0000C05BAE0B",
        name: "Shell.Explorer",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_EAB22AC3-30C1-11CF-A7EB-0000C05BAE0B.html",
        ],
        notes: &[],
    },
    ClsidInfo {
        clsid: "ECABAFC6-7F19-11D2-978E-0000F8757E2A",
        name: "New Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_ecabafc6-7f19-11d2-978e-0000f8757e2a.html",
        ],
        notes: &["moniker object"],
    },
    ClsidInfo {
        clsid: "ECABAFC9-7F19-11D2-978E-0000F8757E2A",
        name: "MQRT.DLL loader",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_ecabafc9-7f19-11d2-978e-0000f8757e2a.html",
        ],
        notes: &["loads MQRT.DLL"],
    },
    ClsidInfo {
        clsid: "ECABB0C7-7F19-11D2-978E-0000F8757E2A",
        name: "SOAP Moniker",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_ecabb0c7-7f19-11d2-978e-0000f8757e2a.html",
            "https://support.microsoft.com/en-us/topic/security-settings-for-com-objects-in-office-b08a031c-0ab8-3796-b8ec-a89f9dbb443d",
        ],
        notes: &["moniker object"],
    },
    ClsidInfo {
        clsid: "ECF44975-786E-462F-B02A-CBCCB1A2C4A2",
        name: "UmOutlookAddin.FormRegionContext",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L52",
        ],
        notes: &["potential MS16-014/CVE-2016-0042 relation; CLSID alone is not exact evidence"],
    },
    ClsidInfo {
        clsid: "F778C6B4-C08B-11D2-976C-00C04F79DB19",
        name: "ELSEXT.DLL loader",
        references: &[
            "https://www.securify.nl/advisory/event-viewer-snapin-multiple-dll-side-loading-vulnerabilities/",
        ],
        notes: &["loads ELSEXT.DLL"],
    },
    ClsidInfo {
        clsid: "F20DA720-C02F-11CE-927B-0800095AE340",
        name: "OLE Package Object",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_F20DA720-C02F-11CE-927B-0800095AE340.html",
        ],
        notes: &["may contain and run an embedded file"],
    },
    ClsidInfo {
        clsid: "F414C260-6AC0-11CF-B6D1-00AA00BBBB58",
        name: "JScript Language",
        references: &[
            "https://strontic.github.io/xcyclopedia/library/clsid_f414c260-6ac0-11cf-b6d1-00aa00bbbb58.html",
        ],
        notes: &[
            "jscript.dll",
            "ProgIDs: ECMAScript, JavaScript, JScript, LiveScript",
        ],
    },
    ClsidInfo {
        clsid: "F4754C9B-64F5-4B40-8AF4-679732AC0607",
        name: "Microsoft Word Document",
        references: &[
            "https://github.com/cuckoosandbox/community/blob/14864b9fa2ba2576ca11887caf37616eaec6d941/modules/signatures/windows/office.py#L334",
        ],
        notes: &["ProgID: Word.Document.12"],
    },
    ClsidInfo {
        clsid: "F959DBBB-3867-41F2-8E5F-3B8BEFAA81B3",
        name: "UmOutlookAddin.FormRegionAddin",
        references: &[
            "https://github.com/nccgroup/yaml2yara/blob/74eba7f4e124c6ecf9b7261d4c886f5cdcc71211/sample_data/office_exploits/ole.yaml#L51",
        ],
        notes: &["potential MS16-014/CVE-2016-0042 relation; CLSID alone is not exact evidence"],
    },
];

#[cfg(test)]
mod tests {
    use super::{lookup_clsid, normalize_clsid_string};

    #[test]
    fn normalizes_common_clsid_spellings() {
        assert_eq!(
            normalize_clsid_string("{00020820-0000-0000-c000-000000000046}").as_deref(),
            Some("00020820-0000-0000-C000-000000000046")
        );
        assert_eq!(
            normalize_clsid_string("0002082000000000c000000000000046").as_deref(),
            Some("00020820-0000-0000-C000-000000000046")
        );
    }

    #[test]
    fn keeps_cve_identity_out_of_clsid_names() {
        let info = lookup_clsid("0002ce02-0000-0000-c000-000000000046").unwrap();
        assert_eq!(info.name, "Microsoft Equation 3.0");
        assert!(!info.name.contains("CVE-"));
    }

    #[test]
    fn rendered_references_are_entry_specific() {
        for info in super::CLSID_CATALOG {
            for reference in info.references {
                assert!(!reference.contains("uuid.pirate-server.com"));
                if reference.contains("gist.github.com/olafhartong") {
                    assert!(reference.contains("#file-windows-clsid-csv-L"));
                }
                if reference.contains("gist.github.com/inaz2") {
                    assert!(
                        reference
                            .contains("#file-clsid_windows10enterpriseevaluation_10-0-19041-csv-L")
                    );
                }
                assert!(!reference.contains("/blob/master/"));
                assert!(!reference.contains("/blob/main/"));
                assert!(!reference.contains("/blob/trunk/"));
                if reference.contains("strontic.github.io/xcyclopedia/library/clsid_") {
                    let linked = reference
                        .strip_prefix("https://strontic.github.io/xcyclopedia/library/clsid_")
                        .and_then(|rest| rest.strip_suffix(".html"))
                        .expect("xCyclopedia reference should use a direct CLSID page");
                    assert_eq!(linked.to_ascii_uppercase(), info.clsid);
                }
            }
        }
    }
}
