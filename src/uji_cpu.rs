use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::bahasa::Galat;
use crate::data::HasilCpu;
use crate::sys;

const BENIH: usize = 8;
const LEBAR: usize = 64;
const PUTARAN: usize = 40_000;

#[inline(always)]
fn hitung(benih: u64) -> u64 {
    let mut x = [0f64; LEBAR];
    let mut y = [0u64; LEBAR];
    for i in 0..LEBAR {
        x[i] = 0.1 + (benih as f64 * 0.01 + i as f64) / (LEBAR as f64 * 1.3);
        y[i] = benih.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ i as u64;
    }
    for _ in 0..PUTARAN {
        for i in 0..LEBAR {
            let k = 3.9 * x[i];
            x[i] = (-k).mul_add(x[i], k);
        }
        for i in 0..LEBAR {
            let mut n = y[i];
            n ^= n << 13;
            n ^= n >> 7;
            n ^= n << 17;
            y[i] = n;
        }
    }
    let mut h = 0u64;
    for i in 0..LEBAR {
        h = h.rotate_left(7) ^ x[i].to_bits() ^ y[i];
    }
    h
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
fn hitung_avx(benih: u64) -> u64 {
    hitung(benih)
}

pub fn kerja(benih: u64) -> u64 {
    #[cfg(target_arch = "x86_64")]
    if is_x86_feature_detected!("avx2") && is_x86_feature_detected!("fma") {
        return unsafe { hitung_avx(benih) };
    }
    hitung(benih)
}

pub fn penurunan(laju: &[f64]) -> f32 {
    if laju.len() < 8 {
        return 0.0;
    }
    let rata = |s: &[f64]| s.iter().sum::<f64>() / s.len() as f64;
    let awal = laju[..laju.len().div_ceil(3).max(4)]
        .windows(3)
        .map(rata)
        .fold(0.0, f64::max);
    let akhir = rata(&laju[laju.len() - (laju.len() / 5).max(3)..]);
    if awal <= 0.0 {
        return 0.0;
    }
    ((1.0 - akhir / awal) * 100.0).max(0.0) as f32
}

pub fn jalankan(lama: Duration, berhenti: &AtomicBool) -> Result<HasilCpu, Galat> {
    let acuan: Vec<u64> = (0..BENIH as u64).map(kerja).collect();
    if acuan != (0..BENIH as u64).map(kerja).collect::<Vec<_>>() {
        return Ok(HasilCpu {
            galat: 1,
            ..Default::default()
        });
    }
    let utas = std::thread::available_parallelism().map_or(4, |n| n.get());
    let (jumlah, galat, usai) = (AtomicU64::new(0), AtomicU64::new(0), AtomicBool::new(false));
    let mulai = Instant::now();
    let mut laju = Vec::new();
    std::thread::scope(|s| {
        for t in 0..utas {
            let (acuan, jumlah, galat, usai) = (&acuan, &jumlah, &galat, &usai);
            s.spawn(move || {
                sys::utas_rendah();
                let mut i = t;
                while !usai.load(Ordering::Relaxed) {
                    let b = i % BENIH;
                    if kerja(std::hint::black_box(b as u64)) != acuan[b] {
                        galat.fetch_add(1, Ordering::Relaxed);
                    }
                    jumlah.fetch_add(1, Ordering::Relaxed);
                    i += 1;
                }
            });
        }
        let mut lalu = (Instant::now(), 0);
        while mulai.elapsed() < lama && !berhenti.load(Ordering::Relaxed) {
            std::thread::sleep(Duration::from_millis(100));
            let sela = lalu.0.elapsed();
            if sela >= Duration::from_secs(1) {
                let n = jumlah.load(Ordering::Relaxed);
                laju.push((n - lalu.1) as f64 / sela.as_secs_f64());
                lalu = (Instant::now(), n);
            }
        }
        usai.store(true, Ordering::Relaxed);
    });
    Ok(HasilCpu {
        detik: mulai.elapsed().as_secs(),
        galat: galat.into_inner(),
        turun_persen: penurunan(&laju),
    })
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn hitungan_tetap_dan_acak() {
        assert_eq!(kerja(3), kerja(3));
        assert_ne!(kerja(3), kerja(4));
    }

    #[test]
    fn hitung_penurunan() {
        let mut l = vec![100.0; 20];
        l.extend(vec![70.0; 40]);
        assert!((penurunan(&l) - 30.0).abs() < 0.1);
        assert_eq!(penurunan(&[1.0, 2.0]), 0.0);
        assert_eq!(penurunan(&[50.0; 30]), 0.0);
    }

    #[test]
    fn jalan_sebentar() {
        let h = jalankan(Duration::from_millis(400), &AtomicBool::new(false)).unwrap();
        assert_eq!(h.galat, 0);
    }
}
