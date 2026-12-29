use std::ffi::CString;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Mutex;

use crate::bahasa::Galat;

use super::{buka_langsung, perintah_buka, perintah_bunyi, perintah_nyala};

static PENJAGA: Mutex<Option<Child>> = Mutex::new(None);

pub fn keluaran(perintah: &str, isi: &[&str]) -> Option<String> {
    let k = Command::new(perintah)
        .args(isi)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
        .ok()?;
    k.status
        .success()
        .then(|| String::from_utf8_lossy(&k.stdout).into_owned())
}

pub fn jalankan(perintah: &str, isi: &[&str]) -> Option<Child> {
    Command::new(perintah)
        .args(isi)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()
}

fn dilepas(anak: Option<Child>) -> bool {
    let Some(mut a) = anak else { return false };
    std::thread::spawn(move || a.wait());
    true
}

pub fn jaga_pustaka() {}

pub fn pustaka_sistem(nama: &str) -> Option<libloading::Library> {
    unsafe { libloading::Library::new(nama) }.ok()
}

pub fn admin() -> bool {
    unsafe { libc::geteuid() == 0 }
}

pub fn nama_komputer() -> String {
    let mut b = [0u8; 256];
    unsafe {
        libc::gethostname(b.as_mut_ptr().cast(), b.len() - 1);
    }
    let n = b.iter().position(|c| *c == 0).unwrap_or(0);
    String::from_utf8_lossy(&b[..n]).into_owned()
}

fn rumah() -> PathBuf {
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .filter(|p| p.is_dir())
        .unwrap_or_else(std::env::temp_dir)
}

pub fn folder_cadangan() -> PathBuf {
    Some(rumah().join("Documents"))
        .filter(|p| p.is_dir())
        .unwrap_or_else(rumah)
}

pub fn ruang_bebas() -> u64 {
    let Ok(jalur) = CString::new(rumah().as_os_str().as_bytes()) else {
        return 0;
    };
    unsafe {
        let mut s: libc::statvfs = std::mem::zeroed();
        if libc::statvfs(jalur.as_ptr(), &mut s) != 0 {
            return 0;
        }
        #[allow(clippy::unnecessary_cast)]
        {
            s.f_bavail as u64 * s.f_frsize as u64
        }
    }
}

pub fn tetap_nyala(nyala: bool) {
    let mut p = PENJAGA.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(mut a) = p.take() {
        let _ = a.kill();
        let _ = a.wait();
    }
    if nyala {
        let (perintah, isi) = perintah_nyala();
        *p = jalankan(perintah, isi);
    }
}

pub fn pasang_hz(_gdi: &str, _hz: Option<u32>) -> bool {
    false
}

pub fn tunggu_layar() -> bool {
    false
}

pub fn bunyikan(wav: &'static [u8]) -> bool {
    let jalur = std::env::temp_dir().join(format!("computer-checker-{}.wav", std::process::id()));
    if std::fs::write(&jalur, wav).is_err() {
        return false;
    }
    let teks = jalur.to_string_lossy().into_owned();
    std::thread::spawn(move || {
        for p in perintah_bunyi() {
            if jalankan(p, &[&teks])
                .and_then(|mut a| a.wait().ok())
                .is_some_and(|s| s.success())
            {
                break;
            }
        }
        let _ = std::fs::remove_file(jalur);
    });
    true
}

pub fn buka(berkas: &Path) -> bool {
    dilepas(jalankan(perintah_buka(), &[&berkas.to_string_lossy()]))
}

pub struct BerkasUji(File);

impl BerkasUji {
    pub fn buat() -> Result<Self, Galat> {
        let jalur = rumah().join(format!(".computer-checker-test-{}.tmp", std::process::id()));
        let f = buka_langsung(&jalur).map_err(|e| {
            Galat::dengan(
                [
                    "The test file cannot be created on the SSD",
                    "Berkas uji tidak bisa dibuat di SSD",
                    "无法在固态硬盘上创建测试文件",
                ],
                e,
            )
        })?;
        let _ = std::fs::remove_file(&jalur);
        Ok(Self(f))
    }

    pub fn tulis(&mut self, blok: &[u8]) -> Result<(), Galat> {
        self.0.write_all(blok).map_err(|e| {
            Galat::dengan(
                [
                    "The SSD failed to write",
                    "SSD gagal menulis",
                    "固态硬盘写入失败",
                ],
                e,
            )
        })
    }

    pub fn awal(&mut self) -> Result<(), Galat> {
        let _ = self.0.sync_all();
        self.0
            .seek(SeekFrom::Start(0))
            .map(|_| ())
            .map_err(gagal_baca)
    }

    pub fn baca(&mut self, blok: &mut [u8]) -> Result<(), Galat> {
        self.0.read_exact(blok).map_err(gagal_baca)
    }
}

fn gagal_baca(e: std::io::Error) -> Galat {
    Galat::dengan(
        [
            "The SSD failed to read",
            "SSD gagal membaca",
            "固态硬盘读取失败",
        ],
        e,
    )
}
