use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;
use std::sync::mpsc::{Receiver, channel};
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align2, CentralPanel, Color32, ComboBox, Context, CornerRadius, FontId, Frame, Key,
    Margin, RichText, ScrollArea, Sense, Ui, Vec2, ViewportCommand,
};

use serde::{Deserialize, Serialize};

use crate::bahasa::{self, Bahasa, f, t};
use crate::data::{Jawab, Kelompok, MATA, MATA_LAYAR, MATA_SUARA, Nilai, Putusan, Temuan, Uji};
use crate::gaya::{self, Rupa, Tanda, tombol};
use crate::jalan::{self, Kerja, Papan, TAHAP, Tahap, kunci};
use crate::logo::Logo;
use crate::nilai::{self, KELOMPOK, putuskan, ringkas};
use crate::{laporan, suara, sys};

fn warna_layar() -> [(&'static str, Color32); 7] {
    [
        (t!("Black", "Hitam", "黑色"), Color32::BLACK),
        (t!("White", "Putih", "白色"), Color32::WHITE),
        (t!("Red", "Merah", "红色"), Color32::from_rgb(255, 0, 0)),
        (t!("Green", "Hijau", "绿色"), Color32::from_rgb(0, 255, 0)),
        (t!("Blue", "Biru", "蓝色"), Color32::from_rgb(0, 0, 255)),
        (
            t!("Gray", "Abu-abu", "灰色"),
            Color32::from_rgb(128, 128, 128),
        ),
        (t!("Gradient", "Gradasi", "渐变"), Color32::BLACK),
    ]
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Setelan {
    bahasa: Bahasa,
}

impl Setelan {
    fn baca(folder: &Path) -> Self {
        std::fs::read(folder.join(BERKAS_SETELAN))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default()
    }
}

const BERKAS_SETELAN: &str = "computer-checker-settings.json";

pub(crate) struct UjiLayar {
    nomor: usize,
    sejak: Instant,
    gdi: String,
    ukur: Receiver<f32>,
    bingkai: Option<(Instant, u32)>,
}

pub(crate) struct Selesai {
    papan: Papan,
    pub(crate) temuan: Vec<Temuan>,
    cap: String,
    berkas: Option<PathBuf>,
}

pub(crate) enum Keadaan {
    Awal,
    Jalan(Kerja),
    Hasil(Box<Selesai>),
}

pub struct Aplikasi {
    pub(crate) bahasa: Bahasa,
    pub(crate) menit: u32,
    pub(crate) keadaan: Keadaan,
    pub(crate) jawab: [Jawab; MATA],
    pub(crate) hz: Option<f32>,
    pub(crate) terputus: Option<Tahap>,
    pub(crate) buka: [Option<bool>; 4],
    logo: Logo,
    layar: Option<UjiLayar>,
    folder: PathBuf,
}

pub fn jalankan() {
    sys::jaga_pustaka();
    let mut jendela = egui::ViewportBuilder::default()
        .with_title("Computer Checker")
        .with_inner_size([380.0, 380.0])
        .with_min_inner_size([340.0, 340.0]);
    if let Ok(ikon) = eframe::icon_data::from_png_bytes(include_bytes!("../aset/ikon.png")) {
        jendela = jendela.with_icon(ikon);
    }
    let opsi = eframe::NativeOptions {
        viewport: jendela,
        centered: true,
        ..Default::default()
    };
    let hasil = eframe::run_native(
        "ComputerChecker",
        opsi,
        Box::new(|cc| Ok(Box::new(Aplikasi::baru(&cc.egui_ctx, jalan::folder())))),
    );
    if let Err(e) = hasil {
        let pesan = t!(
            "The window cannot be shown. The graphics driver on this computer is missing or broken. Ask the seller to install it first.",
            "Jendela tidak bisa ditampilkan. Driver VGA komputer ini belum terpasang atau rusak. Minta penjual memasangnya dulu.",
            "无法显示窗口。这台电脑的显卡驱动未安装或已损坏，请卖家先安装。"
        );
        sys::kabari(&format!("{pesan}\n\n{e}"));
    }
}

impl Aplikasi {
    pub fn baru(ctx: &Context, folder: PathBuf) -> Self {
        gaya::pasang(ctx);
        let setelan = Setelan::baca(&folder);
        bahasa::pasang(setelan.bahasa);
        Self {
            bahasa: setelan.bahasa,
            menit: 15,
            keadaan: Keadaan::Awal,
            jawab: Default::default(),
            hz: None,
            terputus: jalan::terputus(),
            buka: [None; 4],
            logo: Logo::baru(ctx),
            layar: None,
            folder,
        }
    }

    fn simpan_setelan(&self) {
        let s = Setelan {
            bahasa: self.bahasa,
        };
        if let Ok(b) = serde_json::to_vec_pretty(&s) {
            let _ = std::fs::write(self.folder.join(BERKAS_SETELAN), b);
        }
    }

    fn atas(&mut self, ui: &mut Ui) {
        let mut b = self.bahasa;
        ui.horizontal(|ui| {
            if !matches!(self.keadaan, Keadaan::Awal) || self.terputus.is_some() {
                self.logo.gambar(ui, 32.0);
            }
            gaya::kanan(ui, 32.0, |ui| {
                ComboBox::new("bahasa", "")
                    .width(136.0)
                    .selected_text(b.nama())
                    .show_ui(ui, |ui| {
                        for x in bahasa::SEMUA {
                            ui.selectable_value(&mut b, x, x.nama());
                        }
                    })
                    .response
                    .widget_info(|| nama_pilihan("Language"));
            });
        });
        ui.add_space(4.0);
        if b != self.bahasa {
            self.ganti_bahasa(b);
        }
    }

    pub(crate) fn ganti_bahasa(&mut self, b: Bahasa) {
        self.bahasa = b;
        bahasa::pasang(b);
        self.simpan_setelan();
        self.nilai_ulang();
    }

    fn mulai(&mut self, menit: u32) {
        self.menit = menit;
        self.buka = [None; 4];
        self.simpan_setelan();
        self.jawab = Default::default();
        self.hz = None;
        self.keadaan = Keadaan::Jalan(Kerja::mulai(self.menit));
    }

    pub(crate) fn selesai(&mut self, papan: Papan) {
        self.keadaan = Keadaan::Hasil(Box::new(Selesai {
            papan,
            temuan: Vec::new(),
            cap: chrono::Local::now().format("%Y-%m-%d %H:%M").to_string(),
            berkas: None,
        }));
        self.nilai_ulang();
    }

    fn nilai_ulang(&mut self) {
        let Keadaan::Hasil(h) = &mut self.keadaan else {
            return;
        };
        let info = h.papan.info.clone().unwrap_or_default();
        let mut t = nilai::periksa(&info, &h.papan.hasil, &self.jawab, self.terputus);
        if let (Some(hz), Some(l)) = (self.hz, t.iter_mut().find(|t| t.mata == Some(MATA_LAYAR))) {
            l.isi += &f!(
                ", measured {hz:.0} Hz",
                ", terukur {hz:.0} Hz",
                "，实测 {hz:.0} Hz"
            );
        }
        h.berkas = laporan::simpan(
            &self.folder,
            &laporan::Isi {
                info: &info,
                hasil: &h.papan.hasil,
                temuan: &t,
                waktu: &h.cap,
                menit: self.menit,
            },
        );
        h.temuan = t;
    }

    fn mulai_layar(&mut self, ctx: &Context) {
        let (kirim, ukur) = channel();
        let monitor = match &self.keadaan {
            Keadaan::Hasil(h) => h
                .papan
                .info
                .as_ref()
                .and_then(|i| i.monitor.iter().max_by_key(|m| m.hz_maks).cloned()),
            _ => None,
        }
        .unwrap_or_default();
        if !monitor.gdi.is_empty() {
            sys::pasang_hz(&monitor.gdi, Some(monitor.hz_maks));
        }
        ctx.send_viewport_cmd(ViewportCommand::Fullscreen(true));
        let c = ctx.clone();
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(1500));
            let mulai = Instant::now();
            let mut n = 0;
            while mulai.elapsed() < Duration::from_secs(2) {
                if !sys::tunggu_layar() {
                    return;
                }
                n += 1;
            }
            let _ = kirim.send(n as f32 / mulai.elapsed().as_secs_f32());
            c.request_repaint();
        });
        self.layar = Some(UjiLayar {
            nomor: 0,
            sejak: Instant::now(),
            gdi: monitor.gdi,
            ukur,
            bingkai: None,
        });
    }

    fn tutup_layar(&mut self, ctx: &Context) {
        if let Some(l) = self.layar.take() {
            if !l.gdi.is_empty() {
                sys::pasang_hz(&l.gdi, None);
            }
            ctx.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            self.nilai_ulang();
        }
    }

    fn gambar_layar(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        let Some(l) = &mut self.layar else { return };
        if let Ok(hz) = l.ukur.try_recv() {
            self.hz = Some(hz);
        }
        if !cfg!(windows) && l.nomor == 0 && l.sejak.elapsed() > Duration::from_millis(1500) {
            let (awal, n) = *l.bingkai.get_or_insert((Instant::now(), 0));
            if awal.elapsed() < Duration::from_secs(2) {
                l.bingkai = Some((awal, n + 1));
                ctx.request_repaint();
            } else if self.hz.is_none() {
                self.hz = Some(n as f32 / awal.elapsed().as_secs_f32());
            }
        }
        let semua = warna_layar();
        let (nama, warna) = semua[l.nomor];
        let kotak = ui.max_rect();
        let klik = ui.interact(kotak, ui.scope_id().with("layar"), Sense::click());
        ui.painter().rect_filled(kotak, 0.0, warna);
        if l.nomor + 1 == semua.len() {
            let mut m = egui::Mesh::default();
            for (x, w) in [
                (kotak.left(), Color32::BLACK),
                (kotak.right(), Color32::WHITE),
            ] {
                m.colored_vertex(egui::pos2(x, kotak.top()), w);
                m.colored_vertex(egui::pos2(x, kotak.bottom()), w);
            }
            m.add_triangle(0, 1, 2);
            m.add_triangle(1, 2, 3);
            ui.painter().add(m);
        }
        let lama = l.sejak.elapsed();
        let tampil = Duration::from_millis(if l.nomor == 0 { 4500 } else { 1500 });
        if lama < tampil {
            let hz = self.hz.map(|h| format!("   {h:.0} Hz")).unwrap_or_default();
            let (n, dari) = (l.nomor + 1, semua.len());
            let teks = f!(
                "{nama} {n}/{dari}{hz}   Click: next   Esc: exit",
                "{nama} {n}/{dari}{hz}   Klik: lanjut   Esc: keluar",
                "{nama} {n}/{dari}{hz}   点击：下一个   Esc：退出"
            );
            let g = ui
                .painter()
                .layout_no_wrap(teks, FontId::proportional(17.0), Color32::WHITE);
            let r = Align2::CENTER_BOTTOM
                .anchor_size(kotak.center_bottom() - Vec2::new(0.0, 40.0), g.size());
            ui.painter().rect_filled(
                r.expand2(Vec2::new(16.0, 10.0)),
                CornerRadius::same(4),
                Color32::from_black_alpha(210),
            );
            ui.painter().galley(r.min, g, Color32::WHITE);
            ctx.request_repaint_after(tampil - lama);
        }
        ctx.set_cursor_icon(egui::CursorIcon::None);
        let (lanjut, keluar) = ctx.input(|i| {
            (
                i.key_pressed(Key::Space)
                    || i.key_pressed(Key::Enter)
                    || i.key_pressed(Key::ArrowRight),
                i.key_pressed(Key::Escape),
            )
        });
        if klik.clicked() || lanjut {
            l.nomor += 1;
            l.sejak = Instant::now();
        }
        if keluar || l.nomor >= semua.len() {
            self.tutup_layar(&ctx);
        }
    }

    fn layar_awal(&mut self, ui: &mut Ui) {
        if let Some(t) = &self.terputus {
            gaya::pemberitahuan(
                ui,
                true,
                t!(
                    "The last check on this computer stopped suddenly",
                    "Pemeriksaan terakhir di komputer ini berhenti mendadak",
                    "这台电脑上次的检查突然中断"
                ),
                &{
                    let n = t.nama();
                    f!(
                        "It stopped at “{n}”. If the computer shut down by itself, do not pay yet.",
                        "Berhenti di tahap “{n}”. Kalau komputernya mati sendiri, jangan dibayar dulu.",
                        "在“{n}”阶段中断。如果是电脑自动关机，先不要付款。"
                    )
                },
            );
            ui.add_space(8.0);
        }
        if self.terputus.is_none() {
            ui.vertical_centered(|ui| self.logo.gambar(ui, 72.0));
            ui.add_space(10.0);
        }
        let mut mulai = None;
        for (menit, nama, guna) in [
            (
                5,
                t!("Quick check", "Cek singkat", "快速检查"),
                t!(
                    "Problems that appear when hot may be missed.",
                    "Masalah yang muncul saat panas bisa terlewat.",
                    "可能漏掉发热后才出现的问题。"
                ),
            ),
            (
                15,
                t!("Standard check", "Cek sedang", "标准检查"),
                t!(
                    "Enough for most used computers.",
                    "Cukup untuk kebanyakan komputer bekas.",
                    "适合大多数二手电脑。"
                ),
            ),
            (
                30,
                t!("Full check", "Cek lengkap", "全面检查"),
                t!(
                    "The most thorough. Choose this if the system was just reinstalled.",
                    "Paling teliti. Pilih ini bila sistemnya baru dipasang ulang.",
                    "最彻底。如果系统刚重装过，请选这个。"
                ),
            ),
        ] {
            let lama = f!("{menit} min", "{menit} menit", "{menit} 分钟");
            let r = gaya::tombol_lebar(ui, nama, &lama, menit == 15);
            if gaya::petunjuk(r, guna).clicked() {
                mulai = Some(menit);
            }
            ui.add_space(2.0);
        }
        ui.add_space(6.0);
        ui.vertical_centered(|ui| {
            ui.label(gaya::redup(
                ui,
                t!(
                    "Save open work first. Fans will get loud.",
                    "Simpan pekerjaan dulu. Kipas akan berisik.",
                    "请先保存工作。风扇会很响。"
                ),
            ));
        });
        if let Some(menit) = mulai {
            self.mulai(menit);
        }
    }

    fn layar_jalan(ui: &mut Ui, k: &Kerja) {
        let p = kunci(&k.papan).clone();
        let berhenti = k.berhenti.load(Ordering::Relaxed);
        let total: u64 = TAHAP.iter().map(|t| t.detik(k.menit)).sum();
        let kini = p.kini.unwrap_or(Tahap::Baca);
        let lewat: u64 = TAHAP
            .iter()
            .take_while(|t| **t != kini)
            .map(|t| t.detik(k.menit))
            .sum();
        let di_tahap = p.mulai_tahap.map_or(0, |m| m.elapsed().as_secs());
        let sudah = lewat + di_tahap.min(kini.detik(k.menit));
        let sisa = (total - sudah).div_ceil(60).max(1);
        gaya::kartu(ui, |ui| {
            gaya::batang(
                ui,
                if berhenti {
                    t!("Stopping", "Menghentikan", "正在停止")
                } else {
                    t!(
                        "Checking the computer",
                        "Memeriksa komputer",
                        "正在检查电脑"
                    )
                },
                sudah,
                total,
                &f!(
                    "about {sisa} min left",
                    "sekitar {sisa} menit lagi",
                    "大约还需 {sisa} 分钟"
                ),
            );
            ui.add_space(6.0);
            let mut lewat_kini = false;
            for t in TAHAP {
                let tanda = if t == kini {
                    lewat_kini = true;
                    Tanda::Berjalan
                } else if lewat_kini {
                    Tanda::Menunggu
                } else {
                    keadaan_tahap(&p, t)
                };
                gaya::baris_tanda(ui, tanda, RichText::new(t.nama()), "");
            }
            let ukur: Vec<_> = [
                p.baca.suhu.map(|n| format!("{n} °C")),
                p.baca.watt.map(|n| format!("{n} W")),
                p.baca.mhz.map(|n| format!("{n} MHz")),
            ]
            .into_iter()
            .flatten()
            .collect();
            if matches!(kini, Tahap::Vga | Tahap::Penuh) && !ukur.is_empty() {
                ui.label(gaya::redup(ui, ukur.join("   ")));
            }
        });
        ui.add_space(8.0);
        if tombol(ui, t!("Stop", "Hentikan", "停止"), Rupa::Biasa, !berhenti).clicked() {
            k.berhenti.store(true, Ordering::Relaxed);
        }
    }

    fn layar_hasil(&mut self, ui: &mut Ui) {
        let Keadaan::Hasil(h) = &self.keadaan else {
            return;
        };
        let c = gaya::warna(ui);
        let putusan = putuskan(&h.temuan);
        let (latar, tepi, tanda) = match putusan {
            Putusan::Sehat => (c.kertas, c.baik, Tanda::Baik),
            Putusan::BelumLengkap => (c.kertas, c.garis_isian, Tanda::Menunggu),
            Putusan::Perhatikan => (c.latar_awas, c.awas, Tanda::Awas),
            Putusan::Masalah => (c.latar_bahaya, c.bahaya, Tanda::Bahaya),
        };
        let (mut ulang, mut admin, mut layar, mut bunyi) = (false, false, false, false);
        let (mut pilihan, mut lipat) = (None, None);
        Frame::new()
            .fill(latar)
            .stroke(egui::Stroke::new(1.5, tepi))
            .corner_radius(CornerRadius::same(6))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    gaya::tanda(ui, tanda);
                    ui.add(egui::Label::new(gaya::judul(putusan.judul()).size(18.0)).wrap());
                });
                ui.label(ringkas(&h.temuan));
                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    let ada = h.berkas.is_some();
                    let r = tombol(
                        ui,
                        t!("Open report", "Buka laporan", "打开报告"),
                        Rupa::Utama,
                        ada,
                    );
                    let letak = h.berkas.as_ref().map_or(
                        t!(
                            "The report could not be saved. The flash drive is full or locked.",
                            "Laporan gagal disimpan. Flashdisk penuh atau terkunci.",
                            "报告保存失败。U 盘已满或被锁定。"
                        )
                        .to_string(),
                        |b| {
                            let b = b.display();
                            f!("Saved to {b}", "Tersimpan di {b}", "已保存到 {b}")
                        },
                    );
                    if gaya::petunjuk(r, &letak).clicked()
                        && let Some(b) = &h.berkas
                    {
                        sys::buka(b);
                    }
                    let r = tombol(
                        ui,
                        t!("Open folder", "Buka folder", "打开文件夹"),
                        Rupa::Biasa,
                        ada,
                    );
                    if gaya::petunjuk(
                        r,
                        t!(
                            "Take the .txt file in this folder to send it.",
                            "Ambil berkas .txt di folder ini untuk dikirim.",
                            "需要发送报告时，取用此文件夹中的 .txt 文件。"
                        ),
                    )
                    .clicked()
                        && let Some(f) = h.berkas.as_ref().and_then(|b| b.parent())
                    {
                        sys::buka(f);
                    }
                    ulang = tombol(
                        ui,
                        t!("Check again", "Periksa ulang", "重新检查"),
                        Rupa::Biasa,
                        true,
                    )
                    .clicked();
                    let info = h.papan.info.as_ref();
                    if info.is_some_and(|i| {
                        cfg!(not(target_os = "macos"))
                            && !i.admin
                            && (i.keping.is_empty()
                                || i.cakram.iter().any(|c| !c.usb && c.sehat.is_none()))
                    }) {
                        admin = gaya::petunjuk(
                            tombol(
                                ui,
                                t!(
                                    "Open as administrator",
                                    "Buka sebagai administrator",
                                    "以管理员身份打开"
                                ),
                                Rupa::Biasa,
                                true,
                            ),
                            t!(
                                "Needed to read the condition of the SSD and the memory sticks.",
                                "Diperlukan untuk membaca kondisi SSD dan keping RAM.",
                                "读取固态硬盘状况和内存条信息时需要。"
                            ),
                        )
                        .clicked();
                    }
                });
            });
        for (nk, k) in KELOMPOK.into_iter().enumerate() {
            let mut baris: Vec<_> = h.temuan.iter().filter(|t| t.kelompok == k).collect();
            let Some(terburuk) = baris.iter().map(|t| t.nilai).max() else {
                continue;
            };
            let terbuka = self.buka[nk].unwrap_or(terburuk >= Nilai::Awas);
            ui.add_space(4.0);
            gaya::kartu(ui, |ui| {
                if gaya::kepala_lipat(ui, tanda_nilai(terburuk), k.judul(), terbuka).clicked() {
                    lipat = Some((nk, !terbuka));
                }
                if !terbuka {
                    return;
                }
                ui.add_space(8.0);
                if k != Kelompok::Mata {
                    baris.sort_by_key(|t| std::cmp::Reverse(t.nilai));
                }
                for t in baris {
                    let mata = t.mata;
                    ui.horizontal_top(|ui| {
                        gaya::tanda(ui, tanda_nilai(t.nilai));
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing.y = 2.0;
                            ui.add_space(1.0);
                            ui.add(egui::Label::new(gaya::kuat(&t.nama)).wrap());
                            if mata.is_none() || (mata == Some(MATA_LAYAR) && self.hz.is_some()) {
                                ui.add(egui::Label::new(&t.isi).wrap().selectable(true));
                            }
                            if !t.saran.is_empty() {
                                let warna = match t.nilai {
                                    Nilai::Bahaya => c.bahaya,
                                    Nilai::Awas => c.awas,
                                    _ => c.redup,
                                };
                                ui.add(
                                    egui::Label::new(RichText::new(&t.saran).color(warna)).wrap(),
                                );
                            }
                            let Some(n) = mata else { return };
                            ui.horizontal(|ui| {
                                for (j, nama) in [
                                    (Jawab::Baik, t!("Good", "Baik", "正常")),
                                    (Jawab::Bermasalah, t!("Problem", "Bermasalah", "有问题")),
                                ] {
                                    let r = ui.add(
                                        egui::Button::selectable(self.jawab[n] == j, nama)
                                            .frame_when_inactive(true)
                                            .min_size(Vec2::new(0.0, 32.0)),
                                    );
                                    r.widget_info(|| {
                                        egui::WidgetInfo::selected(
                                            egui::accesskit::Role::Button,
                                            true,
                                            self.jawab[n] == j,
                                            format!("{}: {nama}", t.nama),
                                        )
                                    });
                                    if r.clicked() {
                                        pilihan = Some((n, j));
                                    }
                                }
                                match n {
                                    MATA_LAYAR => {
                                        layar = tombol(
                                            ui,
                                            t!("Test screen", "Uji layar", "测试屏幕"),
                                            Rupa::Tautan,
                                            true,
                                        )
                                        .clicked()
                                    }
                                    MATA_SUARA => {
                                        bunyi = tombol(
                                            ui,
                                            t!("Test sound", "Uji suara", "测试声音"),
                                            Rupa::Tautan,
                                            true,
                                        )
                                        .clicked()
                                    }
                                    _ => {}
                                }
                            });
                        });
                    });
                    ui.add_space(6.0);
                }
            });
        }
        if let Some((n, b)) = lipat {
            self.buka[n] = Some(b);
        }
        if let Some((n, j)) = pilihan {
            self.jawab[n] = if self.jawab[n] == j { Jawab::Belum } else { j };
            self.nilai_ulang();
        }
        if bunyi {
            sys::bunyikan(suara::kiri_kanan());
        }
        if layar {
            self.mulai_layar(ui.ctx());
        }
        if ulang {
            self.keadaan = Keadaan::Awal;
        }
        if admin && sys::buka_admin() {
            ui.ctx().send_viewport_cmd(ViewportCommand::Close);
        }
    }
}

fn keadaan_tahap(p: &Papan, t: Tahap) -> Tanda {
    fn dari<T>(u: &Uji<T>, buruk: impl Fn(&T) -> bool) -> Tanda {
        match u {
            Uji::Belum => Tanda::Dilewati,
            Uji::Gagal(_) => Tanda::Bahaya,
            Uji::Selesai(h) if buruk(h) => Tanda::Bahaya,
            Uji::Selesai(_) => Tanda::Baik,
        }
    }
    match t {
        Tahap::Baca => Tanda::Baik,
        Tahap::Ssd => dari(&p.hasil.ssd, |h| h.galat > 0),
        Tahap::Ram => dari(&p.hasil.ram, |h| h.galat > 0),
        Tahap::Cpu => dari(&p.hasil.cpu, |h| h.galat > 0),
        Tahap::Vga => dari(&p.hasil.vga, |h| h.galat + h.vram_galat > 0),
        Tahap::Penuh => dari(&p.hasil.penuh, |h| h.galat > 0),
    }
}

fn tanda_nilai(n: Nilai) -> Tanda {
    match n {
        Nilai::Info => Tanda::Info,
        Nilai::Baik => Tanda::Baik,
        Nilai::Belum => Tanda::Menunggu,
        Nilai::Awas => Tanda::Awas,
        Nilai::Bahaya => Tanda::Bahaya,
    }
}

fn nama_pilihan(nama: &str) -> egui::WidgetInfo {
    egui::WidgetInfo::labeled(egui::accesskit::Role::ComboBox, true, nama)
}

impl eframe::App for Aplikasi {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        gaya::catat_cara_fokus(ctx);
        let mut usai = None;
        if let Keadaan::Jalan(k) = &self.keadaan {
            let p = kunci(&k.papan);
            if p.usai {
                usai = Some(p.clone());
            }
            drop(p);
            if ctx.input(|i| i.viewport().close_requested()) {
                k.berhenti.store(true, Ordering::Relaxed);
                jalan::hapus_jejak();
            }
            ctx.request_repaint_after(Duration::from_millis(250));
        }
        if let Some(p) = usai {
            self.selesai(p);
        }
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        if self.layar.is_some() {
            CentralPanel::default()
                .frame(Frame::new())
                .show(ui, |ui| self.gambar_layar(ui));
            return;
        }
        CentralPanel::default()
            .frame(Frame::new().fill(gaya::warna(ui).latar))
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add_space(10.0);
                        gaya::kolom(ui, |ui| self.atas(ui));
                        gaya::kolom(ui, |ui| match &self.keadaan {
                            Keadaan::Awal => self.layar_awal(ui),
                            Keadaan::Jalan(k) => Self::layar_jalan(ui, k),
                            Keadaan::Hasil(_) => self.layar_hasil(ui),
                        });
                        ui.add_space(6.0);
                    });
            });
    }
}
