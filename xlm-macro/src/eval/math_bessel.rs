use docu_core::excel::CellRef;

use crate::parser::Expr;

use super::result_utils::{excel_num_error, number_result};
use super::{EvalResult, Interpreter, binder};

impl Interpreter {
    pub(super) fn bessel_handler(
        &mut self,
        current: &CellRef,
        args: &[Expr],
        binding: &binder::FunctionBinding,
        interactive: bool,
        original_text: &str,
        kind: BesselKind,
    ) -> EvalResult {
        let x = match self.eval_bound_number_arg_or_error(
            current,
            args,
            binding,
            0,
            interactive,
            original_text,
        ) {
            Ok(value) => value,
            Err(result) => return result,
        };
        let n = match self.eval_bound_number_arg_or_error(
            current,
            args,
            binding,
            1,
            interactive,
            original_text,
        ) {
            Ok(value) => value,
            Err(result) => return result,
        };
        if n < 0.0 || !x.is_finite() || !n.is_finite() {
            return excel_num_error();
        }
        let n = n.trunc() as i32;
        let value = match kind {
            BesselKind::I => bessel_i_integer_order(x, n),
            BesselKind::J => bessel_j_integer_order(x, n),
            BesselKind::K => bessel_k_integer_order(x, n),
            BesselKind::Y => bessel_y_integer_order(x, n),
        };
        match value {
            Some(value) if value.is_finite() => number_result(value),
            _ => excel_num_error(),
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum BesselKind {
    I,
    J,
    K,
    Y,
}

// Excel documents BESSELI/BESSELJ as integer-order Bessel functions and
// truncates non-integer order arguments. The power-series forms are sufficient
// for the small and moderate arguments used by generated fixtures and observed
// macro formulas. BESSELK/BESSELY use standard polynomial/asymptotic
// approximations for order 0/1 plus recurrence for higher integer orders.
fn bessel_j_integer_order(x: f64, n: i32) -> Option<f64> {
    bessel_power_series(x, n, true)
}

fn bessel_i_integer_order(x: f64, n: i32) -> Option<f64> {
    bessel_power_series(x, n, false)
}

fn bessel_y_integer_order(x: f64, n: i32) -> Option<f64> {
    if x <= 0.0 || n < 0 {
        return None;
    }
    if n == 0 {
        return bessel_y0(x);
    }
    let mut previous = bessel_y0(x)?;
    let mut current = bessel_y1(x)?;
    if n == 1 {
        return Some(current);
    }
    for order in 1..n {
        let next = (2.0 * order as f64 / x) * current - previous;
        previous = current;
        current = next;
    }
    Some(current)
}

fn bessel_k_integer_order(x: f64, n: i32) -> Option<f64> {
    if x <= 0.0 || n < 0 {
        return None;
    }
    if n == 0 {
        return bessel_k0(x);
    }
    let mut previous = bessel_k0(x)?;
    let mut current = bessel_k1(x)?;
    if n == 1 {
        return Some(current);
    }
    for order in 1..n {
        let next = previous + (2.0 * order as f64 / x) * current;
        previous = current;
        current = next;
    }
    Some(current)
}

fn bessel_power_series(x: f64, n: i32, alternating: bool) -> Option<f64> {
    if n < 0 {
        return None;
    }
    let sign = if x < 0.0 && n % 2 != 0 { -1.0 } else { 1.0 };
    let half_abs_x = x.abs() / 2.0;
    let mut term = half_abs_x.powi(n) / factorial_f64(n)?;
    let mut sum = term;
    let half_x_squared = half_abs_x * half_abs_x;
    for k in 1..=200 {
        term *= half_x_squared / ((k as f64) * ((n + k) as f64));
        if alternating && k % 2 != 0 {
            sum -= term;
        } else {
            sum += term;
        }
        if term.abs() <= sum.abs().max(1.0) * 1.0e-15 {
            return Some(sign * sum);
        }
    }
    Some(sign * sum)
}

fn factorial_f64(value: i32) -> Option<f64> {
    let mut total = 1.0;
    for item in 2..=value {
        total *= item as f64;
        if !total.is_finite() {
            return None;
        }
    }
    Some(total)
}

#[expect(
    clippy::approx_constant,
    reason = "retain the finite-precision approximation coefficients together; lint cleanup must not change numerical output"
)]
fn bessel_y0(x: f64) -> Option<f64> {
    if x <= 0.0 {
        return None;
    }
    if x < 8.0 {
        let y = x * x;
        let ans1 = -2_957_821_389.0
            + y * (7_062_834_065.0
                + y * (-512_359_803.6
                    + y * (10_879_881.29 + y * (-86_327.927_57 + y * 228.462_273_3))));
        let ans2 = 40_076_544_269.0
            + y * (745_249_964.8
                + y * (7_189_466.438 + y * (47_447.264_70 + y * (226.103_024_4 + y))));
        let j0 = bessel_j_integer_order(x, 0)?;
        Some(ans1 / ans2 + 0.636_619_772 * j0 * x.ln())
    } else {
        let z = 8.0 / x;
        let y = z * z;
        let xx = x - 0.785_398_164;
        let ans1 = 1.0
            + y * (-0.001_098_628_627
                + y * (0.000_027_345_104_07
                    + y * (-0.000_002_073_370_639 + y * 0.000_000_209_388_721_1)));
        let ans2 = -0.015_624_999_95
            + y * (0.000_143_048_876_5
                + y * (-0.000_006_911_147_651
                    + y * (0.000_000_762_109_516_1 - y * 0.000_000_093_494_515_2)));
        Some((0.636_619_772 / x).sqrt() * (xx.sin() * ans1 + z * xx.cos() * ans2))
    }
}

#[expect(
    clippy::approx_constant,
    reason = "retain the finite-precision approximation coefficients together; lint cleanup must not change numerical output"
)]
fn bessel_y1(x: f64) -> Option<f64> {
    if x <= 0.0 {
        return None;
    }
    if x < 8.0 {
        let y = x * x;
        let ans1 = x
            * (-49_006_049_430_000.0
                + y * (12_752_743_900_000.0
                    + y * (-515_343_813_900.0
                        + y * (7_349_264_551.0 + y * (-42_379_227.26 + y * 8_511.937_935)))));
        let ans2 = 249_958_057_000_000.0
            + y * (4_244_419_664_000.0
                + y * (37_336_503_670.0
                    + y * (224_590_400.2 + y * (1_020_426.050 + y * (354.963_288_5 + y)))));
        let j1 = bessel_j_integer_order(x, 1)?;
        Some(ans1 / ans2 + 0.636_619_772 * (j1 * x.ln() - 1.0 / x))
    } else {
        let z = 8.0 / x;
        let y = z * z;
        let xx = x - 2.356_194_491;
        let ans1 = 1.0
            + y * (0.001_831_05
                + y * (-0.000_035_163_964_96
                    + y * (0.000_002_457_520_174 - y * 0.000_000_240_337_019)));
        let ans2 = 0.046_874_999_95
            + y * (-0.000_200_269_087_3
                + y * (0.000_008_449_199_096
                    + y * (-0.000_000_882_289_87 + y * 0.000_000_105_787_412)));
        Some((0.636_619_772 / x).sqrt() * (xx.sin() * ans1 + z * xx.cos() * ans2))
    }
}

#[expect(
    clippy::approx_constant,
    reason = "retain the finite-precision approximation coefficients together; lint cleanup must not change numerical output"
)]
fn bessel_k0(x: f64) -> Option<f64> {
    if x <= 0.0 {
        return None;
    }
    if x <= 2.0 {
        let y = x * x / 4.0;
        let i0 = bessel_i_integer_order(x, 0)?;
        Some(
            -(x / 2.0).ln() * i0
                + (-0.577_215_66
                    + y * (0.422_784_20
                        + y * (0.230_697_56
                            + y * (0.034_885_90
                                + y * (0.002_626_98 + y * (0.000_107_50 + y * 0.000_007_40)))))),
        )
    } else {
        let y = 2.0 / x;
        Some(
            (-x).exp() / x.sqrt()
                * (1.253_314_14
                    + y * (-0.078_323_58
                        + y * (0.021_895_68
                            + y * (-0.010_624_46
                                + y * (0.005_878_72 + y * (-0.002_515_40 + y * 0.000_532_08)))))),
        )
    }
}

fn bessel_k1(x: f64) -> Option<f64> {
    if x <= 0.0 {
        return None;
    }
    if x <= 2.0 {
        let y = x * x / 4.0;
        let i1 = bessel_i_integer_order(x, 1)?;
        Some(
            (x / 2.0).ln() * i1
                + (1.0 / x)
                    * (1.0
                        + y * (0.154_431_44
                            + y * (-0.672_785_79
                                + y * (-0.181_568_97
                                    + y * (-0.019_194_02
                                        + y * (-0.001_104_04 - y * 0.000_046_86)))))),
        )
    } else {
        let y = 2.0 / x;
        Some(
            (-x).exp() / x.sqrt()
                * (1.253_314_14
                    + y * (0.234_986_19
                        + y * (-0.036_556_20
                            + y * (0.015_042_68
                                + y * (-0.007_803_53 + y * (0.003_256_14 - y * 0.000_682_45)))))),
        )
    }
}
