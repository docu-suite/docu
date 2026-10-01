use docu_core::excel::CellRef;

use crate::parser::Expr;

use super::result_utils::{excel_na_error, number_result, partial_text_result};
use super::{EvalResult, Interpreter, binder};

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum ConvertCategory {
    Area,
    Energy,
    Force,
    Information,
    Length,
    Mass,
    Magnetism,
    Power,
    Pressure,
    Speed,
    Temperature,
    Time,
    Volume,
}

#[derive(Clone, Copy, Debug)]
struct ConvertUnit {
    category: ConvertCategory,
    factor: f64,
    metric_prefixes: bool,
}

impl Interpreter {
    // Excel documents CONVERT(number, from_unit, to_unit) and returns #N/A for
    // unknown or incompatible units:
    // https://support.microsoft.com/en-us/office/convert-function-d785bef1-808e-4aac-bdcd-666c810f9af2
    pub(super) fn convert_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
    ) -> EvalResult {
        let number = match self.eval_bound_finite_number_arg_or_error(
            current,
            args,
            binding,
            0,
            interactive,
            original_text,
        ) {
            Ok(number) => number,
            Err(result) => return result,
        };
        let Some(from_unit) = self.eval_bound_text_arg(current, args, binding, 1, interactive)
        else {
            return partial_text_result(original_text);
        };
        let Some(to_unit) = self.eval_bound_text_arg(current, args, binding, 2, interactive) else {
            return partial_text_result(original_text);
        };
        match convert_value(number, &from_unit, &to_unit) {
            Some(value) if value.is_finite() => number_result(value),
            _ => excel_na_error(),
        }
    }
}

fn convert_value(number: f64, from_unit: &str, to_unit: &str) -> Option<f64> {
    let from = lookup_convert_unit(from_unit)?;
    let to = lookup_convert_unit(to_unit)?;
    if from.category != to.category {
        return None;
    }
    if from.category == ConvertCategory::Temperature {
        return convert_temperature(number, from_unit, to_unit);
    }
    Some(number * from.factor / to.factor)
}

fn lookup_convert_unit(unit: &str) -> Option<ConvertUnit> {
    if let Some(unit) = exact_convert_unit(unit) {
        return Some(unit);
    }
    for (prefix, multiplier) in METRIC_PREFIXES {
        let Some(base) = unit.strip_prefix(prefix) else {
            continue;
        };
        if base.is_empty() {
            continue;
        }
        let Some(base_unit) = exact_convert_unit(base) else {
            continue;
        };
        if base_unit.metric_prefixes {
            return Some(ConvertUnit {
                category: base_unit.category,
                factor: base_unit.factor * multiplier,
                metric_prefixes: true,
            });
        }
    }
    None
}

fn exact_convert_unit(unit: &str) -> Option<ConvertUnit> {
    let (category, factor, metric_prefixes) = match unit {
        "C" | "F" | "K" | "Rank" | "Reau" => (ConvertCategory::Temperature, 1.0, false),
        "g" => (ConvertCategory::Mass, 1.0, true),
        "sg" => (ConvertCategory::Mass, 14_593.902_94, false),
        "lbm" => (ConvertCategory::Mass, 453.592_37, false),
        "u" => (ConvertCategory::Mass, 1.660_539_066_6e-24, false),
        "ozm" => (ConvertCategory::Mass, 28.349_523_125, false),
        "m" => (ConvertCategory::Length, 1.0, true),
        "mi" => (ConvertCategory::Length, 1_609.344, false),
        "Nmi" => (ConvertCategory::Length, 1_852.0, false),
        "in" => (ConvertCategory::Length, 0.0254, false),
        "ft" => (ConvertCategory::Length, 0.3048, false),
        "yd" => (ConvertCategory::Length, 0.9144, false),
        "ang" => (ConvertCategory::Length, 1.0e-10, false),
        "Pica" => (ConvertCategory::Length, 0.000_352_777_777_777_777_76, false),
        "yr" => (ConvertCategory::Time, 31_557_600.0, false),
        "day" => (ConvertCategory::Time, 86_400.0, false),
        "hr" => (ConvertCategory::Time, 3_600.0, false),
        "mn" => (ConvertCategory::Time, 60.0, false),
        "sec" => (ConvertCategory::Time, 1.0, true),
        "Pa" => (ConvertCategory::Pressure, 1.0, true),
        "atm" => (ConvertCategory::Pressure, 101_325.0, false),
        "mmHg" => (ConvertCategory::Pressure, 133.322_387_415, false),
        "Torr" => (ConvertCategory::Pressure, 133.322_368, false),
        "psi" => (ConvertCategory::Pressure, 6_894.757_293_168_361, false),
        "N" => (ConvertCategory::Force, 1.0, true),
        "dyn" => (ConvertCategory::Force, 1.0e-5, false),
        "lbf" => (ConvertCategory::Force, 4.448_221_615_260_5, false),
        "pond" => (ConvertCategory::Force, 0.009_806_65, false),
        "J" => (ConvertCategory::Energy, 1.0, true),
        "e" => (ConvertCategory::Energy, 1.0e-7, false),
        "c" | "cal" => (ConvertCategory::Energy, 4.184, false),
        "eV" => (ConvertCategory::Energy, 1.602_176_634e-19, true),
        "HPh" => (ConvertCategory::Energy, 2_684_519.536_885_6, false),
        "Wh" => (ConvertCategory::Energy, 3_600.0, true),
        "flb" => (ConvertCategory::Energy, 1.355_817_948_331_400_4, false),
        "BTU" => (ConvertCategory::Energy, 1_055.055_852_62, false),
        "W" => (ConvertCategory::Power, 1.0, true),
        "HP" => (ConvertCategory::Power, 745.699_871_582_270_2, false),
        "PS" => (ConvertCategory::Power, 735.498_75, false),
        "T" => (ConvertCategory::Magnetism, 1.0, true),
        "ga" => (ConvertCategory::Magnetism, 1.0e-4, false),
        "tsp" => (ConvertCategory::Volume, 0.000_004_928_921_593_75, false),
        "tbs" => (ConvertCategory::Volume, 0.000_014_786_764_781_25, false),
        "oz" => (ConvertCategory::Volume, 0.000_029_573_529_562_5, false),
        "cup" => (ConvertCategory::Volume, 0.000_236_588_236_5, false),
        "pt" => (ConvertCategory::Volume, 0.000_473_176_473, false),
        "qt" => (ConvertCategory::Volume, 0.000_946_352_946, false),
        "gal" => (ConvertCategory::Volume, 0.003_785_411_784, false),
        "l" | "L" | "lt" => (ConvertCategory::Volume, 0.001, true),
        "m2" => (ConvertCategory::Area, 1.0, true),
        "in2" => (ConvertCategory::Area, 0.000_645_16, false),
        "ft2" => (ConvertCategory::Area, 0.092_903_04, false),
        "yd2" => (ConvertCategory::Area, 0.836_127_36, false),
        "mi2" => (ConvertCategory::Area, 2_589_988.110_336, false),
        "acre" => (ConvertCategory::Area, 4_046.856_422_4, false),
        "ar" => (ConvertCategory::Area, 100.0, false),
        "ha" => (ConvertCategory::Area, 10_000.0, false),
        "bit" => (ConvertCategory::Information, 1.0, true),
        "byte" => (ConvertCategory::Information, 8.0, true),
        "m/s" => (ConvertCategory::Speed, 1.0, false),
        "m/hr" => (ConvertCategory::Speed, 1.0 / 3_600.0, false),
        "mph" => (ConvertCategory::Speed, 0.447_04, false),
        "kn" => (ConvertCategory::Speed, 0.514_444_444_444_444_5, false),
        _ => return None,
    };
    Some(ConvertUnit {
        category,
        factor,
        metric_prefixes,
    })
}

fn convert_temperature(number: f64, from_unit: &str, to_unit: &str) -> Option<f64> {
    let celsius = match from_unit {
        "C" => number,
        "F" => (number - 32.0) * 5.0 / 9.0,
        "K" => number - 273.15,
        "Rank" => (number - 491.67) * 5.0 / 9.0,
        "Reau" => number * 1.25,
        _ => return None,
    };
    match to_unit {
        "C" => Some(celsius),
        "F" => Some(celsius * 9.0 / 5.0 + 32.0),
        "K" => Some(celsius + 273.15),
        "Rank" => Some((celsius + 273.15) * 9.0 / 5.0),
        "Reau" => Some(celsius * 0.8),
        _ => None,
    }
}

const METRIC_PREFIXES: &[(&str, f64)] = &[
    ("da", 1.0e1),
    ("Y", 1.0e24),
    ("Z", 1.0e21),
    ("E", 1.0e18),
    ("P", 1.0e15),
    ("T", 1.0e12),
    ("G", 1.0e9),
    ("M", 1.0e6),
    ("k", 1.0e3),
    ("h", 1.0e2),
    ("d", 1.0e-1),
    ("c", 1.0e-2),
    ("m", 1.0e-3),
    ("u", 1.0e-6),
    ("n", 1.0e-9),
    ("p", 1.0e-12),
    ("f", 1.0e-15),
    ("a", 1.0e-18),
    ("z", 1.0e-21),
    ("y", 1.0e-24),
];
