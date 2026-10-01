use crate::function_aliases::localized_function_alias;
use crate::semantics_lightweight;
pub use crate::semantics_model::{FunctionNameResolution, FunctionSignature, FunctionSpec};
use crate::semantics_specs::FUNCTION_SPECS;

pub fn function_spec(name: &str) -> Option<FunctionSpec> {
    let canonical = resolve_function_name(name);
    FUNCTION_SPECS
        .iter()
        .copied()
        .find(|spec| spec.name == canonical.as_str())
        .or_else(|| semantics_lightweight::lightweight_command_spec(canonical.as_str()))
}

pub fn canonical_function_name(name: &str) -> &str {
    match name {
        "CONCAT" | "_XLFN.CONCAT" => "CONCATENATE",
        "CEILING" | "_XLFN.CEILING.PRECISE" => "CEILING.PRECISE",
        "_XLFN.AVERAGEIF" => "AVERAGEIF",
        "_XLFN.AVERAGEIFS" => "AVERAGEIFS",
        "_XLFN.COUNTIFS" => "COUNTIFS",
        "_XLFN.IFERROR" => "IFERROR",
        "_XLFN.SHEET" => "SHEET",
        "_XLFN.SUMIFS" => "SUMIFS",
        "_XLFN.ARABIC" => "ARABIC",
        "_XLFN.UNICODE" => "UNICODE",
        "_XLFN.BAHTTEXT" => "BAHTTEXT",
        "_XLFN.DATESTRING" => "DATESTRING",
        "_XLFN.ISTHAIDIGIT" => "ISTHAIDIGIT",
        "_XLFN.NUMBERSTRING" => "NUMBERSTRING",
        "_XLFN.PHONETIC" => "PHONETIC",
        "_XLFN.ROUNDBAHTDOWN" => "ROUNDBAHTDOWN",
        "_XLFN.ROUNDBAHTUP" => "ROUNDBAHTUP",
        "_XLFN.THAIDAYOFWEEK" => "THAIDAYOFWEEK",
        "_XLFN.THAIDIGIT" => "THAIDIGIT",
        "_XLFN.THAIMONTHOFYEAR" => "THAIMONTHOFYEAR",
        "_XLFN.THAINUMSOUND" => "THAINUMSOUND",
        "_XLFN.THAINUMSTRING" => "THAINUMSTRING",
        "_XLFN.THAISTRINGLENGTH" => "THAISTRINGLENGTH",
        "_XLFN.THAIYEAR" => "THAIYEAR",
        "_XLFN.CUBEKPIMEMBER" => "CUBEKPIMEMBER",
        "_XLFN.CUBEMEMBER" => "CUBEMEMBER",
        "_XLFN.CUBEMEMBERPROPERTY" => "CUBEMEMBERPROPERTY",
        "_XLFN.CUBERANKEDMEMBER" => "CUBERANKEDMEMBER",
        "_XLFN.CUBESET" => "CUBESET",
        "_XLFN.CUBESETCOUNT" => "CUBESETCOUNT",
        "_XLFN.CUBEVALUE" => "CUBEVALUE",
        "_XLFN.RTD" => "RTD",
        other => other,
    }
}

pub fn resolve_function_name(name: &str) -> String {
    resolve_function_name_details(name).canonical().to_string()
}

pub fn resolve_function_name_details(name: &str) -> FunctionNameResolution {
    let upper = name.to_uppercase();
    let canonical = canonical_function_name(&upper);
    if canonical != upper {
        return FunctionNameResolution {
            canonical: canonical.to_string(),
            alias_languages: &[],
        };
    }
    if is_declared_function_spec_name(canonical) {
        return FunctionNameResolution {
            canonical: upper,
            alias_languages: &[],
        };
    }
    if let Some(localized) = localized_function_alias(canonical) {
        return FunctionNameResolution {
            canonical: canonical_function_name(localized.canonical).to_string(),
            alias_languages: localized.languages,
        };
    }
    FunctionNameResolution {
        canonical: upper,
        alias_languages: &[],
    }
}

pub fn all_function_specs() -> &'static [FunctionSpec] {
    FUNCTION_SPECS
}

pub fn is_lightweight_command_noop(name: &str) -> bool {
    semantics_lightweight::is_lightweight_command_noop(name)
}

fn is_declared_function_spec_name(name: &str) -> bool {
    FUNCTION_SPECS.iter().any(|spec| spec.name == name) || is_lightweight_command_noop(name)
}
