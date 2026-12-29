use std::path::PathBuf;

use eframe::egui::{Theme, Vec2, accesskit::Role};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

use crate::aplikasi::{Aplikasi, Keadaan};
use crate::bahasa::{Bahasa, SEMUA, VGA_HENTI};
use crate::contoh;
use crate::data::{Jawab, MATA, Putusan, Uji, mata};
use crate::jalan::{Papan, Tahap};
use crate::nilai::putuskan;

fn folder(nama: &str) -> PathBuf {
    let f = std::env::temp_dir().join(format!(
        "computer-checker-uji-{}-{nama}",
        std::process::id()
    ));
    std::fs::create_dir_all(&f).unwrap();
    f
}

fn buka(nama: &str, ukuran: Vec2, tema: Theme) -> Harness<'static, Aplikasi> {
    let f = folder(nama);
    let mut h = Harness::builder()
        .with_size(ukuran)
        .with_theme(tema)
        .build_eframe(move |cc| Aplikasi::baru(&cc.egui_ctx, f));
    h.run();
    h
}

fn gambar(h: &mut Harness<'static, Aplikasi>, nama: &str) {
    if let Some(f) = std::env::var_os("GAMBAR_LAYAR") {
        h.render()
            .unwrap()
            .save(PathBuf::from(f).join(format!("{nama}.png")))
            .unwrap();
    }
}

fn papan() -> Papan {
    Papan {
        info: Some(contoh::info()),
        hasil: contoh::hasil(),
        usai: true,
        ..Default::default()
    }
}

fn putusan(h: &Harness<'static, Aplikasi>) -> Putusan {
    match &h.state().keadaan {
        Keadaan::Hasil(s) => putuskan(&s.temuan),
        _ => panic!("belum ada hasil"),
    }
}

const BIASA: Vec2 = Vec2::new(380.0, 380.0);

#[test]
fn layar_awal() {
    let mut h = buka("awal", BIASA, Theme::Light);
    h.get_by_role_and_label(Role::Button, "Standard check, 15 min");
    gambar(&mut h, "1-awal");
    h.state_mut().terputus = Some(Tahap::Vga);
    h.run();
    gambar(&mut h, "2-awal-terputus");
    let mut h = buka("kecil", Vec2::new(340.0, 340.0), Theme::Dark);
    gambar(&mut h, "3-awal-kecil");
}

#[test]
fn hasil_baik_sampai_layak() {
    let mut h = buka("baik", BIASA, Theme::Light);
    h.state_mut().selesai(papan());
    h.run();
    assert_eq!(putusan(&h), Putusan::BelumLengkap);
    gambar(&mut h, "4-hasil-belum-lengkap");
    h.set_size(Vec2::new(380.0, 1100.0));
    h.run();
    h.get_by_role_and_label(Role::Button, "Check by eye")
        .click();
    h.run();
    assert_eq!(h.state().buka[3], Some(true));
    for (nama, _) in mata() {
        h.get_by_role_and_label(Role::Button, &format!("{nama}: Good"))
            .click();
        h.run();
    }
    assert_eq!(putusan(&h), Putusan::Sehat);
    gambar(&mut h, "5-hasil-layak");
    h.get_by_role_and_label(Role::Button, "Sound: Problem")
        .click();
    h.run();
    assert_eq!(putusan(&h), Putusan::Perhatikan);
    let isi: Vec<_> = std::fs::read_dir(folder("baik"))
        .unwrap()
        .filter_map(|f| f.ok()?.file_name().into_string().ok())
        .filter(|n| n.starts_with("Report PC-CONTOH"))
        .collect();
    assert_eq!(isi.len(), 2, "{isi:?}");
    assert!(isi.iter().any(|n| n.ends_with(".txt")));
}

#[test]
fn hasil_buruk() {
    let mut p = papan();
    let i = p.info.as_mut().unwrap();
    i.vga[0].inti = Some(1408);
    i.vga[0].nama = "NVIDIA GeForce GTX 1660 SUPER dengan nama yang sangat panjang sekali".into();
    i.monitor[0].hz_maks = 144;
    i.cakram[0].sehat = None;
    i.riwayat.galat_perangkat = Some(12);
    p.hasil.vga = Uji::Gagal(VGA_HENTI.into());
    let lebar = Vec2::new(380.0, 1500.0);
    for (nama, ukuran, tema, b) in [
        ("6-hasil-buruk-en", lebar, Theme::Light, Bahasa::En),
        ("6-hasil-buruk-id", lebar, Theme::Light, Bahasa::Id),
        ("6-hasil-buruk-zh-Hans", lebar, Theme::Light, Bahasa::Zh),
        (
            "7-hasil-buruk-gelap-sempit",
            Vec2::new(340.0, 1500.0),
            Theme::Dark,
            Bahasa::En,
        ),
    ] {
        let mut h = buka(nama, ukuran, tema);
        h.state_mut().ganti_bahasa(b);
        h.state_mut().selesai(p.clone());
        h.state_mut().jawab = [Jawab::Baik; MATA];
        h.run();
        assert_eq!(putusan(&h), Putusan::Masalah);
        gambar(&mut h, nama);
    }
}

#[test]
fn ganti_bahasa_tersimpan() {
    for (b, mulai) in SEMUA.into_iter().zip([
        "Quick check, 5 min",
        "Cek singkat, 5 menit",
        "快速检查, 5 分钟",
    ]) {
        let nama = format!("bahasa-{}", b.kode());
        let mut h = buka(&nama, BIASA, Theme::Light);
        assert_eq!(h.state().bahasa, Bahasa::En);
        h.state_mut().ganti_bahasa(b);
        h.run();
        h.get_by_role_and_label(Role::Button, mulai);
        gambar(&mut h, &format!("8-awal-{}", b.kode()));
        let mut h = buka(&nama, Vec2::new(380.0, 2600.0), Theme::Light);
        h.state_mut().buka = [Some(true); 4];
        assert_eq!(h.state().bahasa, b);
        h.state_mut().selesai(papan());
        h.run();
        gambar(&mut h, &format!("9-hasil-{}", b.kode()));
    }
}

#[test]
fn layar_berjalan() {
    for (b, henti) in SEMUA.into_iter().zip(["Stop", "Hentikan", "停止"]) {
        let mut h = buka(&format!("jalan-{}", b.kode()), BIASA, Theme::Light);
        h.state_mut().ganti_bahasa(b);
        let p = Papan {
            kini: Some(Tahap::Vga),
            baca: crate::nvml::Baca {
                suhu: Some(68),
                watt: Some(145),
                mhz: Some(2400),
                ..Default::default()
            },
            ..papan()
        };
        h.state_mut().keadaan = Keadaan::Jalan(crate::jalan::Kerja {
            papan: std::sync::Arc::new(std::sync::Mutex::new(Papan { usai: false, ..p })),
            berhenti: Default::default(),
            menit: 15,
        });
        h.step();
        h.step();
        h.get_by_role_and_label(Role::Button, henti);
        gambar(&mut h, &format!("10-berjalan-{}", b.kode()));
    }
}
