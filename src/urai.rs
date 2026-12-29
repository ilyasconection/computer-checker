use crate::data::Kesehatan;

fn u128_le(b: &[u8]) -> u128 {
    let mut n = [0u8; 16];
    n[..b.len()].copy_from_slice(b);
    u128::from_le_bytes(n)
}

pub fn nvme(log: &[u8]) -> Option<Kesehatan> {
    if log.len() < 512 || log[..200].iter().all(|b| *b == 0) {
        return None;
    }
    let angka = |di: usize| u64::try_from(u128_le(&log[di..di + 16])).unwrap_or(u64::MAX);
    let kelvin = i32::from(u16::from_le_bytes([log[1], log[2]]));
    Some(Kesehatan {
        peringatan: log[0] & 0b0001_1101 != 0,
        suhu: (kelvin > 200).then_some(kelvin - 273),
        cadangan: Some((u32::from(log[3]), u32::from(log[4]))),
        terpakai_persen: Some(u32::from(log[5])),
        ditulis_tb: Some(angka(48) as f64 * 512_000.0 / 1e12),
        jam_nyala: Some(angka(128)),
        mati_paksa: Some(angka(144)),
        galat_media: Some(angka(160)),
    })
}

pub fn sata(data: &[u8]) -> Option<Kesehatan> {
    if data.len() < 362 {
        return None;
    }
    let mut k = Kesehatan::default();
    let mut ada = false;
    let mut rusak = 0;
    for i in 0..30 {
        let b = &data[2 + i * 12..14 + i * 12];
        let nilai = u32::from(b[3]);
        let mentah = u64::try_from(u128_le(&b[5..11])).unwrap_or(0);
        match b[0] {
            0 => continue,
            5 | 197 | 198 => rusak += mentah & 0xFFFF_FFFF,
            9 => k.jam_nyala = Some(mentah & 0xFFFF_FFFF),
            194 => k.suhu = Some((mentah & 0xFF) as i32),
            177 | 202 | 231 | 233 if nilai <= 100 && k.terpakai_persen.is_none() => {
                k.terpakai_persen = Some(100 - nilai);
            }
            _ => {}
        }
        ada = true;
    }
    k.galat_media = Some(rusak);
    ada.then_some(k)
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Edid {
    pub nama: String,
    pub tahun: Option<u32>,
    pub inci: Option<f32>,
    pub hz_maks: u32,
    pub ukuran: (u32, u32),
}

pub fn edid(b: &[u8]) -> Option<Edid> {
    if b.len() < 128 || b[..8] != [0, 255, 255, 255, 255, 255, 255, 0] {
        return None;
    }
    let kode = u16::from_be_bytes([b[8], b[9]]);
    let huruf = |geser: u16| char::from(b'@' + ((kode >> geser) & 31) as u8);
    let mut nama = String::new();
    let (mut hz_maks, mut ukuran) = (0, (0, 0));
    for i in 0..4 {
        let d = &b[54 + i * 18..72 + i * 18];
        if d[..4] == [0, 0, 0, 0xFC] {
            nama = String::from_utf8_lossy(&d[5..])
                .trim_matches(|c: char| c.is_whitespace() || c == '\0')
                .to_string();
        }
        if d[..4] == [0, 0, 0, 0xFD] {
            hz_maks = u32::from(d[6]) + if d[4] & 2 != 0 { 255 } else { 0 };
        }
        if i == 0 && (d[0] != 0 || d[1] != 0) {
            ukuran = (
                u32::from(d[2]) | u32::from(d[4] >> 4) << 8,
                u32::from(d[5]) | u32::from(d[7] >> 4) << 8,
            );
        }
    }
    if nama.is_empty() {
        nama = format!(
            "{}{}{} {:04X}",
            huruf(10),
            huruf(5),
            huruf(0),
            u16::from_le_bytes([b[10], b[11]])
        );
    }
    let (l, t) = (f32::from(b[21]), f32::from(b[22]));
    Some(Edid {
        nama,
        tahun: (b[17] > 0).then_some(1990 + u32::from(b[17])),
        inci: (l > 0.0 && t > 0.0).then_some(l.hypot(t) / 2.54),
        hz_maks,
        ukuran,
    })
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn log_nvme() {
        let mut b = vec![0u8; 512];
        b[1..3].copy_from_slice(&313u16.to_le_bytes());
        b[3] = 100;
        b[4] = 10;
        b[5] = 7;
        b[48..56].copy_from_slice(&20_000_000u64.to_le_bytes());
        b[128..136].copy_from_slice(&2400u64.to_le_bytes());
        let k = nvme(&b).unwrap();
        assert_eq!(k.suhu, Some(40));
        assert_eq!(k.terpakai_persen, Some(7));
        assert_eq!(k.jam_nyala, Some(2400));
        assert!((k.ditulis_tb.unwrap() - 10.24).abs() < 0.001);
        assert!(!k.peringatan);
        assert_eq!(nvme(&[0; 512]), None);
    }

    #[test]
    fn smart_sata() {
        let mut b = vec![0u8; 512];
        b[2] = 9;
        b[7..9].copy_from_slice(&5000u16.to_le_bytes());
        b[14] = 5;
        b[19] = 3;
        let k = sata(&b).unwrap();
        assert_eq!(k.jam_nyala, Some(5000));
        assert_eq!(k.galat_media, Some(3));
        assert_eq!(sata(&[0; 512]), None);
    }

    #[test]
    fn edid_monitor() {
        let mut b = vec![0u8; 128];
        b[1..7].fill(255);
        b[17] = 35;
        b[21] = 54;
        b[22] = 30;
        b[54..59].copy_from_slice(&[0, 0, 0, 0xFC, 0]);
        b[59..72].copy_from_slice(b"XYZ 360\n     ");
        b[72..80].copy_from_slice(&[0, 0, 0, 0xFD, 2, 48, 105, 0]);
        b[90..98].copy_from_slice(&[1, 1, 0x80, 0, 0x70, 0x38, 0, 0x40]);
        let e = edid(&b).unwrap();
        assert_eq!(e.hz_maks, 360);
        assert_eq!(e.nama, "XYZ 360");
        assert_eq!(e.tahun, Some(2025));
        assert!((e.inci.unwrap() - 24.3).abs() < 0.2);
        assert_eq!(edid(&[0; 128]), None);
    }
}
