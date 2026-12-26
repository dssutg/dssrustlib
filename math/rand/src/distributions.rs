//! Probability distributions built on the core random generator.

use crate::normal::norm_float64;
use crate::rand::{float32_range, float64, float64_range, Random_Generator};

/// Uniform `f64` distribution alias for [`float64_range`].
pub fn float64_uniform(low: f64, high: f64, gen: &mut dyn Random_Generator) -> f64 {
    return float64_range(low, high, gen);
}

/// Uniform `f32` distribution alias for [`float32_range`].
pub fn float32_uniform(low: f32, high: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float32_range(low, high, gen);
}

/// Triangular distribution.
pub fn float64_triangular(
    lo: f64,
    hi: f64,
    mode: Option<f64>,
    gen: &mut dyn Random_Generator,
) -> f64 {
    if hi - lo == 0.0 {
        return lo;
    }
    let mut scale = 1.0f64;
    if (hi - lo).is_infinite() {
        scale = 0.5;
    }
    let mut lo = lo * scale;
    let mut hi = hi * scale;
    let mut u = float64(gen);
    let mut c: f64;
    match mode {
        Some(m) => {
            let raw = (m * scale - lo) / (hi - lo);
            if raw < 0.0 {
                c = 0.0;
            } else if raw > 1.0 {
                c = 1.0;
            } else {
                c = raw;
            }
        }
        None => {
            c = 0.5;
        }
    }
    if u > c {
        u = 1.0 - u;
        c = 1.0 - c;
        let t = lo;
        lo = hi;
        hi = t;
    }
    return (lo + (hi - lo) * (u * c).sqrt()) / scale;
}

/// Triangular distribution.
pub fn float32_triangular(
    lo: f32,
    hi: f32,
    mode: Option<f32>,
    gen: &mut dyn Random_Generator,
) -> f32 {
    if hi - lo == 0.0 {
        return lo;
    }
    let mode64: Option<f64>;
    match mode {
        Some(m) => {
            mode64 = Some(m as f64);
        }
        None => {
            mode64 = None;
        }
    }
    return float64_triangular(lo as f64, hi as f64, mode64, gen) as f32;
}

/// Normal/Gaussian distribution.
pub fn float64_normal(mean: f64, stddev: f64, gen: &mut dyn Random_Generator) -> f64 {
    return norm_float64(gen) * stddev + mean;
}

/// Normal/Gaussian distribution.
pub fn float32_normal(mean: f32, stddev: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_normal(mean as f64, stddev as f64, gen) as f32;
}

/// Log-normal distribution.
pub fn float64_log_normal(mean: f64, stddev: f64, gen: &mut dyn Random_Generator) -> f64 {
    return float64_normal(mean, stddev, gen).exp();
}

/// Log-normal distribution.
pub fn float32_log_normal(mean: f32, stddev: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_log_normal(mean as f64, stddev as f64, gen) as f32;
}

/// Exponential distribution with rate `lambda`.
pub fn float64_exponential(lambda: f64, gen: &mut dyn Random_Generator) -> f64 {
    return -(1.0 - float64(gen)).ln() / lambda;
}

/// Exponential distribution with rate `lambda`.
pub fn float32_exponential(lambda: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_exponential(lambda as f64, gen) as f32;
}

/// Gamma distribution (not the gamma function).
pub fn float64_gamma(alpha: f64, beta: f64, gen: &mut dyn Random_Generator) -> f64 {
    if !(alpha > 0.0 && beta > 0.0) || alpha.is_infinite() {
        panic!("float64_gamma: alpha must be finite, and alpha and beta must be > 0.0");
    }

    const LOG4: f64 = 1.3862943611198906188344642429163531361510002687205105082413600189;
    const SG_MAGIC_CONST: f64 = 2.5040773967762740733732583523868748412194809812852436493487;

    if alpha > 1.0 {
        let ainv = (2.0 * alpha - 1.0).sqrt();
        loop {
            let u1 = float64(gen);
            if !(1e-7 < u1 && u1 < 0.9999999) {
                continue;
            }
            let u2 = 1.0 - float64(gen);
            let v = (u1 / (1.0 - u1)).ln() / ainv;
            let e = v.exp();
            let x = alpha * e;
            let z = u1 * u1 * u2;
            let em: f64;
            if v.abs() < 1.0 / 32.0 {
                em = v
                    * v
                    * (1.0 / 2.0
                        + v * (1.0 / 6.0
                            + v * (1.0 / 24.0
                                + v * (1.0 / 120.0
                                    + v * (1.0 / 720.0
                                        + v * (1.0 / 5040.0
                                            + v * (1.0 / 40320.0
                                                + v * (1.0 / 362880.0
                                                    + v * (1.0 / 3628800.0)))))))));
            } else {
                em = e - 1.0 - v;
            }
            let t = ainv * v - LOG4 - alpha * em;
            if t + SG_MAGIC_CONST - 4.5 * z >= 0.0 || t >= z.ln() {
                return x * beta;
            }
        }
    } else if alpha == 1.0 {
        return -(1.0 - float64(gen)).ln() * beta;
    } else {
        let mut x: f64;
        loop {
            let u = float64(gen);
            let b = (std::f64::consts::E + alpha) / std::f64::consts::E;
            let p = b * u;
            if p <= 1.0 {
                x = p.powf(1.0 / alpha);
            } else {
                x = -((b - p) / alpha).ln();
            }
            let u1 = float64(gen);
            if p > 1.0 {
                if u1 <= x.powf(alpha - 1.0) {
                    break;
                }
            } else if u1 <= (-x).exp() {
                break;
            }
        }
        return x * beta;
    }
}

/// Gamma distribution (not the gamma function).
pub fn float32_gamma(alpha: f32, beta: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_gamma(alpha as f64, beta as f64, gen) as f32;
}

/// Beta distribution.
pub fn float64_beta(alpha: f64, beta: f64, gen: &mut dyn Random_Generator) -> f64 {
    if !(alpha > 0.0 && beta > 0.0) || alpha.is_infinite() || beta.is_infinite() {
        panic!("float64_beta: alpha and beta must be finite and > 0.0");
    }
    if alpha < 1.0 || beta < 1.0 {
        let ln_y: f64;
        let ln_z: f64;
        if alpha < 1.0 {
            let g = float64_gamma(alpha + 1.0, 1.0, gen);
            let u = 1.0 - float64(gen);
            ln_y = g.ln() + u.ln() / alpha;
        } else {
            ln_y = float64_gamma(alpha, 1.0, gen).ln();
        }
        if beta < 1.0 {
            let g = float64_gamma(beta + 1.0, 1.0, gen);
            let u = 1.0 - float64(gen);
            ln_z = g.ln() + u.ln() / beta;
        } else {
            ln_z = float64_gamma(beta, 1.0, gen).ln();
        }
        let d = ln_y - ln_z;
        if d >= 0.0 {
            let e = (-d).exp();
            return 1.0 - e / (1.0 + e);
        }
        let e = d.exp();
        return e / (1.0 + e);
    }
    let y = float64_gamma(alpha, 1.0, gen);
    if y != 0.0 {
        return y / (y + float64_gamma(beta, 1.0, gen));
    }
    return 0.0;
}

/// Beta distribution.
pub fn float32_beta(alpha: f32, beta: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_beta(alpha as f64, beta as f64, gen) as f32;
}

/// Pareto distribution with shape `alpha`.
pub fn float64_pareto(alpha: f64, gen: &mut dyn Random_Generator) -> f64 {
    return (1.0 - float64(gen)).powf(-1.0 / alpha);
}

/// Pareto distribution with shape `alpha`.
pub fn float32_pareto(alpha: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_pareto(alpha as f64, gen) as f32;
}

/// Weibull distribution with scale `alpha` and shape `beta`.
pub fn float64_weibull(alpha: f64, beta: f64, gen: &mut dyn Random_Generator) -> f64 {
    let u = 1.0 - float64(gen);
    return alpha * (-u.ln()).powf(1.0 / beta);
}

/// Weibull distribution with scale `alpha` and shape `beta`.
pub fn float32_weibull(alpha: f32, beta: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_weibull(alpha as f64, beta as f64, gen) as f32;
}

/// Circular von Mises distribution.
pub fn float64_von_mises(mean_angle: f64, kappa: f64, gen: &mut dyn Random_Generator) -> f64 {
    let mu = mean_angle;
    if !(kappa >= 0.0) {
        panic!("float64_von_mises: kappa must be >= 0.0");
    }
    if kappa <= 1e-6 {
        return std::f64::consts::TAU * float64(gen);
    }

    let s = 0.5 / kappa;
    let t = s + (1.0 + s * s).sqrt();
    let mut z: f64;
    loop {
        let u1 = float64(gen);
        z = (std::f64::consts::TAU * 0.5 * u1).cos();
        let d = z / (t + z);
        let u2 = float64(gen);
        if u2 < 1.0 - d * d || u2 <= (1.0 - d) * d.exp() {
            break;
        }
    }

    let q = 1.0 / t;
    let f = (q + z) / (1.0 + q * z);
    let u3 = float64(gen);
    let mut r: f64;
    if u3 > 0.5 {
        r = (mu + f.acos()) % std::f64::consts::TAU;
    } else {
        r = (mu - f.acos()) % std::f64::consts::TAU;
    }
    if r < 0.0 {
        r += std::f64::consts::TAU;
        if r >= std::f64::consts::TAU {
            r = 0.0;
        }
    }
    return r;
}

/// Circular von Mises distribution.
pub fn float32_von_mises(mean_angle: f32, kappa: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_von_mises(mean_angle as f64, kappa as f64, gen) as f32;
}

/// Cauchy-Lorentz distribution.
pub fn float64_cauchy_lorentz(x_0: f64, gamma: f64, gen: &mut dyn Random_Generator) -> f64 {
    assert!(gamma > 0.0);
    return (std::f64::consts::PI * (float64(gen) - 0.5)).tan() * gamma + x_0;
}

/// Cauchy-Lorentz distribution.
pub fn float32_cauchy_lorentz(x_0: f32, gamma: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_cauchy_lorentz(x_0 as f64, gamma as f64, gen) as f32;
}

/// Log Cauchy-Lorentz distribution.
pub fn float64_log_cauchy_lorentz(x_0: f64, gamma: f64, gen: &mut dyn Random_Generator) -> f64 {
    assert!(gamma > 0.0);
    return ((std::f64::consts::PI * (float64(gen) - 0.5)).tan() * gamma + x_0).exp();
}

/// Log Cauchy-Lorentz distribution.
pub fn float32_log_cauchy_lorentz(x_0: f32, gamma: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_log_cauchy_lorentz(x_0 as f64, gamma as f64, gen) as f32;
}

/// Laplace distribution.
pub fn float64_laplace(mean: f64, b: f64, gen: &mut dyn Random_Generator) -> f64 {
    assert!(b > 0.0);
    let mut u = float64(gen);
    while u == 0.0 {
        u = float64(gen);
    }
    let p = u - 0.5;
    let sign: f64;
    if p > 0.0 {
        sign = 1.0;
    } else if p < 0.0 {
        sign = -1.0;
    } else {
        sign = 0.0;
    }
    return -sign * (1.0 - 2.0 * p.abs()).ln() * b + mean;
}

/// Laplace distribution.
pub fn float32_laplace(mean: f32, b: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_laplace(mean as f64, b as f64, gen) as f32;
}

/// Gompertz distribution.
pub fn float64_gompertz(eta: f64, b: f64, gen: &mut dyn Random_Generator) -> f64 {
    if !(eta > 0.0 && b > 0.0) {
        panic!("float64_gompertz: eta and b must be > 0.0");
    }
    let p = float64(gen);
    return (-(-p).ln_1p() / eta).ln_1p() / b;
}

/// Gompertz distribution.
pub fn float32_gompertz(eta: f32, b: f32, gen: &mut dyn Random_Generator) -> f32 {
    return float64_gompertz(eta as f64, b as f64, gen) as f32;
}

/// A contextual structure for generating Zipf distributed variates.
pub struct Zipf<'a> {
    /// The generator used for draws.
    pub gen: &'a mut dyn Random_Generator,
    /// Maximum value.
    pub imax: f64,
    /// Shift parameter.
    pub v: f64,
    /// Exponent parameter.
    pub q: f64,
    /// Cached `s` parameter.
    pub s: f64,
    /// Cached `1 - q`.
    pub oneminus_Q: f64,
    /// Cached `1 / (1 - q)`.
    pub oneminus_Qinv: f64,
    /// Cached `h(imax + 0.5)`.
    pub hxm: f64,
    /// Cached `h(0.5) - v^-q - hxm`.
    pub hx0_minus_hxm: f64,
}

/// Create a Zipf variate generator.
pub fn zipf_create<'a>(
    s: f64,
    v: f64,
    imax: u64,
    gen: &'a mut dyn Random_Generator,
) -> (Zipf<'a>, bool) {
    if s <= 1.0 || v < 1.0 {
        return (
            Zipf {
                gen,
                imax: 0.0,
                v: 0.0,
                q: 0.0,
                s: 0.0,
                oneminus_Q: 0.0,
                oneminus_Qinv: 0.0,
                hxm: 0.0,
                hx0_minus_hxm: 0.0,
            },
            false,
        );
    }
    let mut z = Zipf {
        gen,
        imax: imax as f64,
        v,
        q: s,
        s: 0.0,
        oneminus_Q: 1.0 - s,
        oneminus_Qinv: 1.0 / (1.0 - s),
        hxm: 0.0,
        hx0_minus_hxm: 0.0,
    };
    z.hxm = zipf_h(&z, z.imax + 0.5);
    z.hx0_minus_hxm = zipf_h(&z, 0.5) - (z.v.ln() * (-z.q)).exp() - z.hxm;
    z.s = 1.0 - zipf_hinv(&z, zipf_h(&z, 1.5) - (-z.q * (z.v + 1.0).ln()).exp());
    if !(z.hx0_minus_hxm < 0.0) {
        return (z, false);
    }
    return (z, true);
}

/// The Zipf helper function `h(x)`.
pub fn zipf_h(z: &Zipf, x: f64) -> f64 {
    return (z.oneminus_Q * (z.v + x).ln()).exp() * z.oneminus_Qinv;
}

/// The Zipf helper function `h^-1(x)`.
pub fn zipf_hinv(z: &Zipf, x: f64) -> f64 {
    return (z.oneminus_Qinv * (z.oneminus_Q * x).ln()).exp() - z.v;
}

/// Draw a value from the Zipf distribution described by `z`.
pub fn zipf_uint64(z: &mut Zipf) -> u64 {
    let mut k: f64;
    loop {
        let r = float64(z.gen);
        let ur = r * z.hx0_minus_hxm + z.hxm;
        let x = zipf_hinv(z, ur);
        let raw = (x + 0.5).floor();
        if raw < 0.0 {
            k = 0.0;
        } else if raw > z.imax {
            k = z.imax;
        } else {
            k = raw;
        }
        if k - x <= z.s {
            break;
        }
        if ur >= zipf_h(z, k + 0.5) - (-(k + z.v).ln() * z.q).exp() {
            break;
        }
    }
    if k >= 18446744073709551616.0 {
        return u64::MAX;
    }
    return k as u64;
}
