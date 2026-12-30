use std::sync::Arc;

use crate::bahasa::t;

use eframe::egui::{
    self, Align, Color32, Context, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Id,
    Key, Layout, Margin, Pos2, Response, RichText, Sense, Shape, Stroke, StrokeKind, TextStyle,
    Theme, Ui, Vec2, WidgetInfo,
};

pub const LEBAR_ISI: f32 = 560.0;
const TEBAL: &str = "tebal";
const SUDUT: CornerRadius = CornerRadius::same(4);

#[derive(Clone, Copy)]
pub struct Warna {
    pub latar: Color32,
    pub kertas: Color32,
    pub garis: Color32,
    pub garis_isian: Color32,
    pub teks: Color32,
    pub redup: Color32,
    pub aksen: Color32,
    pub aksen_sorot: Color32,
    pub di_aksen: Color32,
    pub sorot: Color32,
    pub baik: Color32,
    pub awas: Color32,
    pub bahaya: Color32,
    pub latar_awas: Color32,
    pub latar_bahaya: Color32,
}

const fn w(kode: u32) -> Color32 {
    Color32::from_rgb((kode >> 16) as u8, (kode >> 8) as u8, kode as u8)
}

pub const TERANG: Warna = Warna {
    latar: w(0xF2F4F6),
    kertas: w(0xFFFFFF),
    garis: w(0xDAE0E5),
    garis_isian: w(0x7A8691),
    teks: w(0x1B232C),
    redup: w(0x54606C),
    aksen: w(0x1F4E79),
    aksen_sorot: w(0x173D60),
    di_aksen: w(0xFFFFFF),
    sorot: w(0xE8EDF2),
    baik: w(0x1C6B44),
    awas: w(0x835300),
    bahaya: w(0xAE231C),
    latar_awas: w(0xFCF3DF),
    latar_bahaya: w(0xFBEAE8),
};

pub const GELAP: Warna = Warna {
    latar: w(0x15181C),
    kertas: w(0x1D2126),
    garis: w(0x31383F),
    garis_isian: w(0x74808C),
    teks: w(0xE5E9ED),
    redup: w(0xA2ACB7),
    aksen: w(0x8FBDE6),
    aksen_sorot: w(0xAFD2F2),
    di_aksen: w(0x0E1B28),
    sorot: w(0x2A3037),
    baik: w(0x7FC99F),
    awas: w(0xE6BA62),
    bahaya: w(0xF39A92),
    latar_awas: w(0x2F2717),
    latar_bahaya: w(0x361F1E),
};

pub fn warna(ui: &Ui) -> Warna {
    if ui.visuals().dark_mode {
        GELAP
    } else {
        TERANG
    }
}

fn huruf_tebal(ukuran: f32) -> FontId {
    FontId::new(ukuran, FontFamily::Name(TEBAL.into()))
}

pub fn pasang(ctx: &Context) {
    pasang_huruf(ctx);
    for tema in [Theme::Light, Theme::Dark] {
        let c = if tema == Theme::Dark { GELAP } else { TERANG };
        ctx.style_mut_of(tema, |s| {
            s.text_styles = [
                (TextStyle::Small, FontId::proportional(12.5)),
                (TextStyle::Body, FontId::proportional(14.5)),
                (TextStyle::Button, FontId::proportional(14.5)),
                (TextStyle::Heading, huruf_tebal(17.0)),
                (TextStyle::Monospace, FontId::monospace(12.5)),
            ]
            .into();
            s.spacing.item_spacing = Vec2::new(8.0, 6.0);
            s.spacing.button_padding = Vec2::new(14.0, 6.0);
            s.spacing.interact_size.y = 32.0;
            s.spacing.tooltip_width = 320.0;
            s.spacing.icon_spacing = 7.0;
            let gulir = &mut s.spacing.scroll;
            gulir.floating = true;
            gulir.bar_width = 9.0;
            gulir.floating_width = 6.0;
            gulir.floating_allocated_width = 0.0;
            gulir.foreground_color = true;
            gulir.dormant_background_opacity = 0.0;
            gulir.active_background_opacity = 0.0;
            gulir.interact_background_opacity = 0.1;
            gulir.dormant_handle_opacity = 0.35;
            gulir.active_handle_opacity = 0.35;
            gulir.interact_handle_opacity = 0.6;
            s.interaction.tooltip_delay = 0.35;
            s.interaction.selectable_labels = false;
            let v = &mut s.visuals;
            v.override_text_color = Some(c.teks);
            v.weak_text_color = Some(c.redup);
            v.panel_fill = c.latar;
            v.window_fill = c.kertas;
            v.window_stroke = Stroke::new(1.0, c.garis);
            v.window_corner_radius = CornerRadius::same(6);
            v.menu_corner_radius = SUDUT;
            v.extreme_bg_color = c.kertas;
            v.text_edit_bg_color = Some(if tema == Theme::Dark {
                c.latar
            } else {
                c.kertas
            });
            v.hyperlink_color = c.aksen;
            v.warn_fg_color = c.awas;
            v.error_fg_color = c.bahaya;
            v.selection.bg_fill = c.aksen.gamma_multiply(0.35);
            v.selection.stroke = Stroke::new(2.0, c.aksen);
            v.disabled_alpha = 0.5;
            for (rupa, isi, garis) in [
                (&mut v.widgets.noninteractive, c.kertas, c.garis),
                (&mut v.widgets.inactive, c.kertas, c.garis_isian),
                (&mut v.widgets.hovered, c.sorot, c.garis_isian),
                (&mut v.widgets.active, c.sorot, c.aksen),
                (&mut v.widgets.open, c.sorot, c.aksen),
            ] {
                rupa.bg_fill = isi;
                rupa.weak_bg_fill = isi;
                rupa.bg_stroke = Stroke::new(1.0, garis);
                rupa.fg_stroke = Stroke::new(1.0, c.teks);
                rupa.corner_radius = SUDUT;
                rupa.expansion = 0.0;
            }
        });
    }
}

fn pasang_huruf(ctx: &Context) {
    let windows = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let liberation = "/usr/share/fonts/truetype/liberation/LiberationSans";
    let calon = [
        (
            format!(r"{windows}\Fonts\segoeui.ttf"),
            format!(r"{windows}\Fonts\seguisb.ttf"),
        ),
        (
            "/System/Library/Fonts/Supplemental/Arial.ttf".into(),
            "/System/Library/Fonts/Supplemental/Arial Bold.ttf".into(),
        ),
        (
            format!("{liberation}-Regular.ttf"),
            format!("{liberation}-Bold.ttf"),
        ),
    ];
    let mut huruf = FontDefinitions::default();
    let mut tebal = huruf
        .families
        .get(&FontFamily::Proportional)
        .cloned()
        .unwrap_or_default();
    let sepasang = calon
        .iter()
        .find_map(|(a, b)| Some((std::fs::read(a).ok()?, std::fs::read(b).ok()?)));
    if let Some((biasa, kuat)) = sepasang {
        huruf
            .font_data
            .insert("sistem".into(), Arc::new(FontData::from_owned(biasa)));
        huruf
            .font_data
            .insert("sistem-tebal".into(), Arc::new(FontData::from_owned(kuat)));
        huruf
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .insert(0, "sistem".into());
        tebal.insert(0, "sistem-tebal".into());
    }
    let noto = "/usr/share/fonts/opentype/noto/NotoSansCJK";
    let calon = [
        (
            format!(r"{windows}\Fonts\msyh.ttc"),
            format!(r"{windows}\Fonts\msyhbd.ttc"),
            0,
        ),
        (
            format!(r"{windows}\Fonts\simsun.ttc"),
            format!(r"{windows}\Fonts\simsunb.ttf"),
            0,
        ),
        (format!("{noto}-Regular.ttc"), format!("{noto}-Bold.ttc"), 2),
        (
            "/System/Library/Fonts/STHeiti Light.ttc".into(),
            "/System/Library/Fonts/STHeiti Medium.ttc".into(),
            1,
        ),
    ];
    if let Some((biasa, kuat, nomor)) = calon.iter().find_map(|(a, b, n)| {
        let biasa = std::fs::read(a).ok()?;
        let kuat = std::fs::read(b).unwrap_or_else(|_| biasa.clone());
        Some((biasa, kuat, *n))
    }) {
        for (nama, isi) in [("han", biasa), ("han-tebal", kuat)] {
            let mut data = FontData::from_owned(isi);
            data.index = nomor;
            huruf.font_data.insert(nama.into(), Arc::new(data));
        }
        huruf
            .families
            .entry(FontFamily::Proportional)
            .or_default()
            .push("han".into());
        tebal.push("han-tebal".into());
    }
    huruf.families.insert(FontFamily::Name(TEBAL.into()), tebal);
    ctx.set_fonts(huruf);
}

pub fn judul(teks: impl Into<String>) -> RichText {
    RichText::new(teks).text_style(TextStyle::Heading)
}

pub fn kuat(teks: impl Into<String>) -> RichText {
    RichText::new(teks).font(huruf_tebal(14.5))
}

pub fn redup(ui: &Ui, teks: impl Into<String>) -> RichText {
    RichText::new(teks).color(warna(ui).redup)
}

pub fn kolom<R>(ui: &mut Ui, isi: impl FnOnce(&mut Ui) -> R) -> R {
    let lebar = (ui.available_width() - 28.0).min(LEBAR_ISI);
    let sisi = ((ui.available_width() - lebar) / 2.0).floor();
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.add_space(sisi);
        ui.vertical(|ui| {
            ui.reset_style();
            ui.set_width(lebar);
            isi(ui)
        })
        .inner
    })
    .inner
}

pub fn kartu<R>(ui: &mut Ui, isi: impl FnOnce(&mut Ui) -> R) -> R {
    let c = warna(ui);
    egui::Frame::new()
        .fill(c.kertas)
        .stroke(Stroke::new(1.0, c.garis))
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::same(14))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            isi(ui)
        })
        .inner
}

fn id_papan_ketik() -> Id {
    Id::unique("fokus-papan-ketik")
}

pub fn catat_cara_fokus(ctx: &Context) {
    let (tab, tekan) = ctx.input(|i| (i.key_pressed(Key::Tab), i.pointer.any_pressed()));
    if tab || tekan {
        ctx.data_mut(|d| d.insert_temp(id_papan_ketik(), tab));
    }
}

fn fokus_tampak(r: &Response) -> bool {
    r.has_focus()
        && r.ctx
            .data(|d| d.get_temp(id_papan_ketik()))
            .unwrap_or(false)
}

fn lingkari(ui: &Ui, r: &Response) {
    if fokus_tampak(r) {
        ui.painter().rect_stroke(
            r.rect.expand(2.0),
            CornerRadius::same(6),
            Stroke::new(2.0, warna(ui).aksen),
            StrokeKind::Outside,
        );
    }
}

pub fn petunjuk(r: Response, teks: &str) -> Response {
    r.ctx
        .accesskit_node_builder(r.id, |n| n.set_description(teks));
    if fokus_tampak(&r) {
        egui::Tooltip::always_open(r.ctx.clone(), r.layer_id, r.id, &r).show(|ui| ui.label(teks));
        return r;
    }
    if r.enabled() {
        r.on_hover_text(teks)
    } else {
        r.on_disabled_hover_text(teks)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Rupa {
    Utama,
    Biasa,
    Tautan,
}

fn tombol_berwarna(
    ui: &mut Ui,
    [isi, sorot, garis]: [Color32; 3],
    isian: impl FnOnce(&mut Ui) -> Response,
) -> Response {
    let asal = ui.style().clone();
    let v = ui.visuals_mut();
    for (keadaan, isi) in [
        (&mut v.widgets.noninteractive, isi),
        (&mut v.widgets.inactive, isi),
        (&mut v.widgets.hovered, sorot),
        (&mut v.widgets.active, sorot),
    ] {
        keadaan.weak_bg_fill = isi;
        keadaan.bg_stroke = Stroke::new(1.0, garis);
    }
    let r = isian(ui);
    ui.set_style(asal);
    lingkari(ui, &r);
    r
}

pub fn tombol(ui: &mut Ui, teks: &str, rupa: Rupa, aktif: bool) -> Response {
    let c = warna(ui);
    let bening = Color32::TRANSPARENT;
    let (warna, tulisan) = match rupa {
        Rupa::Utama => ([c.aksen, c.aksen_sorot, bening], c.di_aksen),
        Rupa::Biasa => ([c.kertas, c.sorot, c.garis_isian], c.teks),
        Rupa::Tautan => ([bening, c.sorot, bening], c.aksen),
    };
    let huruf = if rupa == Rupa::Utama {
        kuat(teks)
    } else {
        RichText::new(teks)
    };
    tombol_berwarna(ui, warna, |ui| {
        if rupa == Rupa::Tautan {
            ui.spacing_mut().button_padding.x = 8.0;
        }
        ui.add_enabled(
            aktif,
            egui::Button::new(huruf.color(tulisan))
                .wrap_mode(egui::TextWrapMode::Extend)
                .min_size(Vec2::new(0.0, 32.0)),
        )
    })
}

pub fn tombol_lebar(ui: &mut Ui, nama: &str, kanan: &str, utama: bool) -> Response {
    let c = warna(ui);
    let (warna, tulisan) = if utama {
        ([c.aksen, c.aksen_sorot, Color32::TRANSPARENT], c.di_aksen)
    } else {
        ([c.kertas, c.sorot, c.garis_isian], c.teks)
    };
    let r = tombol_berwarna(ui, warna, |ui| {
        ui.add(
            egui::Button::new(kuat(nama).color(tulisan))
                .right_text(RichText::new(kanan).color(tulisan))
                .min_size(Vec2::new(ui.available_width(), 42.0)),
        )
    });
    r.widget_info(|| {
        WidgetInfo::labeled(
            egui::accesskit::Role::Button,
            true,
            format!("{nama}, {kanan}"),
        )
    });
    r
}

pub fn kepala_lipat(ui: &mut Ui, jenis: Tanda, nama: &str, terbuka: bool) -> Response {
    let c = warna(ui);
    let r = ui
        .scope(|ui| {
            ui.set_width(ui.available_width());
            ui.spacing_mut().interact_size.y = 20.0;
            ui.horizontal(|ui| {
                tanda(ui, jenis);
                ui.add(egui::Label::new(judul(nama)).wrap());
                kanan(ui, 20.0, |ui| {
                    let (kotak, _) = ui.allocate_exact_size(Vec2::splat(12.0), Sense::hover());
                    let p = kotak.center();
                    let y = if terbuka { 2.0 } else { -2.0 };
                    ui.painter().add(Shape::line(
                        vec![
                            p + Vec2::new(-4.5, y),
                            p + Vec2::new(0.0, -y),
                            p + Vec2::new(4.5, y),
                        ],
                        Stroke::new(1.8, c.redup),
                    ));
                });
            });
        })
        .response;
    let r = ui
        .interact(r.rect.expand(6.0), ui.scope_id().with(nama), Sense::click())
        .on_hover_cursor(egui::CursorIcon::PointingHand);
    r.widget_info(|| WidgetInfo::selected(egui::accesskit::Role::Button, true, terbuka, nama));
    lingkari(ui, &r);
    r
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tanda {
    Baik,
    Awas,
    Bahaya,
    Menunggu,
    Berjalan,
    Dilewati,
    Info,
}

impl Tanda {
    pub fn nama(self) -> &'static str {
        match self {
            Tanda::Baik => t!("Passed", "Lolos", "通过"),
            Tanda::Awas => t!("Warning", "Peringatan", "警告"),
            Tanda::Bahaya => t!("Failed", "Gagal", "失败"),
            Tanda::Menunggu => t!("Waiting", "Menunggu", "等待"),
            Tanda::Berjalan => t!("Running", "Berjalan", "进行中"),
            Tanda::Info => t!("Info", "Info", "信息"),
            Tanda::Dilewati => t!("Skipped", "Dilewati", "已跳过"),
        }
    }
}

pub fn tanda(ui: &mut Ui, jenis: Tanda) -> Response {
    let c = warna(ui);
    let (kotak, r) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(egui::accesskit::Role::Image, true, jenis.nama()));
    let p = kotak.center();
    let di = |x: f32, y: f32| p + Vec2::new(x, y);
    let lukis = ui.painter();
    let bulat = |warna: Color32| lukis.circle_filled(p, 8.5, warna);
    let goresan = |titik: Vec<Pos2>, warna: Color32| {
        lukis.add(Shape::line(titik, Stroke::new(1.9, warna)));
    };
    match jenis {
        Tanda::Baik => {
            bulat(c.baik);
            goresan(vec![di(-3.8, 0.2), di(-1.1, 2.9), di(3.9, -2.8)], c.kertas);
        }
        Tanda::Awas => {
            bulat(c.awas);
            goresan(vec![di(0.0, -4.4), di(0.0, 1.0)], c.kertas);
            lukis.circle_filled(di(0.0, 3.9), 1.2, c.kertas);
        }
        Tanda::Bahaya => {
            bulat(c.bahaya);
            goresan(vec![di(-3.0, -3.0), di(3.0, 3.0)], c.kertas);
            goresan(vec![di(-3.0, 3.0), di(3.0, -3.0)], c.kertas);
        }
        Tanda::Menunggu => {
            lukis.circle_stroke(p, 7.5, Stroke::new(1.5, c.garis_isian));
        }
        Tanda::Info => {
            lukis.circle_stroke(p, 7.5, Stroke::new(1.5, c.garis_isian));
            lukis.circle_filled(di(0.0, -3.4), 1.1, c.redup);
            goresan(vec![di(0.0, -0.8), di(0.0, 4.0)], c.redup);
        }
        Tanda::Dilewati => {
            lukis.circle_stroke(p, 7.5, Stroke::new(1.5, c.garis_isian));
            goresan(vec![di(-3.2, 0.0), di(3.2, 0.0)], c.redup);
        }
        Tanda::Berjalan => {
            lukis.circle_stroke(p, 7.5, Stroke::new(2.0, c.garis));
            let langkah = (ui.input(|i| i.time) * 8.0).floor() as f32;
            let awal = langkah * std::f32::consts::TAU / 8.0;
            let busur = (0..=10)
                .map(|n| p + Vec2::angled(awal + n as f32 * 0.17) * 7.5)
                .collect();
            lukis.add(Shape::line(busur, Stroke::new(2.4, c.aksen)));
        }
    }
    r
}

pub fn baris_tanda(ui: &mut Ui, jenis: Tanda, judul: RichText, pesan: &str) -> Response {
    ui.horizontal_top(|ui| {
        tanda(ui, jenis);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            ui.add_space(1.0);
            ui.add(egui::Label::new(judul).wrap());
            if !pesan.is_empty() {
                let warna_pesan = match jenis {
                    Tanda::Bahaya => warna(ui).bahaya,
                    Tanda::Awas => warna(ui).awas,
                    _ => warna(ui).redup,
                };
                ui.add(egui::Label::new(RichText::new(pesan).color(warna_pesan)).wrap());
            }
        });
    })
    .response
}

pub fn pemberitahuan(ui: &mut Ui, bahaya: bool, judul: &str, isi: &str) {
    let c = warna(ui);
    let (latar, tepi, jenis) = if bahaya {
        (c.latar_bahaya, c.bahaya, Tanda::Bahaya)
    } else {
        (c.latar_awas, c.awas, Tanda::Awas)
    };
    egui::Frame::new()
        .fill(latar)
        .stroke(Stroke::new(1.0, tepi.gamma_multiply(0.45)))
        .corner_radius(SUDUT)
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_top(|ui| {
                tanda(ui, jenis);
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing.y = 3.0;
                    ui.add_space(1.0);
                    ui.add(egui::Label::new(kuat(judul)).wrap());
                    if !isi.is_empty() {
                        ui.add(egui::Label::new(isi).wrap().selectable(true));
                    }
                });
            });
        });
}

pub fn batang(ui: &mut Ui, nama: &str, selesai: u64, total: u64, keterangan: &str) {
    let c = warna(ui);
    let bagian = (selesai as f64 / total.max(1) as f64).clamp(0.0, 1.0) as f32;
    ui.horizontal(|ui| {
        ui.spacing_mut().interact_size.y = 20.0;
        ui.label(kuat(nama));
        kanan(ui, 20.0, |ui| ui.label(redup(ui, keterangan)));
    });
    let (kotak, r) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 8.0), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(egui::accesskit::Role::ProgressIndicator, true, nama));
    r.ctx.accesskit_node_builder(r.id, |n| {
        n.set_numeric_value(f64::from(bagian * 100.0).round());
        n.set_min_numeric_value(0.0);
        n.set_max_numeric_value(100.0);
    });
    ui.painter().rect_filled(kotak, SUDUT, c.garis);
    let mut isi = kotak;
    isi.set_width(kotak.width() * bagian);
    ui.painter().rect_filled(isi, SUDUT, c.aksen);
}

pub fn kanan<R>(ui: &mut Ui, tinggi: f32, isi: impl FnOnce(&mut Ui) -> R) -> R {
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), tinggi),
        Layout::right_to_left(Align::Center),
        isi,
    )
    .inner
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terang_nisbi(c: Color32) -> f64 {
        let k = |v: u8| {
            let v = f64::from(v) / 255.0;
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * k(c.r()) + 0.7152 * k(c.g()) + 0.0722 * k(c.b())
    }

    fn kontras(a: Color32, b: Color32) -> f64 {
        let (a, b) = (terang_nisbi(a), terang_nisbi(b));
        (a.max(b) + 0.05) / (a.min(b) + 0.05)
    }

    #[test]
    fn semua_tulisan_cukup_kontras() {
        for c in [TERANG, GELAP] {
            for latar in [c.latar, c.kertas] {
                for tulisan in [c.teks, c.redup, c.aksen, c.baik, c.awas, c.bahaya] {
                    assert!(kontras(tulisan, latar) >= 4.5, "{tulisan:?} di {latar:?}");
                }
                assert!(kontras(c.garis_isian, latar) >= 3.0, "{:?}", c.garis_isian);
            }
            assert!(kontras(c.di_aksen, c.aksen) >= 4.5);
            assert!(kontras(c.di_aksen, c.aksen_sorot) >= 4.5);
            assert!(kontras(c.teks, c.latar_awas) >= 4.5);
            assert!(kontras(c.teks, c.latar_bahaya) >= 4.5);
            assert!(kontras(c.bahaya, c.latar_bahaya) >= 4.5);
        }
    }
}
