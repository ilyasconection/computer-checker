use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use crate::bahasa::Galat;
use crate::data::HasilSsd;
use crate::sys::BerkasUji;

pub const BLOK: usize = 8 * 1024 * 1024;
const RATA: usize = 4096;

pub struct Rata {
    isi: Vec<u8>,
    geser: usize,
}

impl Rata {
    pub fn baru() -> Self {
        let isi = vec![0u8; BLOK + RATA];
        let geser = isi.as_ptr().align_offset(RATA);
        Self { isi, geser }
    }

    pub fn potong(&mut self) -> &mut [u8] {
        &mut self.isi[self.geser..self.geser + BLOK]
    }
}

fn isi(blok: &mut [u8], nomor: u64) {
    let mut n = nomor.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    for k in blok.as_chunks_mut::<8>().0 {
        n ^= n << 13;
        n ^= n >> 7;
        n ^= n << 17;
        *k = n.to_le_bytes();
    }
}

pub fn jalankan(bebas: u64, berhenti: &AtomicBool) -> Result<HasilSsd, Galat> {
    let byte = (bebas / 4).min(4 << 30);
    if byte < 256 << 20 {
        return Err([
            "Too little free space on the SSD",
            "Ruang kosong di SSD terlalu sedikit",
            "固态硬盘可用空间太少",
        ]
        .into());
    }
    let jumlah = byte / BLOK as u64;
    let mut berkas = BerkasUji::buat()?;
    let (mut asal, mut baca) = (Rata::baru(), Rata::baru());
    let batas = Duration::from_secs(45);
    let mut ditulis = 0;
    let mut waktu = Duration::ZERO;
    for n in 0..jumlah {
        isi(asal.potong(), n);
        let t = Instant::now();
        berkas.tulis(asal.potong())?;
        waktu += t.elapsed();
        ditulis += 1;
        if waktu > batas || berhenti.load(Ordering::Relaxed) {
            break;
        }
    }
    let mb = |n: u64| (n * BLOK as u64) as f64 / 1e6;
    let tulis_mbs = mb(ditulis) / waktu.as_secs_f64();
    berkas.awal()?;
    let (mut dibaca, mut galat) = (0, 0);
    waktu = Duration::ZERO;
    for n in 0..ditulis {
        let t = Instant::now();
        berkas.baca(baca.potong())?;
        waktu += t.elapsed();
        dibaca += 1;
        isi(asal.potong(), n);
        if asal.potong() != baca.potong() {
            galat += 1;
        }
        if waktu > batas || berhenti.load(Ordering::Relaxed) {
            break;
        }
    }
    Ok(HasilSsd {
        baca_mbs: mb(dibaca) / waktu.as_secs_f64(),
        tulis_mbs,
        galat,
        mb: ditulis * (BLOK as u64) >> 20,
    })
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn tulis_lalu_baca() {
        let h = jalankan(1 << 30, &AtomicBool::new(false)).unwrap();
        assert_eq!((h.galat, h.mb), (0, 256));
        assert!(h.baca_mbs > 0.0 && h.tulis_mbs > 0.0);
        assert!(jalankan(1 << 20, &AtomicBool::new(false)).is_err());
    }
}
