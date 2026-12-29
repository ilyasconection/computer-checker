#![cfg_attr(target_os = "macos", allow(dead_code))]

use std::ffi::{CStr, c_char, c_int, c_uint, c_ulonglong, c_void};

use libloading::Library;

type Kartu = *mut c_void;

#[repr(C)]
struct Pci {
    lama: [c_char; 16],
    domain: c_uint,
    bus: c_uint,
    alat: c_uint,
    perangkat: c_uint,
    subsistem: c_uint,
    bus_id: [c_char; 32],
}

#[repr(C)]
#[derive(Default)]
struct Memori {
    total: c_ulonglong,
    bebas: c_ulonglong,
    dipakai: c_ulonglong,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Identitas {
    pub nama: String,
    pub perangkat: u32,
    pub subsistem: u32,
    pub vram_mb: u64,
    pub inti: Option<u32>,
    pub lebar_bit: Option<u32>,
    pub driver: String,
}

impl Identitas {
    #[cfg(not(target_os = "macos"))]
    pub fn gabung(self, semua: &mut Vec<crate::data::Vga>) {
        let perangkat = self.perangkat >> 16;
        let di = semua
            .iter()
            .position(|v| v.pabrik == 0x10DE && v.perangkat == perangkat)
            .unwrap_or_else(|| {
                semua.push(crate::data::Vga {
                    pabrik: 0x10DE,
                    perangkat,
                    ..Default::default()
                });
                semua.len() - 1
            });
        let v = &mut semua[di];
        v.nama = if self.nama.starts_with("NVIDIA") {
            self.nama
        } else {
            format!("NVIDIA {}", self.nama)
        };
        v.vram_mb = self.vram_mb;
        v.merek = self.subsistem & 0xFFFF;
        v.inti = self.inti;
        v.lebar_bit = self.lebar_bit;
        v.driver = self.driver;
        v.nvml = true;
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Baca {
    pub suhu: Option<u32>,
    pub watt: Option<u32>,
    pub mhz: Option<u32>,
    pub jalur: Option<(u32, u32, u32)>,
    pub rem_panas: bool,
    pub rem_listrik: bool,
}

pub struct Nvml {
    pustaka: Library,
    kartu: Kartu,
}

unsafe impl Send for Nvml {}

fn teks(b: &[c_char]) -> String {
    unsafe { CStr::from_ptr(b.as_ptr()) }
        .to_string_lossy()
        .into_owned()
}

impl Nvml {
    pub fn buka() -> Option<Self> {
        let pustaka = crate::sys::pustaka_sistem(if cfg!(windows) {
            "nvml.dll"
        } else {
            "libnvidia-ml.so.1"
        })?;
        let mut n = Self {
            pustaka,
            kartu: std::ptr::null_mut(),
        };
        unsafe {
            let mulai = n
                .pustaka
                .get::<unsafe extern "C" fn() -> c_int>(b"nvmlInit_v2\0")
                .ok()?;
            if mulai() != 0 {
                return None;
            }
            let hitung = n
                .pustaka
                .get::<unsafe extern "C" fn(*mut c_uint) -> c_int>(b"nvmlDeviceGetCount_v2\0")
                .ok()?;
            let ambil = n
                .pustaka
                .get::<unsafe extern "C" fn(c_uint, *mut Kartu) -> c_int>(
                    b"nvmlDeviceGetHandleByIndex_v2\0",
                )
                .ok()?;
            let mut jumlah = 0;
            hitung(&mut jumlah);
            let mut calon = Vec::new();
            for i in 0..jumlah {
                let mut k = std::ptr::null_mut();
                if ambil(i, &mut k) == 0 {
                    calon.push(k);
                }
            }
            drop((mulai, hitung, ambil));
            n.kartu = calon
                .into_iter()
                .max_by_key(|k| n.memori(*k).map_or(0, |m| m.total))?;
        }
        Some(n)
    }

    fn memori(&self, kartu: Kartu) -> Option<Memori> {
        let mut m = Memori::default();
        unsafe {
            let f = self
                .pustaka
                .get::<unsafe extern "C" fn(Kartu, *mut Memori) -> c_int>(
                    b"nvmlDeviceGetMemoryInfo\0",
                )
                .ok()?;
            (f(kartu, &mut m) == 0).then_some(m)
        }
    }

    fn angka(&self, nama: &[u8]) -> Option<u32> {
        let mut n = 0;
        unsafe {
            let f = self
                .pustaka
                .get::<unsafe extern "C" fn(Kartu, *mut c_uint) -> c_int>(nama)
                .ok()?;
            (f(self.kartu, &mut n) == 0).then_some(n)
        }
    }

    fn angka_jenis(&self, nama: &[u8]) -> Option<u32> {
        let mut n = 0;
        unsafe {
            let f = self
                .pustaka
                .get::<unsafe extern "C" fn(Kartu, c_uint, *mut c_uint) -> c_int>(nama)
                .ok()?;
            (f(self.kartu, 0, &mut n) == 0).then_some(n)
        }
    }

    pub fn bebas_mb(&self) -> u64 {
        self.memori(self.kartu).map_or(0, |m| m.bebas >> 20)
    }

    pub fn identitas(&self) -> Option<Identitas> {
        let mut nama = [0 as c_char; 96];
        let mut driver = [0 as c_char; 96];
        let mut pci: Pci = unsafe { std::mem::zeroed() };
        unsafe {
            let f = self
                .pustaka
                .get::<unsafe extern "C" fn(Kartu, *mut c_char, c_uint) -> c_int>(
                    b"nvmlDeviceGetName\0",
                )
                .ok()?;
            f(self.kartu, nama.as_mut_ptr(), 96);
            let f = self
                .pustaka
                .get::<unsafe extern "C" fn(*mut c_char, c_uint) -> c_int>(
                    b"nvmlSystemGetDriverVersion\0",
                )
                .ok()?;
            f(driver.as_mut_ptr(), 96);
            let f = self
                .pustaka
                .get::<unsafe extern "C" fn(Kartu, *mut Pci) -> c_int>(b"nvmlDeviceGetPciInfo_v3\0")
                .ok()?;
            f(self.kartu, &mut pci);
        }
        Some(Identitas {
            nama: teks(&nama),
            perangkat: pci.perangkat,
            subsistem: pci.subsistem,
            vram_mb: self.memori(self.kartu)?.total >> 20,
            inti: self.angka(b"nvmlDeviceGetNumGpuCores\0"),
            lebar_bit: self.angka(b"nvmlDeviceGetMemoryBusWidth\0"),
            driver: teks(&driver),
        })
    }

    pub fn baca(&self) -> Baca {
        let mut sebab: c_ulonglong = 0;
        unsafe {
            if let Ok(f) = self
                .pustaka
                .get::<unsafe extern "C" fn(Kartu, *mut c_ulonglong) -> c_int>(
                    b"nvmlDeviceGetCurrentClocksThrottleReasons\0",
                )
                && f(self.kartu, &mut sebab) != 0
            {
                sebab = 0;
            }
        }
        let jalur = self
            .angka(b"nvmlDeviceGetCurrPcieLinkGeneration\0")
            .zip(self.angka(b"nvmlDeviceGetCurrPcieLinkWidth\0"))
            .zip(self.angka(b"nvmlDeviceGetMaxPcieLinkWidth\0"))
            .map(|((g, w), m)| (g, w, m));
        Baca {
            suhu: self.angka_jenis(b"nvmlDeviceGetTemperature\0"),
            watt: self
                .angka(b"nvmlDeviceGetPowerUsage\0")
                .map(|m| m.div_ceil(1000)),
            mhz: self.angka_jenis(b"nvmlDeviceGetClockInfo\0"),
            jalur,
            rem_panas: sebab & 0x60 != 0,
            rem_listrik: sebab & 0x80 != 0,
        }
    }
}
