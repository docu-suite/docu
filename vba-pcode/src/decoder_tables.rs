use crate::{PcodeBinaryOp, PcodeUnaryOp};

pub(crate) fn is_multibyte_opcode_start(opcode: u16) -> bool {
    matches!(
        opcode,
        0x001f
            | 0x0020
            | 0x0021
            | 0x0024
            | 0x0025
            | 0x0027
            | 0x0028
            | 0x002b
            | 0x002c
            | 0x002e
            | 0x0032
            | 0x0041
            | 0x0042
            | 0x0043
            | 0x0044
            | 0x0075
            | 0x00b6
            | 0x00b9
            | 0x00cc
            | 0x00d4
            | 0x00e0
            | 0x00e3
            | 0x00e6
            | 0x00e7
            | 0x00f5
            | 0x0105
    )
}

pub(crate) fn binary_opcode(opcode: u16) -> Option<PcodeBinaryOp> {
    Some(match opcode {
        0x0000 => PcodeBinaryOp::Imp,
        0x0001 => PcodeBinaryOp::Eqv,
        0x0002 => PcodeBinaryOp::Xor,
        0x0003 => PcodeBinaryOp::Or,
        0x0004 => PcodeBinaryOp::And,
        0x0005 => PcodeBinaryOp::Eq,
        0x0006 => PcodeBinaryOp::Ne,
        0x0007 => PcodeBinaryOp::Le,
        0x0008 => PcodeBinaryOp::Ge,
        0x0009 => PcodeBinaryOp::Lt,
        0x000a => PcodeBinaryOp::Gt,
        0x000b => PcodeBinaryOp::Add,
        0x000c => PcodeBinaryOp::Sub,
        0x000d => PcodeBinaryOp::Mod,
        0x000e => PcodeBinaryOp::IDiv,
        0x000f => PcodeBinaryOp::Mul,
        0x0010 => PcodeBinaryOp::Div,
        0x0011 => PcodeBinaryOp::Concat,
        0x0012 => PcodeBinaryOp::Like,
        0x0013 => PcodeBinaryOp::Pwr,
        0x0014 => PcodeBinaryOp::Is,
        _ => return None,
    })
}

pub(crate) fn unary_opcode(opcode: u16) -> Option<PcodeUnaryOp> {
    Some(match opcode {
        0x0015 => PcodeUnaryOp::Not,
        0x0016 => PcodeUnaryOp::Neg,
        0x0017 => PcodeUnaryOp::FnAbs,
        0x0018 => PcodeUnaryOp::FnFix,
        0x0019 => PcodeUnaryOp::FnInt,
        0x001a => PcodeUnaryOp::FnSgn,
        0x001b => PcodeUnaryOp::FnLen,
        0x001c => PcodeUnaryOp::FnLenB,
        0x001d => PcodeUnaryOp::Paren,
        _ => return None,
    })
}

pub(crate) fn simple_opcode_name(opcode: u16) -> Option<&'static str> {
    Some(match opcode {
        0x001e => "Sharp",
        0x0045 => "Assert",
        0x0047 => "BoSImplicit",
        0x0048 => "BoL",
        0x0057 => "CloseAll",
        0x004b => "Case",
        0x004c => "CaseTo",
        0x004d => "CaseGt",
        0x004e => "CaseLt",
        0x004f => "CaseGe",
        0x0050 => "CaseLe",
        0x0051 => "CaseNe",
        0x0052 => "CaseEq",
        0x0053 => "CaseElse",
        0x0054 => "CaseDone",
        0x0058 => "Coerce",
        0x0059 => "CoerceVar",
        0x005b => "Debug",
        0x005d => "Dim",
        0x005e => "DimImplicit",
        0x005f => "Do",
        0x0060 => "DoEvents",
        0x0061 => "DoUntil",
        0x0062 => "DoWhile",
        0x0063 => "Else",
        0x0064 => "ElseBlock",
        0x0065 => "ElseIfBlock",
        0x0067 => "End",
        0x0068 => "EndContext",
        0x006a => "EndIf",
        0x006b => "EndIfBlock",
        0x006c => "EndImmediate",
        0x006d => "EndProp",
        0x006e => "EndSelect",
        0x0070 => "EndType",
        0x0071 => "EndWith",
        0x0073 => "Error",
        0x0078 => "ExitDo",
        0x0079 => "ExitFor",
        0x007a => "ExitFunc",
        0x007b => "ExitProp",
        0x007c => "ExitSub",
        0x007d => "FnCurDir",
        0x007e => "FnDir",
        0x007f => "Empty0",
        0x0080 => "Empty1",
        0x0081 => "FnError",
        0x0082 => "FnFormat",
        0x0083 => "FnFreeFile",
        0x0084 => "FnInStr",
        0x0085 => "FnInStr3",
        0x0086 => "FnInStr4",
        0x0087 => "FnInStrB",
        0x0088 => "FnInStrB3",
        0x0089 => "FnInStrB4",
        0x008b => "FnMid",
        0x008c => "FnMidB",
        0x008d => "FnStrComp",
        0x008e => "FnStrComp3",
        0x008f => "FnStringVar",
        0x0090 => "FnStringStr",
        0x0092 => "For",
        0x0093 => "ForEach",
        0x0095 => "ForStep",
        0x0098 => "GetRec",
        0x009b => "If",
        0x009c => "IfBlock",
        0x00a0 => "Input",
        0x00a1 => "InputDone",
        0x00a2 => "InputItem",
        0x00a4 => "Let",
        0x00a7 => "LineInput",
        0x00ab => "LitDefault",
        0x00b2 => "LitNothing",
        0x00b8 => "LitSmallI2",
        0x00ba => "LitVarSpecial",
        0x00bb => "Lock",
        0x00bc => "Loop",
        0x00bd => "LoopUntil",
        0x00be => "LoopWhile",
        0x00bf => "LSet",
        0x00c0 => "Me",
        0x00c1 => "MeImplicit",
        0x00c6 => "Mid",
        0x00c7 => "MidB",
        0x00c8 => "Name",
        0x00ca => "Next",
        0x00cb => "NextVar",
        0x00d0 => "Option",
        0x00d1 => "OptionBase",
        0x00d2 => "ParamByVal",
        0x00d3 => "ParamOmitted",
        0x00d5 => "PrintChan",
        0x00d6 => "PrintComma",
        0x00d7 => "PrintEoS",
        0x00d8 => "PrintItemComma",
        0x00d9 => "PrintItemNL",
        0x00da => "PrintItemSemi",
        0x00db => "PrintNL",
        0x00dc => "PrintObj",
        0x00dd => "PrintSemi",
        0x00de => "PrintSpc",
        0x00df => "PrintTab",
        0x00e0 => "PrintTabComma",
        0x00e2 => "PutRec",
        0x00e9 => "Return",
        0x00ea => "RSet",
        0x00ec => "Seek",
        0x00ed => "SelectCase",
        0x00ef => "SelectType",
        0x00f0 => "SetStmt",
        0x00f2 => "Stop",
        0x00f4 => "Unlock",
        0x00f5 => "VarDefn",
        0x00f6 => "Wend",
        0x00f7 => "While",
        0x00f8 => "With",
        0x00f9 => "WriteChan",
        0x00fa => "ConstFuncExpr",
        0x00fc => "LbIf",
        0x00fd => "LbElse",
        0x00fe => "LbElseIf",
        0x00ff => "LbEndIf",
        0x0100 => "LbMark",
        0x0101 => "EndForVariable",
        0x0102 => "StartForVariable",
        0x0103 => "NewRedim",
        0x0104 => "StartWithExpr",
        0x0106 => "EndEnum",
        0x0107 => "Illegal",
        _ => return None,
    })
}

pub(crate) fn simple_u16_opcode_name(opcode: u16) -> Option<&'static str> {
    Some(match opcode {
        0x0046 => "BoS",
        0x0055 => "Circle",
        0x0056 => "Close",
        0x0072 => "Erase",
        0x008a => "FnLBound",
        0x0091 => "FnUBound",
        0x00cf => "Open",
        0x00e1 => "PSet",
        0x00eb => "Scale",
        _ => return None,
    })
}

pub(crate) fn named_opcode_name(opcode: u16) -> Option<&'static str> {
    Some(match opcode {
        0x0022 => "DictLd",
        0x0029 => "DictSt",
        0x0036 => "DictLdWith",
        0x0049 => "LdAddressOf",
        0x004a => "MemAddressOf",
        0x0099 => "GoSub",
        0x009a => "GoTo",
        0x009d => "TypeOf",
        0x009e => "IfTypeBlock",
        0x00a3 => "Label",
        0x00a5 => "Line",
        0x00a8 => "LineNum",
        0x00c9 => "New",
        0x00cc => "OnError",
        0x00d4 => "ParamNamed",
        0x00e8 => "Resume",
        0x00fb => "LbConst",
        0x0105 => "SetOrSt",
        _ => return None,
    })
}

pub(crate) fn dword_arg_opcode_name(opcode: u16) -> Option<&'static str> {
    Some(match opcode {
        0x0066 => "ElseIfTypeBlock",
        0x0074 => "EventDecl",
        0x009f => "Implements",
        0x0094 => "ForEachAs",
        0x0097 => "FuncDefnSave",
        0x009d => "TypeOf",
        0x009e => "IfTypeBlock",
        0x00ee => "SelectIs",
        0x00f3 => "Type",
        0x00f5 => "VarDefn",
        _ => return None,
    })
}

pub(crate) fn named_arg_count_opcode_name(opcode: u16) -> Option<&'static str> {
    Some(match opcode {
        0x0026 => "ArgsDictLd",
        0x002d => "ArgsDictSt",
        0x0076 => "ArgsMemRaiseEvent",
        0x0077 => "ArgsMemRaiseEventWith",
        _ => return None,
    })
}

pub(crate) fn fixed_word_operand_opcode(opcode: u16) -> Option<(&'static str, usize)> {
    Some(match opcode {
        0x0023 => ("IndexLd", 1),
        0x0031 => ("IndexSet", 1),
        0x005a => ("Context", 2),
        0x005c => ("DefType", 2),
        0x009f => ("Implements", 4),
        0x00c2 => ("MemRedim", 3),
        0x00c3 => ("MemRedimWith", 3),
        0x00c4 => ("MemRedimAs", 3),
        0x00c5 => ("MemRedimAsWith", 3),
        0x00e4 => ("Redim", 3),
        0x00e5 => ("RedimAs", 3),
        // Public p-code samples identify `Stack` as opcode 0x00f1 with two
        // fixed word operands. Decode it conservatively until an
        // Office-generated fixture proves source-level semantics.
        0x00f1 => ("Stack", 2),
        _ => return None,
    })
}

pub(crate) fn numeric_literal_opcode(opcode: u16) -> Option<(&'static str, usize)> {
    Some(match opcode {
        0x00a9 => ("LitCy", 8),
        0x00aa => ("LitDate", 8),
        0x00ae => ("LitDI8", 8),
        0x00b1 => ("LitHI8", 8),
        0x00b3 => ("LitOI2", 2),
        0x00b4 => ("LitOI4", 4),
        0x00b5 => ("LitOI8", 8),
        0x00b6 => ("LitR4", 4),
        0x00b7 => ("LitR8", 8),
        _ => return None,
    })
}
