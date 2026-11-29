use fixed::types::extra::U8;
use fixed::{FixedI16, FixedU8};
use fixed_exp2::FixedPowF;

const OETF_LINEAR_THRESHOLD: FixedU8<U8> = match FixedU8::from_ascii(b"0.040") {
    Ok(val) => val,
    Err(_) => panic!("hardcoded threshold should be valid"),
};

const INVERSE_OETF_LINEAR_THRESHOLD: FixedU8<U8> = match FixedU8::from_ascii(b"0.0031308") {
    Ok(val) => val,
    Err(_) => panic!("hardcoded threshold should be valid"),
};

const INVERSE_OETF_LINEAR_MULTIPLIER: FixedI16<U8> = match FixedI16::from_ascii(b"12.92") {
    Ok(val) => val,
    Err(_) => panic!("hardcoded threshold should be valid"),
};

const INVERSE_OETF_GAMMA_MULTIPLIER: FixedI16<U8> = match FixedI16::from_ascii(b"1.055") {
    Ok(val) => val,
    Err(_) => panic!("hardcoded threshold should be valid"),
};

const OETF_GAMMA_OFFSET: FixedI16<U8> = match FixedI16::from_ascii(b"0.055") {
    Ok(val) => val,
    Err(_) => panic!("hardcoded threshold should be valid"),
};

/// Inverse opto-electronic transfer function (OETF)
/// maps linear light intensity to sRGB.
///
/// See: https://en.wikipedia.org/wiki/SRGB
pub fn intensity_to_srgb(intensity: FixedU8<U8>) -> FixedU8<U8> {
    let intensity16 = FixedI16::<U8>::from(intensity);
    if intensity <= INVERSE_OETF_LINEAR_THRESHOLD {
        FixedU8::from_bits((intensity16 * INVERSE_OETF_LINEAR_MULTIPLIER).to_bits() as u8)
    } else {
        let exponent: FixedI16<U8> = FixedI16::<U8>::from_bits(0x100)
            / FixedI16::from_ascii(b"2.4").expect("hardcoded threshold should be valid");
        FixedU8::from_bits(
            (INVERSE_OETF_GAMMA_MULTIPLIER * intensity16.powf(exponent) - OETF_GAMMA_OFFSET)
                .to_bits() as u8,
        )
    }
}

pub fn srgb_to_intensity(srgb: FixedU8<U8>) -> Fixed8<U8> {
    let srgb16 = FixedI16::<U8>::from(srgb);
    if srgb <= OETF_LINEAR_THRESHOLD {
        FixedU8::from_bits((srgb16 / INVERSE_OETF_LINEAR_MULTIPLIER).to_bits() as u8)
    } else {
        srgb
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
        let result = intensity_to_srgb(INVERSE_OETF_LINEAR_THRESHOLD);
        assert_eq!(result, 4);
    }
}
