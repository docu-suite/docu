use std::collections::BTreeMap;

use crate::PcodeHostData;
use crate::host_api::normalize_pcode_runtime_call_name;
use crate::project_identifiers::ProjectIdentifierPcodeEncoding;

pub(crate) const CURRENT_OBJECT_IDENTIFIER_ID: u16 = 0xffff;

#[derive(Clone, Debug, Default)]
pub struct PcodeNameMap {
    pub(crate) identifiers: BTreeMap<u16, String>,
    pub(crate) members: BTreeMap<u16, String>,
    pub(crate) named_arguments: BTreeMap<u16, String>,
    pub(crate) project_identifier_bias_alternates: BTreeMap<u16, Vec<String>>,
    pub(crate) constructor_types: BTreeMap<u16, String>,
    pub(crate) host_data: PcodeHostData,
    pub(crate) vba_version: Option<u8>,
    pub(crate) is_64bit: bool,
    pub(crate) render_internal_names: bool,
}

impl PcodeNameMap {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn from_project_identifiers(
        identifiers: &[String],
        vba_version: Option<u8>,
        is_64bit: bool,
    ) -> Self {
        Self::from_project_identifier_table(identifiers, None, vba_version, is_64bit)
    }

    pub fn from_project_identifier_table(
        identifiers: &[String],
        base: Option<u16>,
        vba_version: Option<u8>,
        is_64bit: bool,
    ) -> Self {
        let mut names = Self::new();
        names.vba_version = vba_version;
        names.is_64bit = is_64bit;
        names.render_internal_names = true;
        let encoding = ProjectIdentifierPcodeEncoding::new(base, vba_version, is_64bit);
        for (index, name) in identifiers.iter().enumerate() {
            if name.is_empty() {
                continue;
            }
            let Some(id) = encoding.primary_id(index) else {
                continue;
            };
            names = names
                .with_identifier(id, name.clone())
                .with_member(id, name.clone())
                .with_named_argument(id, name.clone());
            for alternate_id in encoding.alternate_ids(index) {
                if alternate_id != id {
                    names =
                        names.with_project_identifier_bias_alternate(alternate_id, name.clone());
                }
            }
        }
        names
    }

    pub fn with_identifier(mut self, id: u16, name: impl Into<String>) -> Self {
        self.identifiers.insert(id, name.into());
        self
    }

    pub fn with_member(mut self, id: u16, name: impl Into<String>) -> Self {
        self.members.insert(id, name.into());
        self
    }

    pub fn with_named_argument(mut self, id: u16, name: impl Into<String>) -> Self {
        self.named_arguments.insert(id, name.into());
        self
    }

    pub fn with_host_data(mut self, host_data: PcodeHostData) -> Self {
        self.host_data = host_data;
        self
    }

    pub(crate) fn with_constructor_type(mut self, id: u16, name: impl Into<String>) -> Self {
        self.constructor_types.insert(id, name.into());
        self
    }

    pub(crate) fn with_project_identifier_bias_alternate(
        mut self,
        id: u16,
        name: impl Into<String>,
    ) -> Self {
        let name = name.into();
        let alternates = self
            .project_identifier_bias_alternates
            .entry(id)
            .or_default();
        if !alternates
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(&name))
        {
            alternates.push(name);
        }
        self
    }

    pub(crate) fn constructor_type(&self, id: u16) -> Option<&str> {
        self.constructor_types.get(&id).map(String::as_str)
    }

    pub(crate) fn identifier(&self, id: u16) -> Option<&str> {
        self.identifiers.get(&id).map(String::as_str).or_else(|| {
            self.render_internal_names
                .then(|| internal_vba_identifier_name(id, self.vba_version))
                .flatten()
        })
    }

    pub(crate) fn identifier_id(&self, name: &str) -> Option<u16> {
        self.identifiers
            .iter()
            .find_map(|(id, candidate)| candidate.eq_ignore_ascii_case(name).then_some(*id))
    }

    pub(crate) fn identifier_ids(&self, name: &str) -> Vec<u16> {
        self.identifiers
            .iter()
            .filter_map(|(id, candidate)| candidate.eq_ignore_ascii_case(name).then_some(*id))
            .collect()
    }

    pub fn render_identifier_name(&self, id: u16) -> String {
        self.identifier(id)
            .map(str::to_string)
            .unwrap_or_else(|| format!("id(0x{id:04x})"))
    }

    pub(crate) fn explicit_identifier(&self, id: u16) -> Option<&str> {
        self.identifiers.get(&id).map(String::as_str)
    }

    pub(crate) fn member(&self, id: u16) -> Option<&str> {
        self.members.get(&id).map(String::as_str).or_else(|| {
            self.render_internal_names
                .then(|| internal_vba_member_name(id, self.vba_version))
                .flatten()
        })
    }

    pub fn render_member_name(&self, id: u16) -> String {
        self.member(id)
            .map(str::to_string)
            .unwrap_or_else(|| format!("member(0x{id:04x})"))
    }

    pub(crate) fn named_argument(&self, id: u16) -> Option<&str> {
        self.named_arguments
            .get(&id)
            .map(String::as_str)
            .or_else(|| {
                (self.render_internal_names && self.vba_version == Some(5))
                    .then(|| internal_vba_identifier_name(id, self.vba_version))
                    .flatten()
            })
    }

    pub(crate) fn project_identifier_bias_alternate_matches(
        &self,
        id: u16,
        mut predicate: impl FnMut(&str) -> bool,
    ) -> bool {
        self.project_identifier_bias_alternates
            .get(&id)
            .is_some_and(|alternates| alternates.iter().any(|name| predicate(name)))
    }

    pub(crate) fn id_matches_primary_or_project_bias_name(
        &self,
        id: u16,
        rendered_name: &str,
        expected_name: &str,
    ) -> bool {
        let expected_name = normalize_pcode_runtime_call_name(expected_name);
        normalize_pcode_runtime_call_name(rendered_name) == expected_name
            || self.id_has_project_bias_name_normalized(id, &expected_name)
    }

    pub(crate) fn id_has_project_bias_name(&self, id: u16, expected_name: &str) -> bool {
        let expected_name = normalize_pcode_runtime_call_name(expected_name);
        self.id_has_project_bias_name_normalized(id, &expected_name)
    }

    fn id_has_project_bias_name_normalized(&self, id: u16, expected_name: &str) -> bool {
        self.project_identifier_bias_alternate_matches(id, |candidate| {
            normalize_pcode_runtime_call_name(candidate) == expected_name
        })
    }
}

fn internal_vba_identifier_name(id: u16, vba_version: Option<u8>) -> Option<&'static str> {
    if id == CURRENT_OBJECT_IDENTIFIER_ID {
        // The compiled VBA p-code expression stream can use 0xFFFF as the
        // current object sentinel for the source-level `Me` keyword:
        // https://learn.microsoft.com/en-us/office/vba/language/reference/user-interface-help/me-keyword
        // Public form/class samples compile constructs such as `Unload Me`
        // into calls with this operand.
        return Some("Me");
    }
    if vba_version == Some(5) {
        // VBA5 has a different reserved identifier table. Leave unverified slots unresolved.
        return match id {
            0x00ae => Some("Format"),
            0x00de => Some("Left"),
            0x00fc => Some("Mid"),
            0x0108 => Some("Name"),
            0x0134 => Some("Random"),
            0x014a => Some("Select"),
            0x0158 => Some("Step"),
            0x0166 => Some("Text"),
            0x016e => Some("Type"),
            _ => None,
        };
    }
    internal_vba_name_by_index(id >> 1)
}

fn internal_vba_name_by_index(index: u16) -> Option<&'static str> {
    // The compiled VBA p-code internal identifier table is not documented by
    // [MS-OVBA]. These entries are the currently corpus-observed names,
    // cross-checked against the installed VBE7.DLL keyword sequence. VBE7.DLL
    // strings show `While`, `Width`, `With`, `WithEvents`, `Write`, `Xor`;
    // Excel-generated p-code fixtures show `WithEvents` as a declaration
    // marker, `With` as an opcode, `.Write(...)` as the 0x0186 name operand,
    // and source-level `Xor` as opcode 0x02.
    match index {
        12 => Some("B"),
        16 => Some("Boolean"),
        20 => Some("Call"),
        29 => Some("ChDir"),
        32 => Some("CLng"),
        33 => Some("Close"),
        38 => Some("CurDir"),
        45 => Some("Date"),
        63 => Some("Dir"),
        66 => Some("DoEvents"),
        72 => Some("End"),
        77 => Some("Error"),
        82 => Some("F"),
        86 => Some("Format"),
        88 => Some("FreeFile"),
        91 => Some("Get"),
        95 => Some("Goto"),
        110 => Some("Left"),
        116 => Some("Line"),
        118 => Some("Load"),
        125 => Some("Mid"),
        131 => Some("Name"),
        139 => Some("Open"),
        154 => Some("Randomize"),
        164 => Some("Select"),
        174 => Some("Space"),
        178 => Some("Text"),
        180 => Some("To"),
        182 => Some("Type"),
        185 => Some("Unload"),
        192 => Some("Width"),
        193 => Some("With"),
        194 => Some("WithEvents"),
        195 => Some("Write"),
        196 => Some("Xor"),
        _ => None,
    }
}

fn internal_vba_member_name(id: u16, vba_version: Option<u8>) -> Option<&'static str> {
    internal_vba_identifier_name(id, vba_version)
}
