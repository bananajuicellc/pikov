/// Generate an intensity -> srgb map or an srgb -> intensity map.
///
/// TODO: add a srgb -> intensity that takes calibrated curve parameters and creates a 64-byte long
/// bytes string literal assuming that these will be loaded as 16-bit little endian fixedu16<u16>
/// values. Useful for performing linear operations such as alpha blending. Note: sorted so you
/// could do binary search and interpolation to map intensity back to srgb, but we also provide the
/// array below for applications that only need to map in one direction.
/// 
/// intensity -> srgb creates a 32-byte long bytes string literal mapping an intensity of (index / 32.0) to a 5-bit color channel.

use pikov_color::intensity_to_srgb;

fn main() {
    println!("\tlin\tsrgb");
    for intensity_bits in 0u8..=31 {
        let intensity: f64 = intensity_bits as f64 / 32.0;
        let srgb = intensity_to_srgb(intensity);
        let srgb_bits = (srgb * 32.0).round() as u8;
        println!("\t{intensity_bits}\t{srgb_bits}")
    }
}
