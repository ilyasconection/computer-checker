use std::collections::BTreeSet;
use std::fs::{File, OpenOptions};
use std::os::fd::AsRawFd;
use std::path::Path;

use serde_json::Value;

use super::{admin, keluaran, nama_komputer};
use crate::data::{Cakram, Info, JenisCakram, Keping, Kesehatan, Monitor, Riwayat, Vga};
use crate::uji_vga;

fn sysctl(nama: &str) -> String {
    keluaran("/usr/sbin/sysctl", &["-n", nama])
        .map(|s| s.trim().to_string())
        .unwrap_or_default()
}

pub fn memori_mb() -> (u64, u64) {
    let total = sysctl("hw.memsize").parse::<u64>().unwrap_or(0) >> 20;
    let v = keluaran("/usr/bin/vm_stat", &[]).unwrap_or_default();
    let halaman = v
        .split("page size of ")
        .nth(1)
        .and_then(|s| s.split(' ').next()?.parse::<u64>().ok())
        .unwrap_or(4096);
    let ambil = |k: &str| {
        v.lines()
            .find_map(|l| l.strip_prefix(k))
            .and_then(|s| s.trim().trim_end_matches('.').parse::<u64>().ok())
            .unwrap_or(0)
    };
    let bebas = ambil("Pages free:") + ambil("Pages inactive:") + ambil("Pages speculative:");
    (total, (bebas * halaman) >> 20)
}

fn teks(v: &Value, k: &str) -> String {
    v[k].as_str().unwrap_or_default().trim().to_string()
}

fn semua<'a>(v: &'a Value, hasil: &mut Vec<&'a Value>) {
    match v {
        Value::Array(a) => a.iter().for_each(|x| semua(x, hasil)),
        Value::Object(o) => {
            hasil.push(v);
            o.values().for_each(|x| semua(x, hasil));
        }
        _ => {}
    }
}

fn cakram(p: &Value) -> Vec<Cakram> {
    let mut hasil = Vec::new();
    for (bagian, jenis) in [
        ("SPNVMeDataType", JenisCakram::Nvme),
        ("SPSerialATADataType", JenisCakram::SsdSata),
    ] {
        let mut isi = Vec::new();
        semua(&p[bagian], &mut isi);
        for d in isi {
            let byte = d["size_in_bytes"].as_u64().unwrap_or(0);
            let status = teks(d, "smart_status");
            if byte == 0 || status.is_empty() {
                continue;
            }
            let berputar = teks(d, "spsata_medium_type").contains("Rotational");
            hasil.push(Cakram {
                nomor: hasil.len() as u32,
                nama: teks(d, "_name"),
                byte,
                jenis: if berputar { JenisCakram::Hdd } else { jenis },
                usb: false,
                sistem: hasil.is_empty(),
                sehat: ["Verified", "Failing"]
                    .contains(&status.as_str())
                    .then(|| Kesehatan {
                        peringatan: status == "Failing",
                        ..Default::default()
                    }),
            });
        }
    }
    hasil
}

fn keping(p: &Value) -> Vec<Keping> {
    let mut isi = Vec::new();
    semua(&p["SPMemoryDataType"], &mut isi);
    isi.into_iter()
        .filter_map(|d| {
            let mut ukuran = teks(d, "dimm_size");
            if ukuran.is_empty() && teks(d, "dimm_type").starts_with("LP") {
                ukuran = teks(d, "SPMemoryDataType");
            }
            let mut k = ukuran.split(' ');
            let n = k.next()?.parse::<u64>().ok()?;
            Some(Keping {
                slot: teks(d, "_name"),
                mb: if k.next() == Some("GB") { n * 1024 } else { n },
                jenis: teks(d, "dimm_type"),
                mts_dipakai: teks(d, "dimm_speed")
                    .split(' ')
                    .next()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(0),
                mts_pabrik: 0,
                pembuat: teks(d, "dimm_manufacturer"),
                nomor: teks(d, "dimm_part_number"),
            })
        })
        .collect()
}

fn monitor(p: &Value) -> Vec<Monitor> {
    let mut isi = Vec::new();
    semua(&p["SPDisplaysDataType"], &mut isi);
    isi.into_iter()
        .filter(|d| d["_spdisplays_pixels"].is_string() || d["_spdisplays_resolution"].is_string())
        .map(|d| {
            let ukuran = Some(teks(d, "_spdisplays_pixels"))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| teks(d, "_spdisplays_resolution"));
            let angka: Vec<u32> = ukuran
                .split(|c: char| !c.is_ascii_digit())
                .filter_map(|s| s.parse().ok())
                .collect();
            let hz = teks(d, "_spdisplays_resolution")
                .split("@ ")
                .nth(1)
                .and_then(|s| {
                    s.split('.')
                        .next()?
                        .trim_end_matches("Hz")
                        .trim()
                        .parse()
                        .ok()
                })
                .unwrap_or(0);
            Monitor {
                nama: teks(d, "_name"),
                lebar: angka.first().copied().unwrap_or(0),
                tinggi: angka.get(1).copied().unwrap_or(0),
                hz,
                hz_maks: hz,
                tahun: teks(d, "_spdisplays_display-year").parse().ok(),
                ..Default::default()
            }
        })
        .collect()
}

fn jaringan() -> Vec<String> {
    keluaran("/usr/sbin/networksetup", &["-listallhardwareports"])
        .unwrap_or_default()
        .lines()
        .filter_map(|l| l.strip_prefix("Hardware Port: "))
        .filter_map(|n| match n {
            n if n.contains("Wi-Fi") => Some("Wi-Fi"),
            n if n.contains("Ethernet") || n.contains("LAN") => Some("LAN"),
            _ => None,
        })
        .map(String::from)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

pub fn kumpulkan() -> Info {
    let p: Value = keluaran(
        "/usr/sbin/system_profiler",
        &[
            "-json",
            "SPHardwareDataType",
            "SPNVMeDataType",
            "SPSerialATADataType",
            "SPMemoryDataType",
            "SPDisplaysDataType",
        ],
    )
    .and_then(|s| serde_json::from_str(&s).ok())
    .unwrap_or_default();
    let alat = &p["SPHardwareDataType"][0];
    Info {
        komputer: nama_komputer(),
        prosesor: sysctl("machdep.cpu.brand_string"),
        utas: std::thread::available_parallelism().map_or(0, |n| n.get() as u32),
        papan: format!(
            "{} {}",
            teks(alat, "machine_name"),
            teks(alat, "machine_model")
        )
        .trim()
        .into(),
        bios: teks(alat, "boot_rom_version"),
        bios_umur_hari: None,
        uefi: None,
        secure_boot: None,
        tpm: None,
        ram_mb: memori_mb().0,
        keping: keping(&p),
        cakram: cakram(&p),
        vga: uji_vga::daftar()
            .into_iter()
            .map(|(pabrik, perangkat, nama)| Vga {
                nama,
                pabrik,
                perangkat,
                ..Default::default()
            })
            .collect(),
        monitor: monitor(&p),
        jaringan: jaringan(),
        sistem: format!(
            "macOS {}",
            keluaran("/usr/bin/sw_vers", &["-productVersion"])
                .unwrap_or_default()
                .trim()
        ),
        windows_aktif: None,
        windows_kanal: Vec::new(),
        sistem_umur_hari: None,
        riwayat: Riwayat::default(),
        admin: admin(),
    }
}

pub fn utas_rendah() {}

pub fn perintah_nyala() -> (&'static str, &'static [&'static str]) {
    ("/usr/bin/caffeinate", &["-di"])
}

pub fn perintah_bunyi() -> &'static [&'static str] {
    &["/usr/bin/afplay"]
}

pub fn perintah_buka() -> &'static str {
    "/usr/bin/open"
}

pub fn buka_admin() -> bool {
    false
}

pub fn kabari(pesan: &str) {
    eprintln!("{pesan}");
    let isi = format!(
        "display alert \"Computer Checker\" message \"{}\"",
        pesan.replace(['"', '\\'], "'")
    );
    let _ = keluaran("/usr/bin/osascript", &["-e", &isi]);
}

pub fn buka_langsung(jalur: &Path) -> std::io::Result<File> {
    let f = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(jalur)?;
    unsafe {
        libc::fcntl(f.as_raw_fd(), libc::F_NOCACHE, 1);
    }
    Ok(f)
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn ram_menyatu_bukan_keping_tunggal() {
        let p = |jenis: &str| {
            serde_json::json!({"SPMemoryDataType": [
                {"SPMemoryDataType": "8 GB", "dimm_type": jenis, "dimm_manufacturer": "Hynix"}
            ]})
        };
        assert!(keping(&p("unknown")).is_empty());
        let k = keping(&p("LPDDR4"));
        assert_eq!((k.len(), k[0].mb, k[0].jenis.as_str()), (1, 8192, "LPDDR4"));
    }

    #[test]
    fn membaca_keping_mac_intel() {
        let k = keping(&serde_json::json!({"SPMemoryDataType": [{"_items": [
            {"_name": "BANK 0", "dimm_size": "8 GB", "dimm_type": "DDR4", "dimm_speed": "2667 MHz"},
            {"_name": "BANK 1", "dimm_size": "empty", "dimm_type": "empty"}
        ]}]}));
        assert_eq!((k.len(), k[0].mb, k[0].mts_dipakai), (1, 8192, 2667));
    }
}
