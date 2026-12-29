use std::collections::BTreeSet;
use std::fs::{File, OpenOptions, read_dir, read_to_string};
use std::io::{BufRead, BufReader};
use std::os::fd::AsRawFd;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{Command, Stdio};

use super::{admin, jalankan, keluaran, nama_komputer};
use crate::data::{Cakram, Info, JenisCakram, Kesehatan, Monitor, Riwayat, Tpm, Vga};
use crate::nvml::Nvml;
use crate::{smbios, uji_vga, urai};

fn baca(jalur: impl AsRef<Path>) -> String {
    read_to_string(jalur)
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn heksa(jalur: impl AsRef<Path>) -> u32 {
    u32::from_str_radix(baca(jalur).trim_start_matches("0x"), 16).unwrap_or(0)
}

fn isi_folder(jalur: &str) -> Vec<String> {
    let mut n: Vec<String> = read_dir(jalur)
        .into_iter()
        .flatten()
        .filter_map(|e| e.ok()?.file_name().into_string().ok())
        .collect();
    n.sort();
    n
}

pub fn memori_mb() -> (u64, u64) {
    let m = baca("/proc/meminfo");
    let ambil = |kunci: &str| {
        m.lines()
            .find_map(|l| l.strip_prefix(kunci))
            .and_then(|s| s.split_whitespace().next()?.parse::<u64>().ok())
            .map_or(0, |kb| kb / 1024)
    };
    let (total, bebas) = (ambil("MemTotal:"), ambil("MemAvailable:"));
    let Ok(jatah) = baca("/sys/fs/cgroup/memory.max").parse::<u64>() else {
        return (total, bebas);
    };
    let berkas = baca("/sys/fs/cgroup/memory.stat")
        .lines()
        .find_map(|l| l.strip_prefix("inactive_file "))
        .and_then(|s| s.parse::<u64>().ok())
        .unwrap_or(0);
    let terpakai = baca("/sys/fs/cgroup/memory.current")
        .parse::<u64>()
        .unwrap_or(jatah)
        .saturating_sub(berkas);
    (
        total.min(jatah >> 20),
        bebas.min(jatah.saturating_sub(terpakai) >> 20),
    )
}

fn prosesor() -> String {
    baca("/proc/cpuinfo")
        .lines()
        .find(|l| l.starts_with("model name"))
        .and_then(|l| l.split(':').nth(1))
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

fn sehat_nvme(nama: &str) -> Option<Kesehatan> {
    let alat = nama.rsplit_once('n').map(|(a, _)| a)?;
    let f = File::open(format!("/dev/{alat}")).ok()?;
    let mut log = [0u8; 512];
    let mut c = [0u8; 72];
    c[0] = 2;
    c[4..8].copy_from_slice(&u32::MAX.to_le_bytes());
    c[24..32].copy_from_slice(&(log.as_mut_ptr() as u64).to_le_bytes());
    c[36..40].copy_from_slice(&512u32.to_le_bytes());
    c[40..44].copy_from_slice(&(2u32 | 127 << 16).to_le_bytes());
    let h = unsafe { libc::ioctl(f.as_raw_fd(), 0xC048_4E41u32 as _, c.as_mut_ptr()) };
    if h != 0 {
        return None;
    }
    urai::nvme(&log)
}

fn sehat_sata(nama: &str) -> Option<Kesehatan> {
    let f = File::open(format!("/dev/{nama}")).ok()?;
    let mut b = [0u8; 516];
    b[..4].copy_from_slice(&[0xB0, 0, 0xD0, 1]);
    let h = unsafe { libc::ioctl(f.as_raw_fd(), 0x031F as _, b.as_mut_ptr()) };
    (h == 0).then(|| urai::sata(&b[4..])).flatten()
}

fn cakram_sistem() -> String {
    baca("/proc/self/mounts")
        .lines()
        .filter_map(|l| {
            let mut k = l.split(' ');
            Some((k.next()?.strip_prefix("/dev/")?.to_string(), k.next()?))
        })
        .find(|(_, di)| *di == "/")
        .map(|(alat, _)| alat)
        .unwrap_or_default()
}

fn baca_cakram() -> Vec<Cakram> {
    let sistem = cakram_sistem();
    let mut hasil = Vec::new();
    for nama in isi_folder("/sys/block") {
        let akar = format!("/sys/block/{nama}");
        let nvme = nama.starts_with("nvme");
        let sd = nama.starts_with("sd");
        let byte = baca(format!("{akar}/size")).parse::<u64>().unwrap_or(0) * 512;
        if !(nvme || sd || nama.starts_with("mmcblk")) || byte == 0 || nama.contains("boot") {
            continue;
        }
        let jalur = std::fs::canonicalize(&akar)
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        let model = baca(format!("{akar}/device/model"));
        let berputar = baca(format!("{akar}/queue/rotational")) == "1";
        let usb = jalur.contains("/usb");
        hasil.push(Cakram {
            nomor: hasil.len() as u32,
            sistem: !sistem.is_empty()
                && (sistem == nama || Path::new(&format!("{akar}/{sistem}")).exists()),
            nama: if model.is_empty() {
                nama.clone()
            } else {
                model
            },
            byte,
            jenis: match () {
                () if nvme => JenisCakram::Nvme,
                () if berputar => JenisCakram::Hdd,
                () if sd => JenisCakram::SsdSata,
                () => JenisCakram::Lain,
            },
            usb,
            sehat: if nvme {
                sehat_nvme(&nama)
            } else if sd && !usb {
                sehat_sata(&nama)
            } else {
                None
            },
        });
    }
    hasil
}

fn baca_vga() -> Vec<Vga> {
    let nama = uji_vga::daftar();
    let mut hasil = Vec::new();
    for k in isi_folder("/sys/class/drm") {
        if !k.starts_with("card") || k.contains('-') {
            continue;
        }
        let akar = format!("/sys/class/drm/{k}/device");
        let (pabrik, perangkat) = (
            heksa(format!("{akar}/vendor")),
            heksa(format!("{akar}/device")),
        );
        if pabrik == 0 {
            continue;
        }
        let label = match pabrik {
            0x10DE => "NVIDIA",
            0x1002 => "AMD Radeon",
            0x8086 => "Intel Graphics",
            _ => "GPU",
        };
        hasil.push(Vga {
            nama: nama
                .iter()
                .find(|n| (n.0, n.1) == (pabrik, perangkat))
                .map_or_else(|| format!("{label} {perangkat:04X}"), |n| n.2.clone()),
            vram_mb: baca(format!("{akar}/mem_info_vram_total"))
                .parse::<u64>()
                .map_or(0, |b| b >> 20),
            pabrik,
            perangkat,
            merek: heksa(format!("{akar}/subsystem_vendor")),
            ..Default::default()
        });
    }
    if let Some(id) = Nvml::buka().and_then(|n| n.identitas()) {
        id.gabung(&mut hasil);
    }
    hasil
}

fn baca_monitor() -> Vec<Monitor> {
    let mut hasil = Vec::new();
    for k in isi_folder("/sys/class/drm") {
        let akar = format!("/sys/class/drm/{k}");
        if !k.contains('-') || baca(format!("{akar}/status")) != "connected" {
            continue;
        }
        let Some(e) = std::fs::read(format!("{akar}/edid"))
            .ok()
            .and_then(|b| urai::edid(&b))
        else {
            continue;
        };
        hasil.push(Monitor {
            nama: e.nama,
            lebar: e.ukuran.0,
            tinggi: e.ukuran.1,
            hz_maks: e.hz_maks,
            tahun: e.tahun,
            inci: e.inci,
            ..Default::default()
        });
    }
    hasil
}

fn hitung_log(kata: &[&str]) -> Option<u32> {
    let anak = Command::new("journalctl")
        .args(["-k", "--since", "-90d", "-o", "cat", "--no-pager", "-q"])
        .env("LC_ALL", "C")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut anak = anak;
    let mut baris = 0u64;
    let mut n = 0;
    for l in BufReader::new(anak.stdout.take()?).split(b'\n') {
        let l = l.ok()?;
        baris += 1;
        let l = String::from_utf8_lossy(&l);
        if kata.iter().any(|k| l.contains(k)) {
            n += 1;
        }
    }
    let _ = anak.wait();
    (baris > 0).then_some(n)
}

fn umur_log() -> Option<i64> {
    let mut anak = Command::new("journalctl")
        .args(["-o", "short-unix", "--no-pager", "-q"])
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut l = String::new();
    let _ = BufReader::new(anak.stdout.take()?).read_line(&mut l);
    let _ = anak.kill();
    let _ = anak.wait();
    let detik = l.split('.').next()?.parse::<i64>().ok()?;
    Some((chrono::Utc::now().timestamp() - detik) / 86400)
}

fn baca_riwayat() -> Riwayat {
    if !Path::new("/run/systemd/journal").exists() {
        return Riwayat::default();
    }
    let perangkat = hitung_log(&[
        "[Hardware Error]: Machine check",
        "mce: [Hardware Error]: CPU",
    ]);
    Riwayat {
        didukung: true,
        terbaca: perangkat.is_some(),
        mati_mendadak: None,
        layar_biru: None,
        galat_perangkat: perangkat,
        galat_cakram: hitung_log(&[
            "I/O error, dev sd",
            "I/O error, dev nvme",
            "critical medium error",
        ]),
        galat_vga: hitung_log(&["NVRM: Xid", "GPU HANG", "GPU reset begin"]),
        log_mulai_hari: umur_log(),
    }
}

fn baca_jaringan() -> Vec<String> {
    let mut hasil = BTreeSet::new();
    for n in isi_folder("/sys/class/net") {
        let akar = format!("/sys/class/net/{n}");
        if !Path::new(&format!("{akar}/device")).exists() {
            continue;
        }
        let wifi = Path::new(&format!("{akar}/wireless")).exists()
            || Path::new(&format!("{akar}/phy80211")).exists();
        hasil.insert(if wifi { "Wi-Fi" } else { "LAN" }.to_string());
    }
    hasil.into_iter().collect()
}

fn baca_uefi() -> (Option<bool>, Option<bool>) {
    let efi = Path::new("/sys/firmware/efi");
    if efi.exists() {
        let peubah = efi.join("efivars");
        let nyala = isi_folder(&peubah.to_string_lossy())
            .into_iter()
            .find(|n| n.starts_with("SecureBoot-"))
            .and_then(|n| std::fs::read(peubah.join(n)).ok())
            .and_then(|b| b.get(4).map(|n| *n == 1));
        (Some(true), nyala)
    } else if Path::new("/sys/class/dmi/id").exists() {
        (Some(false), None)
    } else {
        (None, None)
    }
}

fn baca_tpm() -> Option<Tpm> {
    let tpm = Path::new("/sys/class/tpm/tpm0");
    if tpm.exists() {
        return baca(tpm.join("tpm_version_major"))
            .parse()
            .ok()
            .map(Tpm::Versi);
    }
    Path::new("/sys/class/dmi/id")
        .exists()
        .then_some(Tpm::Tidak)
}

pub fn kumpulkan() -> Info {
    let mut s = std::fs::read("/sys/firmware/dmi/tables/DMI")
        .map(|b| smbios::urai(&b))
        .unwrap_or_default();
    let dmi = |n: &str| baca(format!("/sys/class/dmi/id/{n}"));
    if s.papan.is_empty() {
        s.papan = format!("{} {}", dmi("board_vendor"), dmi("board_name"))
            .trim()
            .into();
    }
    if s.bios.is_empty() {
        let mentah = dmi("bios_date");
        s.bios = smbios::tulis_bios(&dmi("bios_version"), &mentah);
        s.bios_tanggal = smbios::tanggal(&mentah);
    }
    let (uefi, secure_boot) = baca_uefi();
    let sistem = baca("/etc/os-release")
        .lines()
        .find_map(|l| l.strip_prefix("PRETTY_NAME="))
        .map_or_else(|| "Linux".into(), |s| s.trim_matches('"').to_string());
    Info {
        komputer: nama_komputer(),
        prosesor: prosesor(),
        utas: std::thread::available_parallelism().map_or(0, |n| n.get() as u32),
        papan: s.papan,
        bios: s.bios,
        bios_umur_hari: smbios::umur_hari(s.bios_tanggal),
        uefi,
        secure_boot,
        tpm: baca_tpm(),
        ram_mb: memori_mb().0,
        keping: s.keping,
        cakram: baca_cakram(),
        vga: baca_vga(),
        monitor: baca_monitor(),
        jaringan: baca_jaringan(),
        sistem,
        windows_aktif: None,
        windows_kanal: Vec::new(),
        sistem_umur_hari: None,
        riwayat: baca_riwayat(),
        admin: admin(),
    }
}

pub fn utas_rendah() {
    unsafe {
        libc::nice(5);
    }
}

pub fn perintah_nyala() -> (&'static str, &'static [&'static str]) {
    (
        "systemd-inhibit",
        &[
            "--what=idle:sleep",
            "--who=Computer Checker",
            "--why=Check",
            "sleep",
            "7200",
        ],
    )
}

pub fn perintah_bunyi() -> &'static [&'static str] {
    &["pw-play", "paplay", "aplay"]
}

pub fn perintah_buka() -> &'static str {
    "xdg-open"
}

pub fn buka_admin() -> bool {
    let Ok(e) = std::env::current_exe() else {
        return false;
    };
    let mut isi = vec!["env".to_string()];
    for k in [
        "DISPLAY",
        "XAUTHORITY",
        "WAYLAND_DISPLAY",
        "XDG_RUNTIME_DIR",
    ] {
        if let Ok(v) = std::env::var(k) {
            isi.push(format!("{k}={v}"));
        }
    }
    isi.push(e.to_string_lossy().into_owned());
    let isi: Vec<&str> = isi.iter().map(String::as_str).collect();
    let Some(mut a) = jalankan("pkexec", &isi) else {
        return false;
    };
    for _ in 0..600 {
        std::thread::sleep(std::time::Duration::from_millis(100));
        match a.try_wait() {
            Ok(Some(_)) => return false,
            Ok(None) if anak_root(a.id()) => return true,
            _ => {}
        }
    }
    false
}

fn anak_root(pid: u32) -> bool {
    let nama = baca(format!("/proc/{pid}/comm"));
    !nama.is_empty() && nama != "pkexec"
}

pub fn kabari(pesan: &str) {
    eprintln!("{pesan}");
    let _ = keluaran(
        "zenity",
        &["--error", "--title=Computer Checker", "--text", pesan],
    );
}

pub fn buka_langsung(jalur: &Path) -> std::io::Result<File> {
    let opsi = |bendera| {
        OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .custom_flags(bendera)
            .open(jalur)
    };
    opsi(libc::O_DIRECT).or_else(|_| opsi(0))
}
