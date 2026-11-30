#[derive(Clone, Debug)]
pub struct PcodeModuleInput<'a> {
    pub module_name: &'a str,
    pub module_kind: &'a str,
    pub stream_name: &'a str,
    pub codepage: Option<u16>,
    pub version: Option<u16>,
    pub vba_version: Option<u8>,
    pub big_endian: bool,
    pub is_64bit: bool,
    pub line_count: Option<usize>,
    pub pcode_start: Option<usize>,
    pub lines: &'a [PcodeLineInput],
    pub compiled: &'a [u8],
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PcodeLineInput {
    pub index: usize,
    pub flags: u32,
    pub length: usize,
    pub offset: Option<usize>,
}

#[derive(Clone, Copy, Debug)]
pub struct PcodeProcedureName<'a> {
    pub name: &'a str,
    pub kind: &'a str,
}

#[derive(Clone, Copy, Debug)]
pub struct PcodeProcedureParameter<'a> {
    pub name: &'a str,
    pub typ: Option<&'a str>,
}

#[derive(Clone, Debug)]
pub struct PcodeProcedureContext<'a> {
    pub name: &'a str,
    pub kind: &'a str,
    pub parameters: Vec<PcodeProcedureParameter<'a>>,
}

impl<'a> PcodeProcedureContext<'a> {
    pub(crate) fn name_only(&self) -> PcodeProcedureName<'a> {
        PcodeProcedureName {
            name: self.name,
            kind: self.kind,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PcodeOwnedProcedureContext {
    pub name: String,
    pub kind: &'static str,
    pub parameters: Vec<PcodeOwnedProcedureParameter>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PcodeOwnedProcedureParameter {
    pub name: String,
    pub typ: Option<String>,
}
