//! The mod's own sound of hail as a file, to listen to it: `cargo run --release --example hail_sound -- hail.wav`.

use WeatherEvolved::hail_sound::{Maker, RATE};

fn main() -> std::io::Result<()> {
    let path = std::env::args().nth(1).unwrap_or("hail.wav".into());
    let mut samples = vec![0.0f32; RATE as usize * 2 * 15];
    let (most, end) = samples.split_at_mut(RATE as usize * 2 * 14);
    let mut maker = Maker::new(1);
    maker.fill(most, 1.0);
    maker.fill(end, 0.0);
    let data: Vec<u8> = samples.iter().flat_map(|s| ((s * 32767.0) as i16).to_le_bytes()).collect();
    let mut wav = Vec::new();
    wav.extend(b"RIFF");
    wav.extend((36 + data.len() as u32).to_le_bytes());
    wav.extend(b"WAVEfmt ");
    wav.extend(16u32.to_le_bytes());
    wav.extend([1u16, 2].iter().flat_map(|v| v.to_le_bytes()));
    wav.extend([RATE, RATE * 4].iter().flat_map(|v| v.to_le_bytes()));
    wav.extend([4u16, 16].iter().flat_map(|v| v.to_le_bytes()));
    wav.extend(b"data");
    wav.extend((data.len() as u32).to_le_bytes());
    wav.extend(data);
    std::fs::write(path, wav)
}
