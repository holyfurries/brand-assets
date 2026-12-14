use crate::Result;

pub const SAMPLE_RATE_HZ: u32 = 48_000;
pub const DURATION_MS: u32 = 1500;
const SAMPLE_COUNT: u32 = SAMPLE_RATE_HZ * DURATION_MS / 1000;

fn header() -> Vec<u8> {
    let size_bytes = SAMPLE_COUNT * 2;
    let mut bytes = Vec::with_capacity(44 + size_bytes as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + size_bytes).to_le_bytes());
    bytes.extend_from_slice(b"WAVEfmt ");
    bytes.extend_from_slice(&16_u32.to_le_bytes());
    bytes.extend_from_slice(&1_u16.to_le_bytes()); // Linear PCM.
    bytes.extend_from_slice(&1_u16.to_le_bytes()); // Mono.
    bytes.extend_from_slice(&SAMPLE_RATE_HZ.to_le_bytes());
    bytes.extend_from_slice(&(SAMPLE_RATE_HZ * 2).to_le_bytes());
    bytes.extend_from_slice(&2_u16.to_le_bytes());
    bytes.extend_from_slice(&16_u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&size_bytes.to_le_bytes());
    bytes
}

pub fn validate(bytes: &[u8]) -> Result<()> {
    // The shipped asset uses a canonical 44-byte PCM header, without metadata chunks.
    if bytes.len() != 44 + SAMPLE_COUNT as usize * 2 || !bytes.starts_with(&header()) {
        return Err("intro must be a 1.5-second, 48 kHz, mono PCM16 WAV".into());
    }
    let mut peak = 0_i32;
    for sample in bytes[44..].as_chunks::<2>().0 {
        peak = peak.max(i32::from(i16::from_le_bytes(*sample)).abs());
    }
    if !(1..i32::from(i16::MAX)).contains(&peak) {
        return Err("intro is silent or clipped".into());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shipped_intro_validates_and_corrupt_audio_is_rejected() {
        let shipped = include_bytes!("../../splash/intro.wav");
        validate(shipped).unwrap();
        assert!(validate(&shipped[..shipped.len() - 1]).is_err());
        let mut silent = shipped.to_vec();
        silent[44..].fill(0);
        assert!(validate(&silent).is_err());
    }
}
