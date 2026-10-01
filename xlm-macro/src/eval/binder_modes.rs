#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ArgumentMode {
    /// Evaluate the argument to a scalar/range value before the handler uses it.
    EagerValue,
    /// Preserve the expression until control flow decides whether it is needed.
    LazyBranch,
    /// Preserve reference identity when possible instead of projecting to value.
    Reference,
    /// Accept either reference identity or a scalar value depending on the argument shape.
    ReferenceOrValue,
    /// Test whether the expression resolves to a reference without treating failure as an error.
    ReferenceTest,
    /// Preserve a range shape for functions that operate on areas or arrays.
    Range,
    /// Preserve formula text for staging commands such as FORMULA.FILL.
    FormulaText,
    /// Preserve the syntactic label for defined-name commands.
    DefinedNameLabel,
    /// Preserve caller expression/reference metadata for XLM macro-cell calls.
    MacroCallArgument,
    /// Side-effect command argument; evaluate enough to render, but keep text.
    SideEffectArgument,
}

impl ArgumentMode {
    pub(super) fn diagnostic_name(self) -> &'static str {
        match self {
            Self::EagerValue => "eager-value",
            Self::LazyBranch => "lazy-branch",
            Self::Reference => "reference",
            Self::ReferenceOrValue => "reference-or-value",
            Self::ReferenceTest => "reference-test",
            Self::Range => "range",
            Self::FormulaText => "formula-text",
            Self::DefinedNameLabel => "defined-name-label",
            Self::MacroCallArgument => "macro-call-argument",
            Self::SideEffectArgument => "side-effect-argument",
        }
    }
}

pub(super) fn argument_modes_for_function(name: &str, arity: usize) -> Vec<ArgumentMode> {
    let mut modes = vec![ArgumentMode::EagerValue; arity];
    if apply_control_argument_modes(name, &mut modes) {
        return modes;
    }
    if apply_defined_name_argument_modes(name, &mut modes) {
        return modes;
    }
    if apply_reference_argument_modes(name, &mut modes) {
        return modes;
    }
    if apply_range_argument_modes(name, arity, &mut modes) {
        return modes;
    }
    if apply_formula_argument_modes(name, &mut modes) {
        return modes;
    }
    if apply_side_effect_argument_modes(name, &mut modes) {
        return modes;
    }
    modes
}

fn apply_control_argument_modes(name: &str, modes: &mut [ArgumentMode]) -> bool {
    match name {
        "IF" | "IFERROR" => {
            for mode in modes.iter_mut().skip(1) {
                *mode = ArgumentMode::LazyBranch;
            }
            true
        }
        "CHOOSE" => {
            for mode in modes.iter_mut().skip(1) {
                *mode = ArgumentMode::LazyBranch;
            }
            true
        }
        "ARGUMENT" => {
            modes.fill(ArgumentMode::MacroCallArgument);
            true
        }
        "USER" => {
            set_mode(modes, 0, ArgumentMode::Reference);
            for mode in modes.iter_mut().skip(1) {
                *mode = ArgumentMode::MacroCallArgument;
            }
            true
        }
        _ => false,
    }
}

fn apply_defined_name_argument_modes(name: &str, modes: &mut [ArgumentMode]) -> bool {
    match name {
        "SET.NAME" | "DEFINE.NAME" | "DELETE.NAME" => {
            set_mode(modes, 0, ArgumentMode::DefinedNameLabel);
            true
        }
        _ => false,
    }
}

fn apply_reference_argument_modes(name: &str, modes: &mut [ArgumentMode]) -> bool {
    match name {
        "GET.CELL" | "CELL" => {
            set_mode(modes, 1, ArgumentMode::Reference);
            true
        }
        "GET.FORMULA" | "GET.NOTE" => {
            set_mode(modes, 0, ArgumentMode::Reference);
            true
        }
        "SHEET" => {
            set_mode(modes, 0, ArgumentMode::ReferenceOrValue);
            true
        }
        "ISREF" => {
            set_mode(modes, 0, ArgumentMode::ReferenceTest);
            true
        }
        "ON.TIME" => {
            set_mode(modes, 1, ArgumentMode::ReferenceOrValue);
            true
        }
        "NOTE" => {
            set_mode(modes, 1, ArgumentMode::Reference);
            true
        }
        "OFFSET" | "REFTEXT" | "DEREF" | "ROW" | "COLUMN" => {
            set_mode(modes, 0, ArgumentMode::Reference);
            true
        }
        "ABSREF" => {
            set_mode(modes, 1, ArgumentMode::Reference);
            true
        }
        "RELREF" => {
            for mode in modes.iter_mut().take(2) {
                *mode = ArgumentMode::Reference;
            }
            true
        }
        "AREAS" | "ROWS" | "COLUMNS" => {
            set_mode(modes, 0, ArgumentMode::Range);
            true
        }
        _ => false,
    }
}

fn apply_range_argument_modes(name: &str, arity: usize, modes: &mut [ArgumentMode]) -> bool {
    match name {
        "AVEDEV" | "AVERAGE" | "AVERAGEA" | "COUNT" | "DEVSQ" | "GEOMEAN" | "HARMEAN" | "KURT"
        | "MAX" | "MAXA" | "MEDIAN" | "MIN" | "MINA" | "MODE" | "PRODUCT" | "SKEW" | "STDEV"
        | "STDEVA" | "STDEVP" | "STDEVPA" | "SUM" | "SUMPRODUCT" | "VAR" | "VARA" | "VARP"
        | "VARPA" => {
            modes.fill(ArgumentMode::Range);
            true
        }
        "INDEX" => {
            set_mode(modes, 0, ArgumentMode::Range);
            true
        }
        "MATCH" => {
            set_mode(modes, 1, ArgumentMode::Range);
            true
        }
        "LOOKUP" => {
            for mode in modes.iter_mut().skip(1).take(2) {
                *mode = ArgumentMode::Range;
            }
            true
        }
        "HLOOKUP" | "VLOOKUP" => {
            set_mode(modes, 1, ArgumentMode::Range);
            true
        }
        "COUNTBLANK" | "COUNTA" | "COUNTIF" => {
            set_mode(modes, 0, ArgumentMode::Range);
            true
        }
        "SUMIF" | "AVERAGEIF" => {
            set_mode(modes, 0, ArgumentMode::Range);
            set_mode(modes, 2, ArgumentMode::Range);
            true
        }
        "COUNTIFS" => {
            for index in (0..arity).step_by(2) {
                set_mode(modes, index, ArgumentMode::Range);
            }
            true
        }
        "SUMIFS" | "AVERAGEIFS" => {
            set_mode(modes, 0, ArgumentMode::Range);
            for index in (1..arity).step_by(2) {
                set_mode(modes, index, ArgumentMode::Range);
            }
            true
        }
        "DAVERAGE" | "DCOUNT" | "DCOUNTA" | "DGET" | "DMAX" | "DMIN" | "DPRODUCT" | "DSTDEV"
        | "DSTDEVP" | "DSUM" | "DVAR" | "DVARP" => {
            set_mode(modes, 0, ArgumentMode::Range);
            set_mode(modes, 2, ArgumentMode::Range);
            true
        }
        "MDETERM" | "MINVERSE" | "TRANSPOSE" => {
            set_mode(modes, 0, ArgumentMode::Range);
            true
        }
        "MMULT" | "FREQUENCY" | "CHITEST" => {
            for mode in modes.iter_mut().take(2) {
                *mode = ArgumentMode::Range;
            }
            true
        }
        "LARGE" | "SMALL" | "PERCENTILE" | "QUARTILE" | "PERCENTRANK" | "TRIMMEAN" | "ZTEST" => {
            set_mode(modes, 0, ArgumentMode::Range);
            true
        }
        "RANK" => {
            set_mode(modes, 1, ArgumentMode::Range);
            true
        }
        "PROB" => {
            for mode in modes.iter_mut().take(2) {
                *mode = ArgumentMode::Range;
            }
            true
        }
        "SERIESSUM" => {
            set_mode(modes, 3, ArgumentMode::Range);
            true
        }
        "CORREL" | "PEARSON" | "COVAR" | "FTEST" | "INTERCEPT" | "RSQ" | "SLOPE" | "STEYX"
        | "TTEST" => {
            for mode in modes.iter_mut().take(2) {
                *mode = ArgumentMode::Range;
            }
            true
        }
        "FORECAST" => {
            for mode in modes.iter_mut().skip(1).take(2) {
                *mode = ArgumentMode::Range;
            }
            true
        }
        "SUMX2MY2" | "SUMX2PY2" | "SUMXMY2" | "XIRR" => {
            for mode in modes.iter_mut().take(2) {
                *mode = ArgumentMode::Range;
            }
            true
        }
        "XNPV" => {
            for mode in modes.iter_mut().skip(1).take(2) {
                *mode = ArgumentMode::Range;
            }
            true
        }
        "FVSCHEDULE" => {
            set_mode(modes, 1, ArgumentMode::Range);
            true
        }
        "FOR.CELL" => {
            set_mode(modes, 1, ArgumentMode::Range);
            true
        }
        "NETWORKDAYS" | "WORKDAY" => {
            set_mode(modes, 2, ArgumentMode::Range);
            true
        }
        "NPV" => {
            for mode in modes.iter_mut().skip(1) {
                *mode = ArgumentMode::Range;
            }
            true
        }
        "SUBTOTAL" => {
            for mode in modes.iter_mut().skip(1) {
                *mode = ArgumentMode::Range;
            }
            true
        }
        "IRR" | "MIRR" => {
            set_mode(modes, 0, ArgumentMode::Range);
            true
        }
        "TREND" | "GROWTH" => {
            for mode in modes.iter_mut().take(3) {
                *mode = ArgumentMode::Range;
            }
            true
        }
        "LINEST" | "LOGEST" => {
            for mode in modes.iter_mut().take(2) {
                *mode = ArgumentMode::Range;
            }
            true
        }
        _ => false,
    }
}

fn apply_formula_argument_modes(name: &str, modes: &mut [ArgumentMode]) -> bool {
    match name {
        "FORMULA" | "FORMULA.FILL" | "FORMULA.ARRAY" => {
            set_mode(modes, 0, ArgumentMode::FormulaText);
            for mode in modes.iter_mut().skip(1) {
                *mode = ArgumentMode::Reference;
            }
            true
        }
        "SET.VALUE" => {
            set_mode(modes, 0, ArgumentMode::Reference);
            set_mode(modes, 1, ArgumentMode::FormulaText);
            true
        }
        "GOTO" | "RUN" | "ACTIVATE" | "ACTIVATE.NEXT" => {
            set_mode(modes, 0, ArgumentMode::Reference);
            true
        }
        "SELECT" => {
            modes.fill(ArgumentMode::ReferenceOrValue);
            true
        }
        _ => false,
    }
}

fn apply_side_effect_argument_modes(name: &str, modes: &mut [ArgumentMode]) -> bool {
    match name {
        "CALL" | "REGISTER" | "REGISTER.ID" | "EXEC" | "ALERT" | "MESSAGE" | "OPEN" | "SAVE.AS"
        | "SEND.KEYS" => {
            modes.fill(ArgumentMode::SideEffectArgument);
            true
        }
        _ => false,
    }
}

fn set_mode(modes: &mut [ArgumentMode], index: usize, mode: ArgumentMode) {
    if let Some(target) = modes.get_mut(index) {
        *target = mode;
    }
}
