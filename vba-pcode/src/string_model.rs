use crate::PcodeLiftedExpr;

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PcodeStringFunctionSummary {
    pub(crate) parameter_id: u16,
    pub(crate) kind: PcodeStringFunctionSummaryKind,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum PcodeStringFunctionSummaryKind {
    Base64Decode,
    ReplaceChain(Vec<PcodeStringFunctionStep>),
    SimpleReturn {
        parameter_ids: Vec<u16>,
        expr: PcodeLiftedExpr,
    },
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct PcodeStringFunctionStep {
    pub(crate) source: PcodeStringFunctionSource,
    pub(crate) from: String,
    pub(crate) to: String,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum PcodeStringFunctionSource {
    Parameter,
    ReturnValue,
}
