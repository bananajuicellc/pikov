use fixed::types::extra::{U8, U11};
use fixed::{FixedI16, FixedU8};
use fixed_exp2::FixedPowF;

const OETF_LINEAR_THRESHOLD: FixedU8<U8> = match FixedU8::from_ascii(b"0.040") {
    Ok(val) => val,
    Err(_) => panic!("hardcoded threshold should be valid"),
};

const INVERSE_OETF_LINEAR_THRESHOLD: FixedI16<U11> = match FixedI16::from_ascii(b"0.0031308") {
    Ok(val) => val,
    Err(_) => panic!("hardcoded threshold should be valid"),
};

const INVERSE_OETF_LINEAR_MULTIPLIER: FixedI16<U11> = match FixedI16::from_ascii(b"12.92") {
    Ok(val) => val,
    Err(_) => panic!("hardcoded threshold should be valid"),
};

const OETF_GAMMA_MULTIPLIER: FixedI16<U11> = match FixedI16::from_ascii(b"1.055") {
    Ok(val) => val,
    Err(_) => panic!("hardcoded threshold should be valid"),
};

const OETF_GAMMA_OFFSET: FixedI16<U11> = match FixedI16::from_ascii(b"0.055") {
    Ok(val) => val,
    Err(_) => panic!("hardcoded threshold should be valid"),
};

/// Inverse opto-electronic transfer function (OETF)
/// maps linear light intensity to sRGB.
///
/// See: https://en.wikipedia.org/wiki/SRGB
pub fn intensity_to_srgb(intensity: FixedI16<U11>) -> FixedU8<U8> {
    if intensity <= INVERSE_OETF_LINEAR_THRESHOLD {
        FixedU8::from_bits((intensity * INVERSE_OETF_LINEAR_MULTIPLIER).to_bits() as u8)
    } else {
        let exponent: FixedI16<U11> = FixedI16::<U11>::from_bits(0x100)
            / FixedI16::from_ascii(b"2.4").expect("hardcoded threshold should be valid");
        FixedU8::from_bits(
            (OETF_GAMMA_MULTIPLIER * intensity.powf(exponent) - OETF_GAMMA_OFFSET).to_bits()
                as u8,
        )
    }
}

/// Opto-electronic transfer function (OETF)
/// maps sRGB to linear light intensity.
///
/// See: https://en.wikipedia.org/wiki/SRGB
pub fn srgb_to_intensity(srgb: FixedU8<U8>) -> FixedI16<U11> {
    let srgb16 = FixedI16::<U11>::from(srgb);
    if srgb <= OETF_LINEAR_THRESHOLD {
        srgb16 / INVERSE_OETF_LINEAR_MULTIPLIER
    } else {
        let exponent: FixedI16<U11> =
            FixedI16::<U11>::from_ascii(b"2.4").expect("hardcoded threshold should be valid");
        ((srgb16 + OETF_GAMMA_OFFSET) / OETF_GAMMA_MULTIPLIER).powf(exponent)
    }
}

#[cfg(test)]
mod tests {
  use super::*;

    #[test]
    fn round_trip() {
      for srgb_bits in 0u8..=255 {
        let srgb = FixedU8::<U8>::from_bits(srgb_bits);
        let intensity= srgb_to_intensity(srgb);
        println!("{}", intensity);
        let round_trip = intensity_to_srgb(intensity).to_bits();
        let distance = if round_trip > srgb_bits {
          round_trip - srgb_bits
        } else {
          srgb_bits - round_trip
        };
        assert!(distance <= 2, "for 0x{srgb_bits:x} expected round_trip to be close, but distance is {distance}");
      }
    }
}
