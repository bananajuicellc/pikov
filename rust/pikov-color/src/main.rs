use pikov_color::intensity_to_srgb;

fn main() {
    let mut srgbs = Vec::<u8>::new();

    for intensity_bits in 0u8..=31 {
        let intensity: f64 = intensity_bits as f64 / 32.0;
        let srgb = intensity_to_srgb(intensity);
        let srgb_bits = (srgb * 32.0).round() as u8;
        srgbs.push(srgb_bits);
    }
    println!("{srgbs:?}");
}
