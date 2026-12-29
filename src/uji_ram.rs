use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use crate::bahasa::Galat;
use crate::data::HasilRam;
use crate::sys;

const KATA: usize = 8 * 1024 * 1024;
pub const BLOK_MB: u64 = (KATA * 8 / 1024 / 1024) as u64;

#[inline(never)]
fn tulis(blok: &mut [u64], benih: u64) {
    for (i, k) in blok.iter_mut().enumerate() {
        *k = pola(i as u64, benih);
    }
}

#[inline(never)]
fn cocokkan(blok: &[u64], benih: u64) -> u64 {
    blok.iter()
        .enumerate()
        .map(|(i, k)| u64::from(*k != pola(i as u64, benih)))
        .sum()
}

#[inline(always)]
fn pola(i: u64, benih: u64) -> u64 {
    (i.wrapping_add(benih) ^ (i << 29)) ^ benih.rotate_left(17)
}

fn tiap_blok(
    blok: &[Mutex<Vec<u64>>],
    utas: usize,
    berhenti: &AtomicBool,
    kerja: impl Fn(usize, &mut Vec<u64>) + Sync,
) {
    let giliran = AtomicU64::new(0);
    std::thread::scope(|s| {
        for _ in 0..utas {
            s.spawn(|| {
                sys::utas_rendah();
                while !berhenti.load(Ordering::Relaxed) {
                    let n = giliran.fetch_add(1, Ordering::Relaxed) as usize;
                    let Some(b) = blok.get(n) else { break };
                    kerja(n, &mut b.lock().unwrap_or_else(|e| e.into_inner()));
                }
            });
        }
    });
}

pub fn target_mb(total: u64, bebas: u64) -> u64 {
    let sisa = (total / 10).clamp(1536, 4096);
    bebas.saturating_sub(sisa) / BLOK_MB * BLOK_MB
}

pub fn jalankan(mb: u64, lama: Duration, berhenti: &AtomicBool) -> Result<HasilRam, Galat> {
    if mb < BLOK_MB * 4 {
        return Err([
            "Too little free memory",
            "RAM yang kosong terlalu sedikit",
            "可用内存太少",
        ]
        .into());
    }
    let mulai = Instant::now();
    let mut blok = Vec::new();
    for _ in 0..mb / BLOK_MB {
        let mut v: Vec<u64> = Vec::new();
        if v.try_reserve_exact(KATA).is_err() {
            break;
        }
        v.resize(KATA, 0);
        blok.push(Mutex::new(v));
        if berhenti.load(Ordering::Relaxed) {
            break;
        }
    }
    let utas = std::thread::available_parallelism().map_or(4, |n| n.get().clamp(2, 12));
    let galat = AtomicU64::new(0);
    let mut putaran = 0u32;
    while !berhenti.load(Ordering::Relaxed) && (putaran == 0 || mulai.elapsed() < lama) {
        let dasar = (u64::from(putaran) + 1).wrapping_mul(0xA24B_AED4_963E_E407);
        for benih in [dasar, !dasar] {
            let b = |n: usize| benih ^ (n as u64) << 40;
            tiap_blok(&blok, utas, berhenti, |n, v| tulis(v, b(n)));
            tiap_blok(&blok, utas, berhenti, |n, v| {
                galat.fetch_add(cocokkan(v, b(n)), Ordering::Relaxed);
            });
        }
        putaran += 1;
    }
    Ok(HasilRam {
        detik: mulai.elapsed().as_secs(),
        galat: if berhenti.load(Ordering::Relaxed) {
            0
        } else {
            galat.into_inner()
        },
        mb: blok.len() as u64 * BLOK_MB,
        putaran,
    })
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn ram_sehat_nol_galat() {
        let h = jalankan(256, Duration::from_millis(50), &AtomicBool::new(false)).unwrap();
        assert_eq!((h.galat, h.mb), (0, 256));
        assert!(h.putaran >= 1);
    }

    #[test]
    fn satu_bit_berubah_ketahuan() {
        let mut v = vec![0u64; 4096];
        tulis(&mut v, 77);
        assert_eq!(cocokkan(&v, 77), 0);
        v[1234] ^= 1 << 40;
        assert_eq!(cocokkan(&v, 77), 1);
    }

    #[test]
    fn menyisakan_ruang() {
        assert_eq!(target_mb(32600, 27000), 23680);
        assert_eq!(target_mb(8000, 1000), 0);
    }
}
