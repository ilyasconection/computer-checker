use std::path::PathBuf;

use crate::bahasa::{f, kini, t};
use crate::data::{HasilUji, Info, Nilai, Temuan};
use crate::nilai::{KELOMPOK, putuskan, ringkas};

fn aman(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

pub fn nama_nilai(n: Nilai) -> &'static str {
    match n {
        Nilai::Info => t!("Info", "Info", "信息"),
        Nilai::Baik => t!("Good", "Baik", "正常"),
        Nilai::Belum => t!("Not checked", "Belum dicek", "未检查"),
        Nilai::Awas => t!("Ask", "Tanyakan", "需询问"),
        Nilai::Bahaya => t!("Problem", "Masalah", "问题"),
    }
}

pub fn html(info: &Info, temuan: &[Temuan], waktu: &str) -> String {
    let putusan = putuskan(temuan);
    let mut isi = String::new();
    for k in KELOMPOK {
        isi += &format!("<h2>{}</h2><table>", k.judul());
        for t in temuan.iter().filter(|t| t.kelompok == k) {
            let kelas = format!("{:?}", t.nilai).to_lowercase();
            isi += &format!(
                "<tr><td class=\"n {kelas}\">{}</td><th>{}</th><td>{}{}</td></tr>",
                nama_nilai(t.nilai),
                aman(&t.nama),
                aman(&t.isi),
                if t.saran.is_empty() {
                    String::new()
                } else {
                    format!("<p>{}</p>", aman(&t.saran))
                }
            );
        }
        isi += "</table>";
    }
    format!(
        "<!doctype html><html lang=\"{kode}\"><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width\"><title>Computer Checker {komputer}</title><style>\
body{{font:15px/1.5 'Segoe UI','Microsoft YaHei',Arial,sans-serif;color:#1b232c;max-width:820px;margin:32px auto;padding:0 20px}}\
h1{{font-size:26px;margin:0}}h2{{font-size:17px;margin:28px 0 6px}}\
table{{width:100%;border-collapse:collapse}}td,th{{border-top:1px solid #dae0e5;padding:8px 10px 8px 0;text-align:left;vertical-align:top}}\
th{{width:210px;font-weight:600}}.n{{width:92px;font-weight:600}}p{{margin:2px 0 0;color:#54606c}}\
.baik{{color:#1c6b44}}.awas{{color:#835300}}.bahaya{{color:#ae231c}}.belum,.info{{color:#54606c}}\
</style><h1>{judul}</h1><p>{ringkasan}</p><p>{waktu} · {komputer} · {sistem}</p>{isi}</html>",
        komputer = aman(&info.komputer),
        kode = kini().kode(),
        judul = putusan.judul(),
        ringkasan = ringkas(temuan),
        sistem = aman(&info.sistem),
    )
}

pub struct Isi<'a> {
    pub info: &'a Info,
    pub hasil: &'a HasilUji,
    pub temuan: &'a [Temuan],
    pub waktu: &'a str,
    pub menit: u32,
}

pub fn teks(l: &Isi) -> String {
    let (versi, waktu, menit) = (env!("CARGO_PKG_VERSION"), l.waktu, l.menit);
    let (komputer, sistem) = (&l.info.komputer, &l.info.sistem);
    let (judul, ringkasan) = (putuskan(l.temuan).judul().to_uppercase(), ringkas(l.temuan));
    let mut s = f!(
        "COMPUTER CHECKER REPORT\nApp version: {versi}\nTime: {waktu}\nComputer: {komputer}\nSystem: {sistem}\nLength of check: {menit} minutes\n\nRESULT: {judul}\n{ringkasan}\n",
        "LAPORAN COMPUTER CHECKER\nVersi aplikasi: {versi}\nWaktu: {waktu}\nKomputer: {komputer}\nSistem: {sistem}\nLama pemeriksaan: {menit} menit\n\nKESIMPULAN: {judul}\n{ringkasan}\n",
        "COMPUTER CHECKER 检查报告\n应用版本：{versi}\n时间：{waktu}\n电脑：{komputer}\n系统：{sistem}\n检查时长：{menit} 分钟\n\n结论：{judul}\n{ringkasan}\n"
    );
    for k in KELOMPOK {
        s += &format!("\n== {} ==\n", k.judul().to_uppercase());
        for t in l.temuan.iter().filter(|t| t.kelompok == k) {
            s += &format!("[{}] {}: {}\n", nama_nilai(t.nilai), t.nama, t.isi);
            if !t.saran.is_empty() {
                s += &format!("    {}\n", t.saran);
            }
        }
    }
    s += &format!(
        "\n== DATA ==\nPerangkat = {:#?}\n\nHasil uji = {:#?}\n",
        l.info, l.hasil
    );
    s
}

pub fn simpan(folder: &std::path::Path, l: &Isi) -> Option<PathBuf> {
    let komputer: String = l
        .info
        .komputer
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
        .collect();
    let nama = format!("Report {komputer} {}", l.waktu.replace(':', "."));
    let jalur = folder.join(format!("{nama}.html"));
    let txt = format!("\u{feff}{}", teks(l).replace('\n', "\r\n"));
    std::fs::write(folder.join(format!("{nama}.txt")), txt).ok()?;
    std::fs::write(&jalur, html(l.info, l.temuan, l.waktu)).ok()?;
    Some(jalur)
}

#[cfg(test)]
mod uji {
    use super::*;
    use crate::contoh;

    #[test]
    fn laporan_memuat_semua_dan_aman() {
        let mut info = contoh::info();
        info.vga[0].nama = "<script>5060".into();
        let t = crate::nilai::periksa(&info, &contoh::hasil(), &Default::default(), None);
        let h = html(&info, &t, "2026-12-29 15:00");
        assert!(!h.contains("<script>"));
        for x in &t {
            assert!(h.contains(&aman(&x.nama)), "{}", x.nama);
        }
        let l = teks(&Isi {
            info: &info,
            hasil: &contoh::hasil(),
            temuan: &t,
            waktu: "2026-12-29 15:00",
            menit: 15,
        });
        for x in &t {
            assert!(l.contains(&format!("{}: {}", x.nama, x.isi)), "{}", x.nama);
        }
        for wajib in ["== DATA ==", "jam_nyala", "baca_mbs", "suhu_maks"] {
            assert!(l.contains(wajib), "{wajib}");
        }
    }
}
