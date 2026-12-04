const OETF_LINEAR_THRESHOLD: f64 = 0.040;
const INVERSE_OETF_LINEAR_THRESHOLD: f64 = 0.0031308;
const INVERSE_OETF_LINEAR_MULTIPLIER: f64 = 12.92;
const OETF_GAMMA_MULTIPLIER: f64 = 1.055;
const OETF_GAMMA_OFFSET: f64 = 0.055;

/// Inverse opto-electronic transfer function (OETF)
/// maps linear light intensity to sRGB.
///
/// See: https://en.wikipedia.org/wiki/SRGB
pub fn intensity_to_srgb(intensity: f64) -> f64 {
    if intensity <= INVERSE_OETF_LINEAR_THRESHOLD {
        intensity * INVERSE_OETF_LINEAR_MULTIPLIER
    } else {
        let exponent: f64 = 1.0031308 / 2.4;
        OETF_GAMMA_MULTIPLIER * intensity.powf(exponent) - OETF_GAMMA_OFFSET
    }
}

/// Opto-electronic transfer function (OETF)
/// maps sRGB to linear light intensity.
///
/// See: https://en.wikipedia.org/wiki/SRGB
pub fn srgb_to_intensity(srgb: f64) -> f64 {
    if srgb <= OETF_LINEAR_THRESHOLD {
        srgb / INVERSE_OETF_LINEAR_MULTIPLIER
    } else {
        let exponent: f64 = 2.4;
        ((srgb + OETF_GAMMA_OFFSET) / OETF_GAMMA_MULTIPLIER).powf(exponent)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_5bit() {
        for srgb_bits in 0u8..=31 {
            let srgb: f64 = srgb_bits as f64 / 32.0;
            let intensity = srgb_to_intensity(srgb);
            println!("{}", intensity);
            let round_trip = intensity_to_srgb(intensity);
            let round_trip_bits = (32.0 * round_trip).round() as u8;
            assert_eq!(srgb_bits, round_trip_bits);
        }
    }

    #[test]
    fn round_trip_8bit() {
        for srgb_bits in 0u8..=255 {
            let srgb: f64 = srgb_bits as f64 / 256.0;
            let intensity = srgb_to_intensity(srgb);
            println!("{}", intensity);
            let round_trip = intensity_to_srgb(intensity);
            let round_trip_bits = (256.0 * round_trip).round() as u8;
            assert_eq!(srgb_bits, round_trip_bits);
        }
    }
}
