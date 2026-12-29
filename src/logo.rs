use std::io::Cursor;
use std::time::Duration;

use eframe::egui::{
    self, ColorImage, Context, Sense, TextureHandle, TextureOptions, Ui, Vec2, WidgetInfo,
};
use image::codecs::gif::GifDecoder;
use image::imageops::{FilterType, resize};
use image::{AnimationDecoder, RgbaImage};

const ISI: &[u8] = include_bytes!(env!("LOGO"));
const TINGGI: u32 = 160;

pub struct Logo {
    bingkai: Vec<(TextureHandle, f64)>,
    lama: f64,
}

fn urai(isi: &[u8]) -> Vec<(RgbaImage, f64)> {
    if isi.starts_with(b"GIF8") {
        return GifDecoder::new(Cursor::new(isi))
            .map(|g| {
                g.into_frames()
                    .map_while(Result::ok)
                    .map(|b| {
                        let lama = Duration::from(b.delay()).as_secs_f64();
                        (b.into_buffer(), if lama < 0.02 { 0.1 } else { lama })
                    })
                    .collect()
            })
            .unwrap_or_default();
    }
    image::load_from_memory(isi)
        .map(|g| vec![(g.into_rgba8(), 1.0)])
        .unwrap_or_default()
}

fn nomor(lama: impl Iterator<Item = f64>, total: f64, waktu: f64) -> (usize, f64) {
    let di = waktu.rem_euclid(total.max(0.02));
    let mut lewat = 0.0;
    let mut akhir = 0;
    for (n, l) in lama.enumerate() {
        lewat += l;
        akhir = n;
        if di < lewat {
            break;
        }
    }
    (akhir, (lewat - di).max(0.01))
}

impl Logo {
    pub fn baru(ctx: &Context) -> Self {
        let bingkai: Vec<_> = urai(ISI)
            .into_iter()
            .enumerate()
            .map(|(n, (g, lama))| {
                let g = if g.height() > TINGGI {
                    let lebar = (g.width() * TINGGI / g.height()).max(1);
                    resize(&g, lebar, TINGGI, FilterType::Triangle)
                } else {
                    g
                };
                let ukuran = [g.width() as usize, g.height() as usize];
                let isi = ColorImage::from_rgba_unmultiplied(ukuran, g.as_raw());
                (
                    ctx.load_texture(format!("logo-{n}"), isi, TextureOptions::LINEAR),
                    lama,
                )
            })
            .collect();
        let lama = bingkai.iter().map(|b| b.1).sum();
        Self { bingkai, lama }
    }

    pub fn gambar(&self, ui: &mut Ui, tinggi: f32) {
        let (n, sisa) = nomor(
            self.bingkai.iter().map(|b| b.1),
            self.lama,
            ui.input(|i| i.time),
        );
        let Some((gambar, _)) = self.bingkai.get(n) else {
            return;
        };
        let asal = gambar.resolution_vec2();
        let skala = (tinggi / asal.y).min(ui.available_width() / asal.x);
        let r = ui.add(
            egui::Image::new((gambar.id(), asal * skala))
                .fit_to_exact_size(Vec2::new(asal.x * skala, tinggi))
                .sense(Sense::hover()),
        );
        r.widget_info(|| {
            WidgetInfo::labeled(egui::accesskit::Role::Image, true, "Computer Checker")
        });
        if self.bingkai.len() > 1 {
            ui.ctx()
                .request_repaint_after(Duration::from_secs_f64(sisa));
        }
    }
}

#[cfg(test)]
mod uji {
    use super::*;
    use image::codecs::gif::GifEncoder;
    use image::{Delay, Frame, Rgba};

    #[test]
    fn gif_bergerak_terbaca() {
        let mut b = Vec::new();
        {
            let mut e = GifEncoder::new(&mut b);
            for (warna, ms) in [(10, 100), (200, 300)] {
                e.encode_frame(Frame::from_parts(
                    RgbaImage::from_pixel(8, 6, Rgba([warna, 0, 0, 255])),
                    0,
                    0,
                    Delay::from_numer_denom_ms(ms, 1),
                ))
                .unwrap();
            }
        }
        let g = urai(&b);
        assert_eq!(g.len(), 2);
        assert!((g[1].1 - 0.3).abs() < 1e-6);
        let lama = || g.iter().map(|x| x.1);
        assert_eq!(nomor(lama(), 0.4, 0.05).0, 0);
        assert_eq!(nomor(lama(), 0.4, 0.2).0, 1);
        assert_eq!(nomor(lama(), 0.4, 0.45).0, 0);
        assert!(urai(b"GIF89arusak").is_empty());
        assert!(!urai(ISI).is_empty());
    }
}
