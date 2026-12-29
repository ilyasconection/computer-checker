use std::sync::OnceLock;

const LAJU: u32 = 44_100;

pub fn kiri_kanan() -> &'static [u8] {
    static WAV: OnceLock<Vec<u8>> = OnceLock::new();
    WAV.get_or_init(rakit)
}

fn rakit() -> Vec<u8> {
    let bagian = |detik: f32| (LAJU as f32 * detik) as usize;
    let (bunyi, diam) = (bagian(0.9), bagian(0.4));
    let mut data = Vec::new();
    for sisi in 0..2 {
        for n in 0..bunyi + diam {
            let t = n as f32 / LAJU as f32;
            let redam = (n.min(bunyi.saturating_sub(n)) as f32 / 2000.0).min(1.0);
            let nada = if sisi == 0 { 440.0 } else { 660.0 };
            let v = ((t * nada * std::f32::consts::TAU).sin() * redam * 9000.0) as i16;
            for s in 0..2 {
                data.extend((if s == sisi { v } else { 0 }).to_le_bytes());
            }
        }
    }
    let mut w = Vec::new();
    w.extend(b"RIFF");
    w.extend((36 + data.len() as u32).to_le_bytes());
    w.extend(b"WAVEfmt ");
    w.extend(16u32.to_le_bytes());
    w.extend(1u16.to_le_bytes());
    w.extend(2u16.to_le_bytes());
    w.extend(LAJU.to_le_bytes());
    w.extend((LAJU * 4).to_le_bytes());
    w.extend(4u16.to_le_bytes());
    w.extend(16u16.to_le_bytes());
    w.extend(b"data");
    w.extend((data.len() as u32).to_le_bytes());
    w.extend(data);
    w
}
