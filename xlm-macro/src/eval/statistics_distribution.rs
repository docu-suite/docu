// Probability helpers use standard mathematical definitions for the legacy
// worksheet functions; public Excel 4 macro docs for these FTAB names are thin,
// so generated fixtures compare rounded behavior against real Excel.
pub(super) fn erf_approx(x: f64) -> f64 {
    let sign = if x < 0.0 { -1.0 } else { 1.0 };
    let x = x.abs();
    let t = 1.0 / (1.0 + 0.5 * x);
    let tau = t
        * (-x * x - 1.265_512_23
            + 1.000_023_68 * t
            + 0.374_091_96 * t.powi(2)
            + 0.096_784_18 * t.powi(3)
            - 0.186_288_06 * t.powi(4)
            + 0.278_868_07 * t.powi(5)
            - 1.135_203_98 * t.powi(6)
            + 1.488_515_87 * t.powi(7)
            - 0.822_152_23 * t.powi(8)
            + 0.170_872_77 * t.powi(9))
        .exp();
    sign * (1.0 - tau)
}

pub(super) fn erfc_approx(x: f64) -> f64 {
    1.0 - erf_approx(x)
}

pub(super) fn normal_pdf(z: f64) -> f64 {
    (-0.5 * z * z).exp() / (2.0 * std::f64::consts::PI).sqrt()
}

pub(super) fn normal_cdf(z: f64) -> f64 {
    0.5 * erfc_approx(-z / std::f64::consts::SQRT_2)
}

pub(super) fn inverse_normal_cdf(p: f64) -> f64 {
    const A: [f64; 6] = [
        -3.969_683_028_665_376e1,
        2.209_460_984_245_205e2,
        -2.759_285_104_469_687e2,
        1.383_577_518_672_69e2,
        -3.066_479_806_614_716e1,
        2.506_628_277_459_239,
    ];
    const B: [f64; 5] = [
        -5.447_609_879_822_406e1,
        1.615_858_368_580_409e2,
        -1.556_989_798_598_866e2,
        6.680_131_188_771_972e1,
        -1.328_068_155_288_572e1,
    ];
    const C: [f64; 6] = [
        -7.784_894_002_430_293e-3,
        -3.223_964_580_411_365e-1,
        -2.400_758_277_161_838,
        -2.549_732_539_343_734,
        4.374_664_141_464_968,
        2.938_163_982_698_783,
    ];
    const D: [f64; 4] = [
        7.784_695_709_041_462e-3,
        3.224_671_290_700_398e-1,
        2.445_134_137_142_996,
        3.754_408_661_907_416,
    ];
    const P_LOW: f64 = 0.02425;
    const P_HIGH: f64 = 1.0 - P_LOW;

    if p <= 0.0 {
        return f64::NEG_INFINITY;
    }
    if p >= 1.0 {
        return f64::INFINITY;
    }
    if p < P_LOW {
        let q = (-2.0 * p.ln()).sqrt();
        (((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    } else if p <= P_HIGH {
        let q = p - 0.5;
        let r = q * q;
        (((((A[0] * r + A[1]) * r + A[2]) * r + A[3]) * r + A[4]) * r + A[5]) * q
            / (((((B[0] * r + B[1]) * r + B[2]) * r + B[3]) * r + B[4]) * r + 1.0)
    } else {
        let q = (-2.0 * (1.0 - p).ln()).sqrt();
        -(((((C[0] * q + C[1]) * q + C[2]) * q + C[3]) * q + C[4]) * q + C[5])
            / ((((D[0] * q + D[1]) * q + D[2]) * q + D[3]) * q + 1.0)
    }
}

pub(super) fn ln_gamma(x: f64) -> f64 {
    const COEFFS: [f64; 9] = [
        0.999_999_999_999_809_9,
        676.520_368_121_885_1,
        -1_259.139_216_722_402_8,
        771.323_428_777_653_1,
        -176.615_029_162_140_6,
        12.507_343_278_686_905,
        -0.138_571_095_265_720_12,
        9.984_369_578_019_572e-6,
        1.505_632_735_149_311_6e-7,
    ];
    if x < 0.5 {
        return std::f64::consts::PI.ln()
            - (std::f64::consts::PI * x).sin().ln()
            - ln_gamma(1.0 - x);
    }
    let z = x - 1.0;
    let mut a = COEFFS[0];
    for (index, coeff) in COEFFS.iter().enumerate().skip(1) {
        a += coeff / (z + index as f64);
    }
    let t = z + 7.5;
    0.5 * (2.0 * std::f64::consts::PI).ln() + (z + 0.5) * t.ln() - t + a.ln()
}

pub(super) fn regularized_gamma_p(alpha: f64, x: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x < alpha + 1.0 {
        let mut sum = 1.0 / alpha;
        let mut delta = sum;
        let mut ap = alpha;
        for _ in 0..100 {
            ap += 1.0;
            delta *= x / ap;
            sum += delta;
            if delta.abs() < sum.abs() * 1e-14 {
                break;
            }
        }
        (sum * (-x + alpha * x.ln() - ln_gamma(alpha)).exp()).clamp(0.0, 1.0)
    } else {
        (1.0 - regularized_gamma_q_contfrac(alpha, x)).clamp(0.0, 1.0)
    }
}

fn regularized_gamma_q_contfrac(alpha: f64, x: f64) -> f64 {
    const FPMIN: f64 = 1e-300;
    let mut b = x + 1.0 - alpha;
    let mut c = 1.0 / FPMIN;
    let mut d = 1.0 / b.max(FPMIN);
    let mut h = d;
    for i in 1..=100 {
        let i = i as f64;
        let an = -i * (i - alpha);
        b += 2.0;
        d = an * d + b;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = b + an / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let delta = d * c;
        h *= delta;
        if (delta - 1.0).abs() < 1e-14 {
            break;
        }
    }
    ((-x + alpha * x.ln() - ln_gamma(alpha)).exp() * h).clamp(0.0, 1.0)
}

pub(super) fn inverse_regularized_gamma_p(probability: f64, alpha: f64) -> f64 {
    if probability <= 0.0 {
        return 0.0;
    }
    if probability >= 1.0 {
        return f64::INFINITY;
    }
    let mut low = 0.0;
    let mut high = alpha.max(1.0);
    while regularized_gamma_p(alpha, high) < probability && high.is_finite() {
        high *= 2.0;
    }
    for _ in 0..100 {
        let mid = (low + high) / 2.0;
        if regularized_gamma_p(alpha, mid) < probability {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low + high) / 2.0
}

pub(super) fn regularized_beta(x: f64, alpha: f64, beta: f64) -> f64 {
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let ln_beta = ln_gamma(alpha) + ln_gamma(beta) - ln_gamma(alpha + beta);
    let front = (alpha * x.ln() + beta * (1.0 - x).ln() - ln_beta).exp();
    let value = if x < (alpha + 1.0) / (alpha + beta + 2.0) {
        front * beta_continued_fraction(alpha, beta, x) / alpha
    } else {
        1.0 - front * beta_continued_fraction(beta, alpha, 1.0 - x) / beta
    };
    value.clamp(0.0, 1.0)
}

fn beta_continued_fraction(alpha: f64, beta: f64, x: f64) -> f64 {
    const FPMIN: f64 = 1e-300;
    let qab = alpha + beta;
    let qap = alpha + 1.0;
    let qam = alpha - 1.0;
    let mut c = 1.0;
    let mut d = 1.0 - qab * x / qap;
    if d.abs() < FPMIN {
        d = FPMIN;
    }
    d = 1.0 / d;
    let mut h = d;
    for m in 1..=100 {
        let m = m as f64;
        let m2 = 2.0 * m;
        let mut aa = m * (beta - m) * x / ((qam + m2) * (alpha + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        h *= d * c;

        aa = -(alpha + m) * (qab + m) * x / ((alpha + m2) * (qap + m2));
        d = 1.0 + aa * d;
        if d.abs() < FPMIN {
            d = FPMIN;
        }
        c = 1.0 + aa / c;
        if c.abs() < FPMIN {
            c = FPMIN;
        }
        d = 1.0 / d;
        let delta = d * c;
        h *= delta;
        if (delta - 1.0).abs() < 1e-14 {
            break;
        }
    }
    h
}

pub(super) fn inverse_regularized_beta(probability: f64, alpha: f64, beta: f64) -> f64 {
    if probability <= 0.0 {
        return 0.0;
    }
    if probability >= 1.0 {
        return 1.0;
    }
    let mut low = 0.0;
    let mut high = 1.0;
    for _ in 0..100 {
        let mid = (low + high) / 2.0;
        if regularized_beta(mid, alpha, beta) < probability {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low + high) / 2.0
}

pub(super) fn f_distribution_right_tail(x: f64, deg1: f64, deg2: f64) -> f64 {
    if x <= 0.0 {
        return 1.0;
    }
    let scaled = deg2 / (deg2 + deg1 * x);
    regularized_beta(scaled, deg2 / 2.0, deg1 / 2.0)
}

pub(super) fn inverse_f_distribution_right_tail(probability: f64, deg1: f64, deg2: f64) -> f64 {
    if probability >= 1.0 {
        return 0.0;
    }
    let mut low = 0.0;
    let mut high = 1.0;
    while f_distribution_right_tail(high, deg1, deg2) > probability && high.is_finite() {
        high *= 2.0;
    }
    for _ in 0..100 {
        let mid = (low + high) / 2.0;
        if f_distribution_right_tail(mid, deg1, deg2) > probability {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low + high) / 2.0
}

pub(super) fn student_t_two_tail(x: f64, degrees: f64) -> f64 {
    let scaled = degrees / (degrees + x * x);
    regularized_beta(scaled, degrees / 2.0, 0.5)
}

pub(super) fn inverse_student_t_two_tail(probability: f64, degrees: f64) -> f64 {
    if probability >= 1.0 {
        return 0.0;
    }
    let mut low = 0.0;
    let mut high = 1.0;
    while student_t_two_tail(high, degrees) > probability && high.is_finite() {
        high *= 2.0;
    }
    for _ in 0..100 {
        let mid = (low + high) / 2.0;
        if student_t_two_tail(mid, degrees) > probability {
            low = mid;
        } else {
            high = mid;
        }
    }
    (low + high) / 2.0
}

pub(super) fn binomial_probability(n: u64, k: u64, p: f64) -> f64 {
    if k > n {
        return 0.0;
    }
    if p == 0.0 {
        return if k == 0 { 1.0 } else { 0.0 };
    }
    if p == 1.0 {
        return if k == n { 1.0 } else { 0.0 };
    }
    (ln_gamma((n + 1) as f64) - ln_gamma((k + 1) as f64) - ln_gamma((n - k + 1) as f64)
        + k as f64 * p.ln()
        + (n - k) as f64 * (1.0 - p).ln())
    .exp()
}

pub(super) fn log_combination(n: u64, k: u64) -> f64 {
    if k > n {
        return f64::NEG_INFINITY;
    }
    ln_gamma((n + 1) as f64) - ln_gamma((k + 1) as f64) - ln_gamma((n - k + 1) as f64)
}

pub(super) fn sample_mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}
