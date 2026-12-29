use crate::bahasa::{desimal, f, ribuan, t};
use crate::data::Kelompok::{Beban as BEBAN, Isi as ISI, Mata as DILIHAT, Sehat as SEHAT};
use crate::data::{
    HasilUji, HasilVga, Info, Jawab, JenisCakram, Kelompok, MATA, Nilai, Putusan, Temuan, Tpm, Uji,
    Vga, mata,
};
use crate::jalan::Tahap;

pub const KELOMPOK: [Kelompok; 4] = [ISI, SEHAT, BEBAN, DILIHAT];

impl Kelompok {
    pub fn judul(self) -> &'static str {
        match self {
            Self::Isi => t!("What is inside", "Isi komputer", "电脑配置"),
            Self::Sehat => t!(
                "Health and history",
                "Kesehatan dan riwayat",
                "健康状况和历史"
            ),
            Self::Beban => t!("Load tests", "Uji beban", "压力测试"),
            Self::Mata => t!("Check by eye", "Cek dengan mata", "人工检查"),
        }
    }
}

struct Daftar(Vec<Temuan>);

impl Daftar {
    fn t(
        &mut self,
        kelompok: Kelompok,
        nama: impl Into<String>,
        nilai: Nilai,
        isi: impl Into<String>,
        saran: impl Into<String>,
    ) {
        self.0.push(Temuan {
            kelompok,
            mata: None,
            nama: nama.into(),
            isi: isi.into(),
            nilai,
            saran: saran.into(),
        });
    }
}

fn seri(teks: &str) -> Option<(String, String)> {
    let huruf: Vec<char> = teks.to_uppercase().chars().collect();
    let mut terbaik: Option<(String, String)> = None;
    let mut i = 0;
    while i < huruf.len() {
        if !huruf[i].is_ascii_digit() {
            i += 1;
            continue;
        }
        let mulai = i;
        while i < huruf.len() && huruf[i].is_ascii_digit() {
            i += 1;
        }
        let angka: String = huruf[mulai..i].iter().collect();
        let mut j = i;
        while j < huruf.len() && huruf[j].is_ascii_alphanumeric() {
            j += 1;
        }
        let akhiran: String = huruf[i..j].iter().collect();
        if angka.len() >= 3
            && akhiran != "GB"
            && terbaik.as_ref().is_none_or(|(a, _)| angka.len() > a.len())
        {
            terbaik = Some((angka, akhiran));
        }
        i = j;
    }
    terbaik
}

fn varian(teks: &str) -> Vec<&'static str> {
    let besar = teks.to_uppercase();
    let tempel = seri(teks).map(|(_, a)| a).unwrap_or_default();
    let kata: Vec<&str> = besar
        .split(|c: char| !c.is_ascii_alphanumeric())
        .chain([tempel.as_str()])
        .collect();
    ["TI", "SUPER", "XTX", "XT", "GRE", "LAPTOP", "MOBILE"]
        .into_iter()
        .filter(|v| kata.contains(v))
        .collect()
}

pub fn merek_kartu(kode: u32) -> &'static str {
    match kode {
        0x10B0 => "Gainward",
        0x1569 => "Palit",
        0x1043 => "ASUS",
        0x1462 => "MSI",
        0x1458 => "Gigabyte",
        0x19DA => "Zotac",
        0x1B4C => "Galax",
        0x7377 => "Colorful",
        0x196E => "PNY",
        0x3842 => "EVGA",
        0x10DE => "NVIDIA",
        0x1DA2 | 0x174B => "Sapphire",
        0x1849 => "ASRock",
        0x148C => "PowerColor",
        0x1682 => "XFX",
        _ => "",
    }
}

fn ciri_asli(nama: &str) -> Option<(u32, u32)> {
    let (angka, _) = seri(nama)?;
    let v = varian(nama);
    if v.contains(&"LAPTOP") || v.contains(&"MOBILE") {
        return None;
    }
    let ti = v.contains(&"TI");
    let sup = v.contains(&"SUPER");
    Some(match (angka.as_str(), ti, sup) {
        ("5050", false, false) => (2560, 128),
        ("5060", false, false) => (3840, 128),
        ("5060", true, false) => (4608, 128),
        ("5070", false, false) => (6144, 192),
        ("5070", true, false) => (8960, 256),
        ("5080", false, false) => (10752, 256),
        ("5090", false, false) => (21760, 512),
        ("4060", false, false) => (3072, 128),
        ("4060", true, false) => (4352, 128),
        ("4070", false, false) => (5888, 192),
        ("4070", false, true) => (7168, 192),
        ("4070", true, false) => (7680, 192),
        ("3060", true, false) => (4864, 256),
        ("3070", false, false) => (5888, 256),
        _ => return None,
    })
}

fn lebar_pabrik(nama: &str) -> u32 {
    let penuh = [
        "3060", "3070", "3080", "3090", "4070", "4080", "4090", "5070", "5080", "5090",
    ];
    match seri(nama) {
        Some((a, _)) if ciri_asli(nama).is_some() && penuh.contains(&a.as_str()) => 16,
        _ => 8,
    }
}

pub fn vga_utama(info: &Info) -> Option<&Vga> {
    info.vga
        .iter()
        .max_by_key(|v| (v.nvml, v.pabrik != 0x8086, v.vram_mb))
}

fn isi_prosesor(d: &mut Daftar, info: &Info) {
    let nama = t!("Processor", "Prosesor", "处理器");
    let besar = info.prosesor.to_uppercase();
    if besar.is_empty() {
        let isi = t!("Cannot be read", "Tidak terbaca", "无法读取");
        d.t(ISI, nama, Nilai::Belum, isi, "");
        return;
    }
    let (p, n) = (&info.prosesor, info.utas);
    if besar.contains("0000") || besar.contains("GENUINE INTEL") || besar.contains("ENG SAMPLE") {
        d.t(
            ISI,
            nama,
            Nilai::Bahaya,
            f!(
                "{p}: an engineering sample, not a retail part",
                "{p}: sampel pabrik, bukan barang jual",
                "{p}：工程样品，非零售产品"
            ),
            t!(
                "Such parts carry no warranty. Ask for a retail processor or walk away.",
                "Barang seperti ini tidak bergaransi. Minta diganti prosesor asli atau batalkan.",
                "这类产品没有保修。请要求更换正式版处理器，否则放弃购买。"
            ),
        );
        return;
    }
    let isi = f!("{p}, {n} threads", "{p}, {n} utas", "{p}，{n} 线程");
    d.t(ISI, nama, Nilai::Info, isi, "");
}

fn isi_ram(d: &mut Daftar, info: &Info) {
    let dari_keping: u64 = info.keping.iter().map(|k| k.mb).sum();
    let gb = (dari_keping.max(info.ram_mb) as f64 / 1024.0).round() as u32;
    let mut isi = format!("{gb} GB");
    if let Some(k) = info.keping.first() {
        if !k.jenis.is_empty() {
            isi += &format!(" {}", k.jenis);
        }
        if k.mts_dipakai > 0 {
            isi += &format!(", {} MT/s", k.mts_dipakai);
        }
    }
    d.t(ISI, t!("Memory", "RAM", "内存"), Nilai::Info, isi, "");
    let nama = t!("Memory sticks", "Keping RAM", "内存条");
    let Some(a) = info.keping.first() else { return };
    if a.jenis.starts_with("LP") {
        return;
    }
    if info.keping.len() == 1 {
        d.t(
            ISI,
            nama,
            Nilai::Awas,
            t!("Only one stick", "Hanya satu keping", "只有一条"),
            t!(
                "Games run slower than with two sticks. Use this to negotiate.",
                "Game berjalan lebih lambat dibanding dua keping. Pakai untuk menawar.",
                "游戏性能不如双通道，可以此还价。"
            ),
        );
        return;
    }
    let sama = info
        .keping
        .iter()
        .all(|k| k.nomor == a.nomor && k.mb == a.mb);
    let rincian = info
        .keping
        .iter()
        .map(|k| {
            let pembuat = Some(k.pembuat.as_str())
                .filter(|p| !p.eq_ignore_ascii_case("unknown"))
                .unwrap_or_default();
            format!("{pembuat} {} {} GB", k.nomor, k.mb / 1024)
                .trim()
                .to_string()
        })
        .collect::<Vec<_>>()
        .join(" + ");
    if sama {
        d.t(ISI, nama, Nilai::Baik, rincian, "");
    } else {
        d.t(
            ISI,
            nama,
            Nilai::Awas,
            rincian,
            t!(
                "The sticks are mixed, not one kit. Ask which one was replaced.",
                "Kepingnya campuran, bukan satu paket. Tanyakan mana yang pernah diganti.",
                "内存条混搭，不是同一套装。请询问哪条更换过。"
            ),
        );
    }
}

fn isi_cakram(d: &mut Daftar, info: &Info) {
    for c in info.cakram.iter().filter(|c| !c.usb) {
        let jenis = match c.jenis {
            JenisCakram::Nvme => "SSD NVMe",
            JenisCakram::SsdSata => "SSD SATA",
            JenisCakram::Hdd => t!("hard disk", "harddisk", "机械硬盘"),
            JenisCakram::Lain => "",
        };
        let gb = ribuan(c.byte / 1_000_000_000);
        let isi = format!("{}, {gb} GB {jenis}", c.nama);
        d.t(
            ISI,
            t!("Storage", "Penyimpanan", "存储"),
            Nilai::Info,
            isi.trim(),
            "",
        );
    }
}

fn isi_vga(d: &mut Daftar, info: &Info) {
    let nama = t!("Graphics card", "VGA", "显卡");
    if info.vga.is_empty() {
        d.t(
            ISI,
            nama,
            Nilai::Awas,
            t!("Cannot be read", "Tidak terbaca", "无法读取"),
            t!(
                "Make sure the graphics driver is installed, then check again.",
                "Pastikan driver VGA terpasang, lalu periksa ulang.",
                "请确认已安装显卡驱动，然后重新检查。"
            ),
        );
        return;
    }
    for v in &info.vga {
        let mut isi = v.nama.clone();
        let merek = merek_kartu(v.merek);
        if !merek.is_empty() && !isi.contains(merek) {
            isi += &format!(", {merek}");
        }
        if v.vram_mb >= 1024 {
            isi += &format!(", {} GB", (v.vram_mb as f64 / 1024.0).round());
        }
        d.t(ISI, nama, Nilai::Info, isi, "");
    }
    let nama = t!("Graphics card authenticity", "Keaslian VGA", "显卡真伪");
    for v in info.vga.iter().filter(|v| v.pabrik == 0x10DE) {
        match (ciri_asli(&v.nama), v.inti, v.lebar_bit) {
            (Some((inti, bit)), Some(i), b) => {
                let n = ribuan(u64::from(i));
                let jalur = b
                    .map(|b| {
                        f!(
                            ", {b}-bit memory bus",
                            ", jalur memori {b}-bit",
                            "，显存位宽 {b}-bit"
                        )
                    })
                    .unwrap_or_default();
                let isi = f!("{n} cores{jalur}", "{n} inti{jalur}", "{n} 个核心{jalur}");
                if i == inti && b.is_none_or(|b| b == bit) {
                    d.t(ISI, nama, Nilai::Baik, isi, "");
                } else {
                    let n = ribuan(u64::from(inti));
                    d.t(
                        ISI,
                        nama,
                        Nilai::Bahaya,
                        isi,
                        f!(
                            "A genuine one has {n} cores and a {bit}-bit bus. This is probably a fake card with a changed name.",
                            "Yang asli punya {n} inti dan jalur {bit}-bit. Kemungkinan kartu palsu yang namanya diubah.",
                            "正品有 {n} 个核心和 {bit}-bit 位宽。这很可能是改名的假显卡。"
                        ),
                    );
                }
            }
            (_, None, _) => d.t(
                ISI,
                nama,
                Nilai::Awas,
                t!("Cannot be checked", "Tidak bisa diperiksa", "无法检查"),
                t!(
                    "The NVIDIA driver is not installed properly. Ask the seller to install it, then check again.",
                    "Driver NVIDIA belum terpasang benar. Minta penjual memasangnya, lalu periksa ulang.",
                    "NVIDIA 驱动未正确安装。请卖家安装后重新检查。"
                ),
            ),
            _ => {}
        }
    }
}

fn isi_monitor(d: &mut Daftar, info: &Info) {
    for m in &info.monitor {
        let mut isi = m.nama.clone();
        if let Some(i) = m.inci {
            let n = desimal(f64::from(i));
            isi += &f!(" {n} inch", " {n} inci", " {n} 英寸");
        }
        if m.lebar > 0 {
            isi += &format!(", {}x{}", m.lebar, m.tinggi);
        }
        if m.hz_maks > 0 {
            let hz = m.hz_maks;
            isi += &f!(", up to {hz} Hz", ", maksimal {hz} Hz", "，最高 {hz} Hz");
        }
        if let Some(n) = m.tahun {
            isi += &f!(", made in {n}", ", buatan {n}", "，{n} 年制造");
        }
        let kurang = m.hz > 0 && m.hz + 3 < m.hz_maks;
        let n = m.hz;
        let saran = if kurang {
            f!(
                "It now runs at {n} Hz. Raise it in the display settings.",
                "Sekarang berjalan di {n} Hz. Naikkan lewat pengaturan tampilan.",
                "当前为 {n} Hz，可在显示设置中调高。"
            )
        } else {
            String::new()
        };
        d.t(
            ISI,
            t!("Monitor", "Monitor", "显示器"),
            Nilai::Info,
            isi,
            saran,
        );
    }
}

fn lewat_kms(kanal: &str) -> bool {
    kanal.trim().eq_ignore_ascii_case("Volume:GVLK")
}

const BIOS_LAMA: i64 = 3 * 365;

fn isi_bios(d: &mut Daftar, info: &Info) {
    if !info.papan.is_empty() {
        let nama = t!("Motherboard", "Motherboard", "主板");
        d.t(ISI, nama, Nilai::Info, info.papan.clone(), "");
    }
    if !info.bios.is_empty() {
        let saran = match info.bios_umur_hari {
            Some(h) if h >= BIOS_LAMA => {
                let n = h / 365;
                f!(
                    "This version is {n} years old. See if the motherboard maker's website has a newer one.",
                    "Versi ini sudah {n} tahun. Lihat apakah ada versi baru di situs pembuat motherboard-nya.",
                    "此版本已有 {n} 年。请到主板厂商网站查看是否有新版本。"
                )
            }
            _ => String::new(),
        };
        d.t(ISI, "BIOS", Nilai::Info, info.bios.clone(), saran);
    }
    if let Some(uefi) = info.uefi {
        let (isi, saran) = if uefi {
            ("UEFI", "")
        } else {
            (
                t!("Legacy", "Legacy (lama)", "Legacy（旧式）"),
                t!(
                    "Windows 11 and some online games need UEFI. Switching may mean reinstalling Windows.",
                    "Windows 11 dan sebagian game online perlu UEFI. Menggantinya bisa berarti pasang ulang Windows.",
                    "Windows 11 和部分网络游戏需要 UEFI。切换后可能要重装 Windows。"
                ),
            )
        };
        let nama = t!("BIOS mode", "Mode BIOS", "BIOS 模式");
        d.t(ISI, nama, Nilai::Info, isi, saran);
    }
    if let Some(nyala) = info.secure_boot.filter(|_| info.uefi != Some(false)) {
        let (isi, saran) = if nyala {
            (t!("On", "Menyala", "已开启"), "")
        } else {
            (
                t!("Off", "Mati", "已关闭"),
                t!(
                    "Some online games need it. It can usually be turned on in the BIOS.",
                    "Sebagian game online memerlukannya. Biasanya bisa dinyalakan di BIOS.",
                    "部分网络游戏需要它，通常可在 BIOS 中开启。"
                ),
            )
        };
        d.t(ISI, "Secure Boot", Nilai::Info, isi, saran);
    }
    if let Some(tpm) = info.tpm {
        let (isi, saran) = match tpm {
            Tpm::Versi(1) => (
                "1.2".to_string(),
                t!(
                    "Windows 11 needs version 2.0.",
                    "Windows 11 perlu versi 2.0.",
                    "Windows 11 需要 2.0 版本。"
                ),
            ),
            Tpm::Versi(n) => (format!("{n}.0"), ""),
            Tpm::Tidak => (
                t!("Not found", "Tidak ditemukan", "未找到").to_string(),
                t!(
                    "Windows 11 and some online games need TPM 2.0. It may only be turned off in the BIOS.",
                    "Windows 11 dan sebagian game online perlu TPM 2.0. Bisa jadi hanya dimatikan di BIOS.",
                    "Windows 11 和部分网络游戏需要 TPM 2.0。它可能只是在 BIOS 中被关闭。"
                ),
            ),
        };
        d.t(ISI, "TPM", Nilai::Info, isi, saran);
    }
}

fn isi_lain(d: &mut Daftar, info: &Info) {
    for (nama, isi) in [
        (t!("Network", "Jaringan", "网络"), info.jaringan.join(", ")),
        (t!("System", "Sistem", "系统"), info.sistem.clone()),
    ] {
        if !isi.is_empty() {
            d.t(ISI, nama, Nilai::Info, isi, "");
        }
    }
}

fn sehat_cakram(d: &mut Daftar, info: &Info) {
    for c in info.cakram.iter().filter(|c| !c.usb) {
        let nama = {
            let n = &c.nama;
            f!("Condition of {n}", "Kondisi {n}", "{n} 的状况")
        };
        let Some(k) = &c.sehat else {
            d.t(
                SEHAT,
                nama,
                Nilai::Belum,
                t!("Not read yet", "Belum terbaca", "尚未读取"),
                if info.admin {
                    t!(
                        "Check it with a disk tool such as CrystalDiskInfo.",
                        "Periksa dengan alat lain seperti CrystalDiskInfo.",
                        "请用 CrystalDiskInfo 等工具检查。"
                    )
                } else {
                    t!(
                        "Press Open as administrator, then check again.",
                        "Tekan Buka sebagai administrator, lalu periksa ulang.",
                        "点击“以管理员身份打开”，然后重新检查。"
                    )
                },
            );
            continue;
        };
        let mut isi = Vec::new();
        if let Some(p) = k.terpakai_persen {
            let n = 100u32.saturating_sub(p);
            isi.push(f!("{n}% life left", "Sisa umur {n}%", "剩余寿命 {n}%"));
        }
        if let Some(j) = k.jam_nyala {
            let n = ribuan(j);
            isi.push(f!("on for {n} hours", "menyala {n} jam", "通电 {n} 小时"));
        }
        if let Some(x) = k.ditulis_tb {
            let n = desimal(x);
            isi.push(f!(
                "{n} TB written",
                "sudah ditulis {n} TB",
                "已写入 {n} TB"
            ));
        }
        if let Some(s) = k.suhu {
            isi.push(format!("{s} °C"));
        }
        let isi = if isi.is_empty() {
            t!(
                "No failure reported",
                "Tidak melaporkan kerusakan",
                "未报告故障"
            )
            .to_string()
        } else {
            isi.join(", ")
        };
        let galat = k.galat_media.unwrap_or(0);
        let habis = k.cadangan.is_some_and(|(sisa, batas)| sisa < batas);
        let pakai = k.terpakai_persen.unwrap_or(0);
        let (nilai, saran) = if k.peringatan || habis || pakai >= 90 {
            (
                Nilai::Bahaya,
                t!("This SSD reports that it is close to failing. Ask for a new one or a lower price.", "SSD ini melaporkan dirinya hampir rusak. Minta diganti baru atau potong harga.", "该固态硬盘报告即将损坏。请要求更换新盘或降价。")
                    .to_string(),
            )
        } else if galat > 0 {
            (Nilai::Awas, {
                let n = ribuan(galat);
                f!(
                    "It recorded {n} data errors. Ask for a discount worth a new SSD.",
                    "Pernah ada {n} kerusakan data. Minta potongan seharga SSD baru.",
                    "曾出现 {n} 次数据错误。请要求减去一块新固态硬盘的价钱。"
                )
            })
        } else if pakai >= 40 {
            (
                Nilai::Awas,
                t!(
                    "Heavily used. Use this to negotiate.",
                    "Sudah banyak terpakai. Pakai untuk menawar.",
                    "使用较多，可以此还价。"
                )
                .into(),
            )
        } else {
            (Nilai::Baik, String::new())
        };
        d.t(SEHAT, nama, nilai, isi, saran);
    }
}

fn sehat_riwayat(d: &mut Daftar, info: &Info) {
    let r = &info.riwayat;
    if !r.didukung {
        d.t(
            SEHAT,
            t!(
                "System error log",
                "Catatan kerusakan sistem",
                "系统错误日志"
            ),
            Nilai::Info,
            t!(
                "Not available on this system",
                "Tidak tersedia di sistem ini",
                "此系统不支持"
            ),
            "",
        );
        return;
    }
    if !r.terbaca {
        d.t(
            SEHAT,
            t!(
                "System error log",
                "Catatan kerusakan sistem",
                "系统错误日志"
            ),
            Nilai::Awas,
            t!("Cannot be read", "Tidak bisa dibaca", "无法读取"),
            t!(
                "Ask whether the computer ever shut down by itself or showed a blue screen.",
                "Tanyakan apakah komputer pernah mati sendiri atau layar biru.",
                "请询问电脑是否曾自动关机或蓝屏。"
            ),
        );
    } else {
        let baris: [(&str, Option<u32>, u32, &str); 5] = [
            (
                t!("Sudden shutdowns", "Mati mendadak", "突然断电"),
                r.mati_mendadak,
                4,
                t!(
                    "Could be a power cut, a weak power supply or overheating. Ask why.",
                    "Bisa karena listrik padam, bisa juga PSU lemah atau kepanasan. Tanyakan sebabnya.",
                    "可能是停电，也可能是电源不足或过热。请询问原因。"
                ),
            ),
            (
                t!("Blue screens", "Layar biru", "蓝屏"),
                r.layar_biru,
                1,
                t!(
                    "Ask for the cause and what was replaced.",
                    "Tanyakan sebabnya dan apa yang sudah diganti.",
                    "请询问原因以及更换过什么。"
                ),
            ),
            (
                t!(
                    "Processor, memory or motherboard errors",
                    "Kesalahan prosesor, RAM, atau motherboard",
                    "处理器、内存或主板错误"
                ),
                r.galat_perangkat,
                1,
                t!(
                    "The system recorded a faulty part. Run the Full check before paying.",
                    "Sistem mencatat komponen yang bermasalah. Jalankan Cek lengkap sebelum membayar.",
                    "系统记录到硬件故障。付款前请运行“全面检查”。"
                ),
            ),
            (
                t!("SSD errors", "Kesalahan SSD", "固态硬盘错误"),
                r.galat_cakram,
                3,
                t!(
                    "The SSD or its cable had a problem before.",
                    "SSD atau kabelnya pernah bermasalah.",
                    "固态硬盘或其连接线曾出现问题。"
                ),
            ),
            (
                t!(
                    "Graphics card stopped responding",
                    "VGA berhenti merespons",
                    "显卡停止响应"
                ),
                r.galat_vga,
                3,
                t!(
                    "The graphics card or its driver had a problem before. Look closely at the load test result.",
                    "VGA atau drivernya pernah bermasalah. Perhatikan hasil uji beban VGA.",
                    "显卡或驱动曾出现问题。请留意显卡压力测试结果。"
                ),
            ),
        ];
        for (nama, n, batas, saran) in baris {
            let Some(n) = n else { continue };
            let nilai = match n {
                0 => Nilai::Baik,
                n if n < batas => Nilai::Info,
                _ => Nilai::Awas,
            };
            let isi = if n == 0 {
                t!(
                    "None in the last 90 days",
                    "Tidak ada dalam 90 hari",
                    "最近 90 天内没有"
                )
                .to_string()
            } else {
                f!(
                    "{n}x in the last 90 days",
                    "{n} kali dalam 90 hari",
                    "最近 90 天内 {n} 次"
                )
            };
            d.t(SEHAT, nama, nilai, isi, if n == 0 { "" } else { saran });
        }
    }
    let umur = match (info.sistem_umur_hari, r.log_mulai_hari) {
        (Some(a), Some(b)) => Some(a.min(b)),
        (a, b) => a.or(b),
    };
    if let Some(h) = umur.filter(|h| *h < 14) {
        d.t(
            SEHAT,
            t!("Age of the system log", "Umur catatan sistem", "系统日志时长"),
            Nilai::Awas,
            f!("Only {h} days", "Baru {h} hari", "仅 {h} 天"),
            t!("The system was just installed or its log was just cleared, so past errors are not visible. Rely on the Full check.", "Sistem baru dipasang atau catatannya baru dihapus, jadi riwayat kerusakan belum terlihat. Andalkan Cek lengkap.", "系统刚重装或日志刚被清除，看不到过去的故障。请以“全面检查”为准。"),
        );
    }
    match info.windows_aktif {
        Some(true) if info.windows_kanal.iter().any(|k| lewat_kms(k)) => d.t(
            SEHAT,
            t!("Windows license", "Lisensi Windows", "Windows 许可证"),
            Nilai::Awas,
            t!(
                "Activated with a company volume license (KMS)",
                "Aktif dengan lisensi volume perusahaan (KMS)",
                "通过企业批量许可（KMS）激活"
            ),
            t!(
                "Normal on an office computer. On a home computer it is usually not an official license, so ask for proof of purchase.",
                "Wajar di komputer kantor. Di komputer rumahan biasanya bukan lisensi resmi, jadi minta bukti belinya.",
                "办公电脑这样很正常；家用电脑通常不是正版许可，请索要购买凭证。"
            ),
        ),
        Some(true) => d.t(
            SEHAT,
            t!("Windows license", "Lisensi Windows", "Windows 许可证"),
            Nilai::Baik,
            t!("Activated", "Aktif", "已激活"),
            "",
        ),
        Some(false) => d.t(
            SEHAT,
            t!("Windows license", "Lisensi Windows", "Windows 许可证"),
            Nilai::Info,
            t!("Not activated", "Belum aktif", "未激活"),
            t!(
                "Set aside money for a license if you need one.",
                "Siapkan biaya lisensi bila perlu.",
                "如有需要，请预留许可证费用。"
            ),
        ),
        None => {}
    }
}

fn beban_vga(d: &mut Daftar, nama: &str, nama_vga: &str, uji: &Uji<HasilVga>, penuh: bool) {
    let h = match uji {
        Uji::Belum => {
            d.t(
                BEBAN,
                nama,
                Nilai::Belum,
                t!("Not tested", "Belum diuji", "未测试"),
                "",
            );
            return;
        }
        Uji::Gagal(p) => {
            d.t(
                BEBAN,
                nama,
                Nilai::Bahaya,
                p.teks(),
                t!("The graphics card could not finish the test. Do not pay until the cause is clear.", "VGA tidak sanggup menyelesaikan uji. Jangan dibayar sebelum jelas sebabnya.", "显卡无法完成测试。原因查明前不要付款。"),
            );
            return;
        }
        Uji::Selesai(h) => h,
    };
    let mut isi = vec![{
        let n = (h.detik as f64 / 60.0).round().max(1.0);
        f!("{n} min", "{n} menit", "{n} 分钟")
    }];
    if let Some(s) = h.suhu_maks {
        isi.push(f!("peak {s} °C", "suhu tertinggi {s} °C", "最高 {s} °C"));
    }
    if let Some(w) = h.watt_maks {
        isi.push(f!("card power {w} W", "daya VGA {w} W", "显卡功耗 {w} W"));
    }
    let panas = h.suhu_maks.unwrap_or(0);
    let (nilai, saran) = if h.galat > 0 {
        (Nilai::Bahaya, {
            let n = ribuan(h.galat);
            f!(
                "{n} wrong calculations. The graphics card is faulty or unstable.",
                "Ada {n} hitungan salah. VGA rusak atau tidak stabil.",
                "有 {n} 次计算错误。显卡损坏或不稳定。"
            )
        })
    } else if h.rem_listrik {
        (
            Nilai::Bahaya,
            t!("The graphics card slowed down because it lacks power. Check the power supply and its cable.", "VGA mengerem karena listriknya kurang. Periksa PSU dan kabel daya VGA.", "显卡因供电不足而降速。请检查电源和显卡供电线。").into(),
        )
    } else if panas >= 88 || h.rem_panas {
        (
            Nilai::Awas,
            t!("The graphics card overheats, usually from dust, dry paste or a dead fan. Use this to negotiate.", "VGA kepanasan. Biasanya karena debu, pasta kering, atau kipas mati. Pakai untuk menawar.", "显卡过热，通常是积灰、硅脂干涸或风扇故障。可以此还价。").into(),
        )
    } else if panas >= 83 {
        (
            Nilai::Awas,
            t!(
                "Rather hot. Check for dust and the fans.",
                "Agak panas. Periksa debu dan kipasnya.",
                "温度偏高，请检查灰尘和风扇。"
            )
            .into(),
        )
    } else {
        (Nilai::Baik, String::new())
    };
    d.t(BEBAN, nama, nilai, isi.join(", "), saran);
    if penuh {
        return;
    }
    if h.vram_mb > 0 {
        let isi = {
            let n = ribuan(h.vram_mb);
            f!("{n} MB tested", "{n} MB diuji", "已测试 {n} MB")
        };
        if h.vram_galat > 0 {
            d.t(
                BEBAN,
                t!("Graphics memory contents", "Isi memori VGA", "显存读写"),
                Nilai::Bahaya,
                isi,
                {
                    let n = ribuan(h.vram_galat);
                    f!(
                        "{n} values changed by themselves. The graphics memory is faulty.",
                        "{n} data berubah sendiri. Memori VGA rusak.",
                        "有 {n} 处数据自行改变，显存已损坏。"
                    )
                },
            );
        } else {
            d.t(
                BEBAN,
                t!("Graphics memory contents", "Isi memori VGA", "显存读写"),
                Nilai::Baik,
                isi,
                "",
            );
        }
    } else {
        d.t(
            BEBAN,
            t!("Graphics memory contents", "Isi memori VGA", "显存读写"),
            Nilai::Belum,
            t!("Not tested", "Belum diuji", "未测试"),
            "",
        );
    }
    if let Some((gen_, lebar, maks)) = h.jalur {
        let isi = format!("PCIe {gen_}.0 x{lebar}");
        let maks = maks.min(lebar_pabrik(nama_vga));
        if lebar < maks {
            d.t(
                BEBAN,
                t!("Graphics card connection", "Sambungan VGA", "显卡连接"),
                Nilai::Awas,
                isi,
                f!(
                    "It should be x{maks}. The card is not seated well or the slot is faulty.",
                    "Seharusnya x{maks}. VGA kurang rapat atau slotnya bermasalah.",
                    "应为 x{maks}。显卡未插紧或插槽有问题。"
                ),
            );
        } else {
            d.t(
                BEBAN,
                t!("Graphics card connection", "Sambungan VGA", "显卡连接"),
                Nilai::Baik,
                isi,
                "",
            );
        }
    }
}

fn beban(d: &mut Daftar, info: &Info, h: &HasilUji) {
    match &h.cpu {
        Uji::Belum => d.t(
            BEBAN,
            t!("Processor", "Prosesor", "处理器"),
            Nilai::Belum,
            t!("Not tested", "Belum diuji", "未测试"),
            "",
        ),
        Uji::Gagal(p) => d.t(
            BEBAN,
            t!("Processor", "Prosesor", "处理器"),
            Nilai::Bahaya,
            p.teks(),
            "",
        ),
        Uji::Selesai(c) => {
            let isi = {
                let (n, p) = (
                    (c.detik as f64 / 60.0).round().max(1.0),
                    c.turun_persen.round(),
                );
                f!(
                    "{n} min, speed dropped {p}%",
                    "{n} menit, kecepatan turun {p}%",
                    "{n} 分钟，速度下降 {p}%"
                )
            };
            let (nilai, saran) = if c.galat > 0 {
                (Nilai::Bahaya, {
                    let n = ribuan(c.galat);
                    f!(
                        "{n} wrong calculations. The processor, memory or motherboard is unstable.",
                        "Ada {n} hitungan salah. Prosesor, RAM, atau motherboard tidak stabil.",
                        "有 {n} 次计算错误。处理器、内存或主板不稳定。"
                    )
                })
            } else if c.turun_persen > 40.0 {
                (
                    Nilai::Awas,
                    t!(
                        "It dropped too much. The processor cooler is probably too weak.",
                        "Turun terlalu banyak. Pendingin prosesor kemungkinan kurang.",
                        "降幅过大，处理器散热可能不足。"
                    )
                    .into(),
                )
            } else {
                (Nilai::Baik, String::new())
            };
            d.t(
                BEBAN,
                t!("Processor", "Prosesor", "处理器"),
                nilai,
                isi,
                saran,
            );
        }
    }
    match &h.ram {
        Uji::Belum => d.t(
            BEBAN,
            t!("Memory contents", "Isi RAM", "内存读写"),
            Nilai::Belum,
            t!("Not tested", "Belum diuji", "未测试"),
            "",
        ),
        Uji::Gagal(p) => d.t(
            BEBAN,
            t!("Memory contents", "Isi RAM", "内存读写"),
            Nilai::Belum,
            p.teks(),
            t!(
                "Close other apps, then try again.",
                "Tutup aplikasi lain, lalu ulangi.",
                "请关闭其他程序后重试。"
            ),
        ),
        Uji::Selesai(r) => {
            let gb = |mb: u64| desimal(mb as f64 / 1024.0);
            let isi = {
                let (x, y, n) = (gb(r.mb), gb(info.ram_mb), r.putaran);
                f!(
                    "{x} of {y} GB tested, passes: {n}",
                    "{x} dari {y} GB diuji, {n} putaran",
                    "已测试 {x} / {y} GB，{n} 轮"
                )
            };
            if r.galat > 0 {
                d.t(
                    BEBAN,
                    t!("Memory contents", "Isi RAM", "内存读写"),
                    Nilai::Bahaya,
                    isi,
                    { let n = ribuan(r.galat); f!("{n} values changed by themselves. The memory is faulty or set too fast.", "{n} data berubah sendiri. RAM rusak atau setelannya terlalu tinggi.", "有 {n} 处数据自行改变。内存损坏或频率设置过高。") },
                );
            } else if r.mb * 100 < info.ram_mb * 60 {
                d.t(
                    BEBAN,
                    t!("Memory contents", "Isi RAM", "内存读写"),
                    Nilai::Belum,
                    isi,
                    t!("Too little to call it healthy. Restart the computer, open no other apps, then check again.", "Terlalu sedikit untuk disebut sehat. Nyalakan ulang komputer, jangan buka aplikasi lain, lalu periksa ulang.", "测试量太少，无法判断是否正常。请重启电脑，不要打开其他程序，再重新检查。"),
                );
            } else {
                d.t(
                    BEBAN,
                    t!("Memory contents", "Isi RAM", "内存读写"),
                    Nilai::Baik,
                    isi,
                    "",
                );
            }
        }
    }
    match &h.ssd {
        Uji::Belum => d.t(
            BEBAN,
            t!("SSD speed", "Kecepatan SSD", "固态硬盘速度"),
            Nilai::Belum,
            t!("Not tested", "Belum diuji", "未测试"),
            "",
        ),
        Uji::Gagal(p) => d.t(
            BEBAN,
            t!("SSD speed", "Kecepatan SSD", "固态硬盘速度"),
            Nilai::Belum,
            p.teks(),
            t!(
                "Free up space on the SSD, then try again.",
                "Kosongkan ruang di SSD, lalu ulangi.",
                "请清理固态硬盘空间后重试。"
            ),
        ),
        Uji::Selesai(s) => {
            let isi = {
                let (x, y) = (ribuan(s.baca_mbs as u64), ribuan(s.tulis_mbs as u64));
                f!(
                    "Read {x} MB/s, write {y} MB/s",
                    "Baca {x} MB/s, tulis {y} MB/s",
                    "读取 {x} MB/s，写入 {y} MB/s"
                )
            };
            let nvme = info
                .cakram
                .iter()
                .any(|c| c.sistem && c.jenis == JenisCakram::Nvme);
            let batas = if nvme { 1000.0 } else { 250.0 };
            if s.galat > 0 {
                d.t(
                    BEBAN,
                    t!("SSD speed", "Kecepatan SSD", "固态硬盘速度"),
                    Nilai::Bahaya,
                    isi,
                    t!(
                        "The data read differs from the data written. The SSD is faulty.",
                        "Data yang dibaca tidak sama dengan yang ditulis. SSD rusak.",
                        "读取的数据与写入的不一致，固态硬盘已损坏。"
                    ),
                );
            } else if s.baca_mbs < batas {
                d.t(
                    BEBAN,
                    t!("SSD speed", "Kecepatan SSD", "固态硬盘速度"),
                    Nilai::Awas,
                    isi,
                    t!(
                        "Far below normal for its type. Use this to negotiate.",
                        "Jauh di bawah wajar untuk jenisnya. Pakai untuk menawar.",
                        "远低于同类产品的正常水平，可以此还价。"
                    ),
                );
            } else {
                d.t(
                    BEBAN,
                    t!("SSD speed", "Kecepatan SSD", "固态硬盘速度"),
                    Nilai::Baik,
                    isi,
                    "",
                );
            }
        }
    }
    let vga = vga_utama(info).map_or("", |v| v.nama.as_str());
    beban_vga(d, t!("Graphics card", "VGA", "显卡"), vga, &h.vga, false);
    beban_vga(
        d,
        t!(
            "Everything at once (power supply)",
            "Semua sekaligus (kekuatan PSU)",
            "同时满载（电源能力）"
        ),
        vga,
        &h.penuh,
        true,
    );
}

pub fn periksa(
    info: &Info,
    hasil: &HasilUji,
    jawab: &[Jawab; MATA],
    terputus: Option<Tahap>,
) -> Vec<Temuan> {
    let mut d = Daftar(Vec::new());
    isi_prosesor(&mut d, info);
    isi_ram(&mut d, info);
    isi_cakram(&mut d, info);
    isi_vga(&mut d, info);
    isi_monitor(&mut d, info);
    isi_bios(&mut d, info);
    isi_lain(&mut d, info);
    sehat_cakram(&mut d, info);
    sehat_riwayat(&mut d, info);
    if let Some(tahap) = terputus.map(Tahap::nama) {
        d.t(
            BEBAN,
            t!("Check interrupted", "Pemeriksaan terputus", "检查中断"),
            Nilai::Bahaya,
            f!("Stopped suddenly at “{tahap}”", "Berhenti mendadak di tahap “{tahap}”", "在“{tahap}”阶段突然中断"),
            t!("If the computer shut down by itself, the power supply, memory or cooling is faulty. Do not pay.", "Kalau komputernya mati sendiri, PSU, RAM, atau pendinginnya bermasalah. Jangan dibayar.", "如果电脑自动关机，说明电源、内存或散热有问题。不要付款。"),
        );
    }
    beban(&mut d, info, hasil);
    for (n, ((nama, cara), j)) in mata().into_iter().zip(jawab).enumerate() {
        let (nilai, isi) = match j {
            Jawab::Belum => (Nilai::Belum, t!("Not checked", "Belum dicek", "未检查")),
            Jawab::Baik => (Nilai::Baik, t!("Good", "Baik", "正常")),
            Jawab::Bermasalah => (Nilai::Awas, t!("Problem", "Bermasalah", "有问题")),
        };
        let saran = if *j == Jawab::Belum { cara } else { "" };
        d.t(DILIHAT, nama, nilai, isi, saran);
        if let Some(akhir) = d.0.last_mut() {
            akhir.mata = Some(n);
        }
    }
    d.0
}

pub fn putuskan(temuan: &[Temuan]) -> Putusan {
    let ada = |n: Nilai| temuan.iter().any(|t| t.nilai == n);
    if ada(Nilai::Bahaya) {
        Putusan::Masalah
    } else if ada(Nilai::Awas) {
        Putusan::Perhatikan
    } else if ada(Nilai::Belum) {
        Putusan::BelumLengkap
    } else {
        Putusan::Sehat
    }
}

impl Putusan {
    pub fn judul(self) -> &'static str {
        match self {
            Self::Sehat => t!("Healthy", "Sehat", "状况良好"),
            Self::BelumLengkap => t!(
                "No problems so far, but not finished",
                "Belum ada masalah, tapi belum lengkap",
                "目前没有问题，但尚未检查完"
            ),
            Self::Perhatikan => t!(
                "Some things need attention",
                "Ada yang perlu diperhatikan",
                "有些地方需要注意"
            ),
            Self::Masalah => t!("Serious problem found", "Ada masalah berat", "发现严重问题"),
        }
    }
}

pub fn ringkas(temuan: &[Temuan]) -> String {
    let hitung = |n: Nilai| temuan.iter().filter(|t| t.nilai == n).count();
    let mut bagian = Vec::new();
    for (n, nama) in [
        (
            hitung(Nilai::Bahaya),
            t!("serious", "masalah berat", "个严重问题"),
        ),
        (
            hitung(Nilai::Awas),
            t!("need attention", "perlu diperhatikan", "项需注意"),
        ),
        (
            hitung(Nilai::Belum),
            t!("not checked", "belum dicek", "项未检查"),
        ),
        (hitung(Nilai::Baik), t!("good", "baik", "项正常")),
    ] {
        if n > 0 {
            bagian.push(format!("{n} {nama}"));
        }
    }
    bagian.join(" · ")
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::bahasa::{self, Bahasa, SEMUA};
    use crate::contoh;

    fn semua_baik() -> [Jawab; MATA] {
        bahasa::pasang(Bahasa::Id);
        [Jawab::Baik; MATA]
    }

    fn nilai_dari(t: &[Temuan], nama: &str) -> Nilai {
        t.iter()
            .find(|x| x.nama == nama)
            .unwrap_or_else(|| panic!("{nama} tidak ada"))
            .nilai
    }

    fn jalankan(info: &Info) -> Vec<Temuan> {
        periksa(info, &contoh::hasil(), &semua_baik(), None)
    }

    #[test]
    fn komputer_sesuai_iklan_layak() {
        let t = jalankan(&contoh::info());
        let buruk: Vec<_> = t.iter().filter(|x| x.nilai >= Nilai::Belum).collect();
        assert!(buruk.is_empty(), "{buruk:#?}");
        assert_eq!(putuskan(&t), Putusan::Sehat);
    }

    #[test]
    fn belum_diuji_tidak_pernah_layak() {
        let t = periksa(&contoh::info(), &HasilUji::default(), &semua_baik(), None);
        assert_eq!(putuskan(&t), Putusan::BelumLengkap);
        let t = periksa(&contoh::info(), &contoh::hasil(), &Default::default(), None);
        assert_eq!(putuskan(&t), Putusan::BelumLengkap);
    }

    #[test]
    fn prosesor_sampel_dan_vga_palsu() {
        semua_baik();
        let mut i = contoh::info();
        i.prosesor = "Genuine Intel(R) 0000".into();
        assert_eq!(nilai_dari(&jalankan(&i), "Prosesor"), Nilai::Bahaya);
        let mut i = contoh::info();
        i.vga[0].inti = Some(1408);
        assert_eq!(nilai_dari(&jalankan(&i), "Keaslian VGA"), Nilai::Bahaya);
        i.vga[0].inti = None;
        assert_eq!(nilai_dari(&jalankan(&i), "Keaslian VGA"), Nilai::Awas);
    }

    #[test]
    fn keping_ram_tunggal_dan_campuran() {
        let mut i = contoh::info();
        i.keping[1].nomor = "LAIN".into();
        assert_eq!(nilai_dari(&jalankan(&i), "Keping RAM"), Nilai::Awas);
        i.keping.pop();
        assert_eq!(nilai_dari(&jalankan(&i), "Keping RAM"), Nilai::Awas);
        i.keping.clear();
        assert!(jalankan(&i).iter().all(|t| t.nama != "Keping RAM"));
    }

    #[test]
    fn terputus_selalu_jangan() {
        let t = periksa(
            &contoh::info(),
            &contoh::hasil(),
            &semua_baik(),
            Some(Tahap::Vga),
        );
        assert_eq!(putuskan(&t), Putusan::Masalah);
    }

    #[test]
    fn ram_teruji_sedikit_bukan_baik() {
        let mut h = contoh::hasil();
        h.ram = Uji::Selesai(crate::data::HasilRam {
            mb: 1216,
            putaran: 144,
            ..Default::default()
        });
        let t = periksa(&contoh::info(), &h, &semua_baik(), None);
        assert_eq!(nilai_dari(&t, "Isi RAM"), Nilai::Belum);
        assert_eq!(putuskan(&t), Putusan::BelumLengkap);
    }

    #[test]
    fn jalur_vga_menurut_kartunya() {
        for (nama, jalur, nilai) in [
            ("NVIDIA GeForce RTX 5060", (5, 8, 16), Nilai::Baik),
            ("NVIDIA GeForce RTX 5060", (5, 4, 16), Nilai::Awas),
            ("NVIDIA GeForce RTX 5070", (5, 8, 16), Nilai::Awas),
            ("NVIDIA GeForce RTX 5070", (5, 16, 16), Nilai::Baik),
        ] {
            let mut i = contoh::info();
            i.vga[0].nama = nama.into();
            let mut h = contoh::hasil();
            if let Uji::Selesai(v) = &mut h.vga {
                v.jalur = Some(jalur);
            }
            let t = periksa(&i, &h, &semua_baik(), None);
            assert_eq!(nilai_dari(&t, "Sambungan VGA"), nilai, "{nama} {jalur:?}");
        }
    }

    #[test]
    fn lisensi_windows_menurut_kanalnya() {
        for (aktif, kanal, nilai) in [
            (true, vec!["Volume:GVLK"], Nilai::Awas),
            (true, vec!["Retail", "Volume:GVLK"], Nilai::Awas),
            (true, vec!["Volume:MAK"], Nilai::Baik),
            (true, vec!["OEM:DM"], Nilai::Baik),
            (true, vec!["Retail"], Nilai::Baik),
            (true, vec![], Nilai::Baik),
            (false, vec!["Volume:GVLK"], Nilai::Info),
        ] {
            let mut i = contoh::info();
            i.windows_aktif = Some(aktif);
            i.windows_kanal = kanal.iter().map(|k| k.to_string()).collect();
            let t = jalankan(&i);
            assert_eq!(
                nilai_dari(&t, "Lisensi Windows"),
                nilai,
                "{aktif} {kanal:?}"
            );
        }
        let mut i = contoh::info();
        i.windows_aktif = None;
        i.windows_kanal = vec!["Volume:GVLK".into()];
        assert!(jalankan(&i).iter().all(|t| t.nama != "Lisensi Windows"));
    }

    #[test]
    fn bios_hanya_memberi_catatan() {
        let baris = |i: &Info, nama: &str| {
            jalankan(i)
                .into_iter()
                .find(|t| t.nama == nama)
                .map(|t| (t.isi, !t.saran.is_empty()))
        };
        let ada = |isi: &str, saran: bool| Some((isi.to_string(), saran));
        let mut i = contoh::info();
        assert_eq!(baris(&i, "Mode BIOS"), ada("UEFI", false));
        assert_eq!(baris(&i, "Secure Boot"), ada("Menyala", false));
        assert_eq!(baris(&i, "TPM"), ada("2.0", false));
        assert_eq!(baris(&i, "BIOS"), ada(&i.bios, false));
        i.bios_umur_hari = Some(BIOS_LAMA - 1);
        assert_eq!(baris(&i, "BIOS"), ada(&i.bios, false));
        i.bios_umur_hari = Some(BIOS_LAMA);
        assert_eq!(baris(&i, "BIOS"), ada(&i.bios, true));
        i.secure_boot = Some(false);
        i.tpm = Some(Tpm::Versi(1));
        assert_eq!(baris(&i, "Secure Boot"), ada("Mati", true));
        assert_eq!(baris(&i, "TPM"), ada("1.2", true));
        i.uefi = Some(false);
        i.tpm = Some(Tpm::Tidak);
        assert_eq!(baris(&i, "Mode BIOS"), ada("Legacy (lama)", true));
        assert_eq!(baris(&i, "Secure Boot"), None);
        assert_eq!(baris(&i, "TPM"), ada("Tidak ditemukan", true));
        assert_eq!(putuskan(&jalankan(&i)), Putusan::Sehat);
        i.uefi = None;
        i.secure_boot = None;
        i.tpm = None;
        for nama in ["Mode BIOS", "Secure Boot", "TPM"] {
            assert_eq!(baris(&i, nama), None);
        }
    }

    #[test]
    fn galat_beban() {
        let mut h = contoh::hasil();
        h.ram = Uji::Selesai(crate::data::HasilRam {
            galat: 1,
            ..Default::default()
        });
        let t = periksa(&contoh::info(), &h, &semua_baik(), None);
        assert_eq!(putuskan(&t), Putusan::Masalah);
    }

    #[test]
    fn info_kosong_tidak_macet_dan_tidak_layak() {
        let t = jalankan(&Info::default());
        assert_ne!(putuskan(&t), Putusan::Sehat);
    }

    #[test]
    fn putusan_sama_di_semua_bahasa() {
        let mut rusak = contoh::info();
        rusak.vga[0].inti = Some(1408);
        rusak.cakram[0].byte = 512_110_190_592;
        rusak.cakram[0].sehat = None;
        rusak.monitor[0].hz_maks = 144;
        rusak.windows_kanal = vec!["Volume:GVLK".into()];
        rusak.bios_umur_hari = Some(2000);
        rusak.uefi = Some(false);
        rusak.tpm = Some(Tpm::Tidak);
        for info in [contoh::info(), rusak, Info::default()] {
            let semua: Vec<_> = SEMUA
                .iter()
                .map(|b| {
                    bahasa::pasang(*b);
                    periksa(
                        &info,
                        &contoh::hasil(),
                        &Default::default(),
                        Some(Tahap::Cpu),
                    )
                })
                .collect();
            for lain in &semua[1..] {
                assert_eq!(lain.len(), semua[0].len());
                for (x, y) in semua[0].iter().zip(lain) {
                    assert_eq!((x.kelompok, x.nilai), (y.kelompok, y.nilai));
                    assert_eq!(x.saran.is_empty(), y.saran.is_empty());
                }
            }
        }
    }
}
