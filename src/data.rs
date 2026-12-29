use crate::bahasa::{Galat, t};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Keping {
    pub slot: String,
    pub mb: u64,
    pub jenis: String,
    pub mts_pabrik: u32,
    pub mts_dipakai: u32,
    pub pembuat: String,
    pub nomor: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum JenisCakram {
    Nvme,
    SsdSata,
    Hdd,
    #[default]
    Lain,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Kesehatan {
    pub terpakai_persen: Option<u32>,
    pub jam_nyala: Option<u64>,
    pub ditulis_tb: Option<f64>,
    pub suhu: Option<i32>,
    pub galat_media: Option<u64>,
    pub mati_paksa: Option<u64>,
    pub cadangan: Option<(u32, u32)>,
    pub peringatan: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cakram {
    pub nomor: u32,
    pub nama: String,
    pub byte: u64,
    pub jenis: JenisCakram,
    pub usb: bool,
    pub sistem: bool,
    pub sehat: Option<Kesehatan>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Vga {
    pub nama: String,
    pub vram_mb: u64,
    pub pabrik: u32,
    pub perangkat: u32,
    pub merek: u32,
    pub inti: Option<u32>,
    pub lebar_bit: Option<u32>,
    pub driver: String,
    pub nvml: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Monitor {
    pub gdi: String,
    pub nama: String,
    pub lebar: u32,
    pub tinggi: u32,
    pub hz: u32,
    pub hz_maks: u32,
    pub tahun: Option<u32>,
    pub inci: Option<f32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Riwayat {
    pub didukung: bool,
    pub terbaca: bool,
    pub mati_mendadak: Option<u32>,
    pub layar_biru: Option<u32>,
    pub galat_perangkat: Option<u32>,
    pub galat_cakram: Option<u32>,
    pub galat_vga: Option<u32>,
    pub log_mulai_hari: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tpm {
    Tidak,
    Versi(u8),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Info {
    pub komputer: String,
    pub prosesor: String,
    pub utas: u32,
    pub papan: String,
    pub bios: String,
    pub bios_umur_hari: Option<i64>,
    pub uefi: Option<bool>,
    pub secure_boot: Option<bool>,
    pub tpm: Option<Tpm>,
    pub ram_mb: u64,
    pub keping: Vec<Keping>,
    pub cakram: Vec<Cakram>,
    pub vga: Vec<Vga>,
    pub monitor: Vec<Monitor>,
    pub jaringan: Vec<String>,
    pub sistem: String,
    pub windows_aktif: Option<bool>,
    pub windows_kanal: Vec<String>,
    pub sistem_umur_hari: Option<i64>,
    pub riwayat: Riwayat,
    pub admin: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HasilCpu {
    pub detik: u64,
    pub galat: u64,
    pub turun_persen: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HasilRam {
    pub detik: u64,
    pub galat: u64,
    pub mb: u64,
    pub putaran: u32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HasilSsd {
    pub baca_mbs: f64,
    pub tulis_mbs: f64,
    pub galat: u64,
    pub mb: u64,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HasilVga {
    pub detik: u64,
    pub galat: u64,
    pub vram_mb: u64,
    pub vram_galat: u64,
    pub suhu_maks: Option<u32>,
    pub watt_maks: Option<u32>,
    pub mhz_akhir: Option<u32>,
    pub rem_panas: bool,
    pub rem_listrik: bool,
    pub jalur: Option<(u32, u32, u32)>,
    pub turun_persen: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum Uji<T> {
    Belum,
    Selesai(T),
    Gagal(Galat),
}

impl<T> Default for Uji<T> {
    fn default() -> Self {
        Self::Belum
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct HasilUji {
    pub ssd: Uji<HasilSsd>,
    pub ram: Uji<HasilRam>,
    pub cpu: Uji<HasilCpu>,
    pub vga: Uji<HasilVga>,
    pub penuh: Uji<HasilVga>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Jawab {
    #[default]
    Belum,
    Baik,
    Bermasalah,
}

pub const MATA: usize = 6;
pub const MATA_LAYAR: usize = 0;
pub const MATA_SUARA: usize = 1;

pub fn mata() -> [(&'static str, &'static str); MATA] {
    [
        (
            t!("Screen", "Layar", "屏幕"),
            t!(
                "Press Test screen, then look for dead pixels, lines or shadows in each color.",
                "Tekan Uji layar, lalu cari titik mati, garis, atau bayangan di tiap warna.",
                "点击“测试屏幕”，在每种颜色下查找坏点、线条或阴影。"
            ),
        ),
        (
            t!("Sound", "Suara", "声音"),
            t!(
                "Plug in a headset or speakers and press Test sound. You should hear left, then right.",
                "Pasang headset atau speaker, tekan Uji suara. Bunyi harus terdengar di kiri, lalu kanan.",
                "接上耳机或音箱，点击“测试声音”。应先听到左声道，再听到右声道。"
            ),
        ),
        (
            t!("USB ports", "Colokan USB", "USB 接口"),
            t!(
                "Plug a flash drive into every USB port, front and back.",
                "Colok flashdisk bergantian ke setiap lubang USB depan dan belakang.",
                "用 U 盘逐个测试前后所有 USB 接口。"
            ),
        ),
        (
            t!("Power supply label", "Stiker power supply", "电源标签"),
            t!(
                "Open the case. Note the brand and wattage on the label, and look for 80 Plus.",
                "Buka tutup casing. Catat merek dan watt di stiker, cari tulisan 80 Plus.",
                "打开机箱，记下标签上的品牌和瓦数，并查看有无 80 Plus 标志。"
            ),
        ),
        (
            t!("Condition and fans", "Fisik dan kipas", "外观和风扇"),
            t!(
                "All fans spin without a rough noise. No rust, water marks or burnt parts.",
                "Semua kipas berputar tanpa bunyi kasar. Tidak ada karat, bekas air, atau komponen gosong.",
                "所有风扇转动正常、无异响。没有生锈、水渍或烧焦的元件。"
            ),
        ),
        (
            t!("Receipt and warranty", "Nota dan garansi", "发票和保修"),
            t!(
                "Serial numbers on the receipt and boxes match those on the graphics card and memory.",
                "Nomor seri di nota dan kotak sama dengan yang tertempel di VGA dan RAM.",
                "发票和包装盒上的序列号与显卡、内存上的一致。"
            ),
        ),
    ]
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Nilai {
    Info,
    Baik,
    Belum,
    Awas,
    Bahaya,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kelompok {
    Isi,
    Sehat,
    Beban,
    Mata,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Temuan {
    pub kelompok: Kelompok,
    pub mata: Option<usize>,
    pub nama: String,
    pub isi: String,
    pub nilai: Nilai,
    pub saran: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Putusan {
    Sehat,
    BelumLengkap,
    Perhatikan,
    Masalah,
}
