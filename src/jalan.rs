use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

use crate::bahasa::{Galat, t};
use crate::data::{HasilCpu, HasilUji, HasilVga, Info, Uji};
use crate::nvml::{Baca, Nvml};
use crate::uji_vga::Kartu;
use crate::{nilai, sys, uji_cpu, uji_ram, uji_ssd};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tahap {
    Baca,
    Ssd,
    Ram,
    Cpu,
    Vga,
    Penuh,
}

pub const TAHAP: [Tahap; 6] = [
    Tahap::Baca,
    Tahap::Ssd,
    Tahap::Ram,
    Tahap::Cpu,
    Tahap::Vga,
    Tahap::Penuh,
];

impl Tahap {
    pub fn nama(self) -> &'static str {
        match self {
            Self::Baca => t!(
                "Reading specs and history",
                "Membaca spesifikasi dan riwayat",
                "读取配置和历史记录"
            ),
            Self::Ssd => t!("SSD speed", "Kecepatan SSD", "固态硬盘速度"),
            Self::Ram => t!("Memory contents", "Isi RAM", "内存读写"),
            Self::Cpu => t!("Processor load", "Beban prosesor", "处理器负载"),
            Self::Vga => t!(
                "Graphics card and its memory",
                "Beban VGA dan memorinya",
                "显卡及显存负载"
            ),
            Self::Penuh => t!(
                "Everything at once (power supply)",
                "Semua sekaligus (kekuatan PSU)",
                "同时满载（电源能力）"
            ),
        }
    }

    pub fn detik(self, menit: u32) -> u64 {
        let total = u64::from(menit) * 60;
        match self {
            Self::Baca => 5,
            Self::Ssd => 25,
            Self::Ram => total * 22 / 100,
            Self::Cpu => total * 18 / 100,
            Self::Vga => total * 27 / 100,
            Self::Penuh => total * 25 / 100,
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Papan {
    pub kini: Option<Tahap>,
    pub mulai_tahap: Option<Instant>,
    pub mulai: Option<Instant>,
    pub baca: Baca,
    pub info: Option<Info>,
    pub hasil: HasilUji,
    pub usai: bool,
}

pub struct Kerja {
    pub papan: Arc<Mutex<Papan>>,
    pub berhenti: Arc<AtomicBool>,
    pub menit: u32,
}

pub fn kunci<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

#[derive(Serialize, Deserialize)]
struct Jejak {
    komputer: String,
    tahap: Tahap,
}

pub fn folder() -> PathBuf {
    let bisa = |p: &PathBuf| {
        let uji = p.join("computer-checker-write.tmp");
        let ok = std::fs::write(&uji, b"1").is_ok();
        let _ = std::fs::remove_file(uji);
        ok
    };
    std::env::current_exe()
        .ok()
        .and_then(|e| {
            let bungkus = e
                .ancestors()
                .find(|p| p.extension().is_some_and(|x| x == "app"))
                .map(PathBuf::from);
            bungkus.unwrap_or(e).parent().map(PathBuf::from)
        })
        .filter(bisa)
        .unwrap_or_else(sys::folder_cadangan)
}

fn berkas_jejak() -> PathBuf {
    folder().join("computer-checker-running.json")
}

fn tulis_jejak(tahap: Tahap) {
    let j = Jejak {
        komputer: komputer(),
        tahap,
    };
    if let Ok(isi) = serde_json::to_vec(&j)
        && let Ok(mut f) = std::fs::File::create(berkas_jejak())
    {
        use std::io::Write;
        let _ = f.write_all(&isi);
        let _ = f.sync_all();
    }
}

pub fn hapus_jejak() {
    let _ = std::fs::remove_file(berkas_jejak());
}

fn komputer() -> String {
    sys::nama_komputer()
}

pub fn terputus() -> Option<Tahap> {
    let isi = std::fs::read(berkas_jejak()).ok()?;
    let j: Jejak = serde_json::from_slice(&isi).ok()?;
    (j.komputer == komputer()).then_some(j.tahap)
}

fn catat(k: &mut HasilVga, b: &Baca) {
    k.suhu_maks = k.suhu_maks.max(b.suhu);
    k.watt_maks = k.watt_maks.max(b.watt);
    k.mhz_akhir = b.mhz.or(k.mhz_akhir);
    k.rem_panas |= b.rem_panas;
    k.rem_listrik |= b.rem_listrik;
    if let Some(j) = b.jalur
        && k.jalur.is_none_or(|l| (j.1, j.0) > (l.1, l.0))
    {
        k.jalur = Some(j);
    }
}

fn pantau<T>(papan: &Mutex<Papan>, kerja: impl FnOnce() -> T) -> (T, HasilVga) {
    let usai = AtomicBool::new(false);
    let puncak = Mutex::new(HasilVga::default());
    let hasil = std::thread::scope(|s| {
        s.spawn(|| {
            let Some(n) = Nvml::buka() else { return };
            while !usai.load(Ordering::Relaxed) {
                let b = n.baca();
                catat(&mut kunci(&puncak), &b);
                kunci(papan).baca = b;
                std::thread::sleep(Duration::from_millis(400));
            }
        });
        let h = catch_unwind(AssertUnwindSafe(kerja));
        usai.store(true, Ordering::Relaxed);
        h
    });
    let puncak = puncak.into_inner().unwrap_or_else(|e| e.into_inner());
    match hasil {
        Ok(h) => (h, puncak),
        Err(e) => std::panic::resume_unwind(e),
    }
}

fn uji<T>(kerja: impl FnOnce() -> Result<T, Galat>) -> Uji<T> {
    match catch_unwind(AssertUnwindSafe(kerja)) {
        Ok(Ok(h)) => Uji::Selesai(h),
        Ok(Err(p)) => Uji::Gagal(p),
        Err(_) => Uji::Gagal(
            [
                "The test stopped because of an error",
                "Uji berhenti karena kesalahan",
                "测试因错误而停止",
            ]
            .into(),
        ),
    }
}

fn gabung(mut h: HasilVga, p: HasilVga) -> HasilVga {
    h.suhu_maks = p.suhu_maks;
    h.watt_maks = p.watt_maks;
    h.mhz_akhir = p.mhz_akhir;
    h.rem_panas = p.rem_panas;
    h.rem_listrik = p.rem_listrik;
    h.jalur = p.jalur;
    h
}

fn target_vram(info: &Info) -> u64 {
    let total = nilai::vga_utama(info).map_or(0, |v| v.vram_mb);
    let bebas = Nvml::buka().map_or(total * 7 / 10, |n| n.bebas_mb());
    bebas.saturating_sub(900)
}

fn sela(henti: &AtomicBool, detik: u64) {
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(detik) && !henti.load(Ordering::Relaxed) {
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn kerjakan(papan: &Mutex<Papan>, henti: &AtomicBool, menit: u32) {
    let lanjut = |t: Tahap| {
        if henti.load(Ordering::Relaxed) {
            return false;
        }
        tulis_jejak(t);
        let mut p = kunci(papan);
        p.kini = Some(t);
        p.mulai_tahap = Some(Instant::now());
        true
    };
    let lama = |t: Tahap| Duration::from_secs(t.detik(menit));
    let utuh = || !henti.load(Ordering::Relaxed);

    if !lanjut(Tahap::Baca) {
        return;
    }
    let info = sys::kumpulkan();
    let pabrik = nilai::vga_utama(&info).map(|v| v.pabrik);
    let target = target_vram(&info);
    kunci(papan).info = Some(info);

    if lanjut(Tahap::Ssd) {
        let h = uji(|| uji_ssd::jalankan(sys::ruang_bebas(), henti));
        if utuh() {
            kunci(papan).hasil.ssd = h;
        }
    }
    if lanjut(Tahap::Ram) {
        let (total, bebas) = sys::memori_mb();
        let h =
            uji(|| uji_ram::jalankan(uji_ram::target_mb(total, bebas), lama(Tahap::Ram), henti));
        if utuh() {
            kunci(papan).hasil.ram = h;
        }
    }
    if lanjut(Tahap::Cpu) {
        let h = uji(|| uji_cpu::jalankan(lama(Tahap::Cpu), henti));
        if utuh() {
            kunci(papan).hasil.cpu = h;
        }
    }
    let mut kartu = None;
    if lanjut(Tahap::Vga) {
        let h = uji(|| {
            let k = Kartu::buka(pabrik)?;
            let penuh = lama(Tahap::Vga);
            let (h, p) = pantau(papan, || {
                let h = k.uji_tenaga(penuh * 7 / 10, henti)?;
                let (mb, galat) = k.uji_memori(target, penuh * 3 / 10, henti)?;
                Ok::<_, Galat>(HasilVga {
                    vram_mb: mb,
                    vram_galat: galat,
                    detik: penuh.as_secs(),
                    ..h
                })
            });
            kartu = Some(k);
            Ok(gabung(h?, p))
        });
        if utuh() {
            kunci(papan).hasil.vga = h;
        }
    }
    sela(henti, 2);
    if lanjut(Tahap::Penuh) {
        let h = uji(|| {
            let k = match kartu.take() {
                Some(k) => k,
                None => Kartu::buka(pabrik)?,
            };
            let ((vga, cpu), p) = pantau(papan, || {
                std::thread::scope(|s| {
                    let c = s.spawn(|| uji_cpu::jalankan(lama(Tahap::Penuh), henti));
                    let v = k.uji_tenaga(lama(Tahap::Penuh), henti);
                    (v, c.join().unwrap_or_else(|_| Ok(HasilCpu::default())))
                })
            });
            let mut v = gabung(vga?, p);
            v.galat += cpu?.galat;
            Ok(v)
        });
        if utuh() {
            kunci(papan).hasil.penuh = h;
        }
    }
}

impl Kerja {
    pub fn mulai(menit: u32) -> Self {
        let papan = Arc::new(Mutex::new(Papan {
            mulai: Some(Instant::now()),
            ..Default::default()
        }));
        let berhenti = Arc::new(AtomicBool::new(false));
        let (p, b) = (papan.clone(), berhenti.clone());
        std::thread::spawn(move || {
            sys::tetap_nyala(true);
            let _ = catch_unwind(AssertUnwindSafe(|| kerjakan(&p, &b, menit)));
            sys::tetap_nyala(false);
            hapus_jejak();
            let mut p = kunci(&p);
            p.kini = None;
            p.usai = true;
        });
        Self {
            papan,
            berhenti,
            menit,
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::data::Jawab;
    use crate::laporan;

    #[test]
    #[ignore]
    fn cek_sungguhan() {
        let k = Kerja::mulai(1);
        while !kunci(&k.papan).usai {
            std::thread::sleep(Duration::from_millis(200));
        }
        let p = kunci(&k.papan).clone();
        let info = p.info.expect("no computer data");
        let jawab: [Jawab; crate::data::MATA] = Default::default();
        let temuan = nilai::periksa(&info, &p.hasil, &jawab, None);
        println!(
            "{}",
            laporan::teks(&laporan::Isi {
                info: &info,
                hasil: &p.hasil,
                temuan: &temuan,
                waktu: "",
                menit: k.menit,
            })
        );
        assert!(matches!(p.hasil.cpu, Uji::Selesai(_)));
        assert!(!info.prosesor.is_empty() && info.ram_mb > 0);
    }
}
