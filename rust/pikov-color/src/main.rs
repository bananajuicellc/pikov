use pikov_color::{srgb_to_intensity, intensity_to_srgb};

fn main() {
    let x = b"\x22\x0f";

    for srgb_bits in 0u8..=31 {
        let srgb: f64 = srgb_bits as f64 / 32.0;
        let intensity = srgb_to_intensity(srgb);
        println!("{}", intensity);
        let round_trip = intensity_to_srgb(intensity);
        let round_trip_bits = (32.0f64 * round_trip).round() as u8;
        assert_eq!(srgb_bits, round_trip_bits);
    }
    println!("{x:?}");
}
