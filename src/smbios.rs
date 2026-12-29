use chrono::NaiveDate;

use crate::data::Keping;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Smbios {
    pub papan: String,
    pub bios: String,
    pub bios_tanggal: Option<NaiveDate>,
    pub prosesor: String,
    pub keping: Vec<Keping>,
}

struct Bagian<'a> {
    jenis: u8,
    isi: &'a [u8],
    teks: Vec<String>,
}

impl Bagian<'_> {
    fn u8(&self, di: usize) -> u8 {
        self.isi.get(di).copied().unwrap_or(0)
    }

    fn u16(&self, di: usize) -> u16 {
        u16::from_le_bytes([self.u8(di), self.u8(di + 1)])
    }

    fn u32(&self, di: usize) -> u32 {
        u32::from(self.u16(di)) | u32::from(self.u16(di + 2)) << 16
    }

    fn kata(&self, di: usize) -> String {
        match self.u8(di) {
            0 => String::new(),
            n => self
                .teks
                .get(usize::from(n) - 1)
                .cloned()
                .unwrap_or_default(),
        }
    }
}

fn pecah(tabel: &[u8]) -> Vec<Bagian<'_>> {
    let mut hasil = Vec::new();
    let mut di = 0;
    while di + 4 <= tabel.len() {
        let panjang = usize::from(tabel[di + 1]);
        if panjang < 4 || di + panjang > tabel.len() {
            break;
        }
        let isi = &tabel[di..di + panjang];
        let mut p = di + panjang;
        let mut teks = Vec::new();
        while p < tabel.len() && tabel[p] != 0 {
            let akhir = tabel[p..]
                .iter()
                .position(|b| *b == 0)
                .map_or(tabel.len(), |n| p + n);
            teks.push(String::from_utf8_lossy(&tabel[p..akhir]).trim().to_string());
            p = akhir + 1;
        }
        if teks.is_empty() {
            p += 1;
        }
        hasil.push(Bagian {
            jenis: tabel[di],
            isi,
            teks,
        });
        if tabel[di] == 127 {
            break;
        }
        di = p + 1;
    }
    hasil
}

fn jenis_ram(kode: u8) -> String {
    match kode {
        0x18 => "DDR3",
        0x1A => "DDR4",
        0x1E => "LPDDR4",
        0x22 => "DDR5",
        0x23 => "LPDDR5",
        _ => "",
    }
    .into()
}

fn gabung(bagian: &[String]) -> String {
    bagian
        .iter()
        .filter(|s| !s.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" ")
}

pub fn tanggal(teks: &str) -> Option<NaiveDate> {
    let b: Vec<u32> = teks
        .trim()
        .split('/')
        .map(|s| s.parse().ok())
        .collect::<Option<_>>()?;
    let [bulan, hari, tahun] = b[..] else {
        return None;
    };
    let tahun = match tahun {
        0..80 => 2000 + tahun,
        80..100 => 1900 + tahun,
        _ => tahun,
    };
    NaiveDate::from_ymd_opt(tahun as i32, bulan, hari).filter(|_| (1980..2100).contains(&tahun))
}

pub fn tulis_bios(versi: &str, mentah: &str) -> String {
    let t = tanggal(mentah).map_or_else(|| mentah.trim().to_string(), |t| t.to_string());
    [versi.trim(), &t]
        .into_iter()
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn umur_hari(tanggal: Option<NaiveDate>) -> Option<i64> {
    let hari = (chrono::Local::now().date_naive() - tanggal?).num_days();
    (hari >= 0).then_some(hari)
}

pub fn urai(tabel: &[u8]) -> Smbios {
    let mut s = Smbios::default();
    for b in pecah(tabel) {
        match b.jenis {
            0 if s.bios.is_empty() => {
                s.bios = tulis_bios(&b.kata(5), &b.kata(8));
                s.bios_tanggal = tanggal(&b.kata(8));
            }
            2 if s.papan.is_empty() => {
                s.papan = gabung(&[b.kata(4), b.kata(5)]);
            }
            4 if s.prosesor.is_empty() => s.prosesor = b.kata(0x10),
            17 => {
                let mentah = b.u16(0x0C);
                let mb = match mentah {
                    0 | 0xFFFF => 0,
                    0x7FFF => u64::from(b.u32(0x1C) & 0x7FFF_FFFF),
                    n if n & 0x8000 != 0 => u64::from(n & 0x7FFF) / 1024,
                    n => u64::from(n),
                };
                if mb == 0 {
                    continue;
                }
                s.keping.push(Keping {
                    slot: b.kata(0x10),
                    mb,
                    jenis: jenis_ram(b.u8(0x12)),
                    mts_pabrik: u32::from(b.u16(0x15)),
                    mts_dipakai: u32::from(b.u16(0x20)),
                    pembuat: b.kata(0x17),
                    nomor: b.kata(0x1A),
                });
            }
            _ => {}
        }
    }
    s
}

#[cfg(test)]
mod uji {
    use super::*;

    fn tambah(t: &mut Vec<u8>, jenis: u8, isi: &[(usize, &[u8])], panjang: usize, teks: &[&str]) {
        let mut b = vec![0u8; panjang];
        b[0] = jenis;
        b[1] = panjang as u8;
        for (di, nilai) in isi {
            b[*di..*di + nilai.len()].copy_from_slice(nilai);
        }
        t.extend(b);
        for s in teks {
            t.extend(s.as_bytes());
            t.push(0);
        }
        if teks.is_empty() {
            t.push(0);
        }
        t.push(0);
    }

    #[test]
    fn membaca_dua_keping_ddr5() {
        let mut t = Vec::new();
        tambah(&mut t, 1, &[], 27, &[]);
        tambah(
            &mut t,
            2,
            &[(4, &[1]), (5, &[2])],
            15,
            &["MSI", "PRO B760M"],
        );
        for slot in ["DIMM A2", "DIMM B2"] {
            tambah(
                &mut t,
                17,
                &[
                    (0x0C, &16384u16.to_le_bytes()),
                    (0x10, &[1]),
                    (0x12, &[0x22]),
                    (0x15, &6000u16.to_le_bytes()),
                    (0x17, &[2]),
                    (0x1A, &[3]),
                    (0x20, &4800u16.to_le_bytes()),
                ],
                0x54,
                &[slot, "Team", "UD5-6000 "],
            );
        }
        tambah(&mut t, 17, &[], 0x54, &["KOSONG"]);
        tambah(&mut t, 127, &[], 4, &[]);
        let s = urai(&t);
        assert_eq!(s.papan, "MSI PRO B760M");
        assert_eq!(s.keping.len(), 2);
        assert_eq!(s.keping[1].slot, "DIMM B2");
        assert_eq!(s.keping[0].jenis, "DDR5");
        assert_eq!(s.keping[0].mb, 16384);
        assert_eq!(s.keping[0].mts_dipakai, 4800);
        assert_eq!(s.keping[0].nomor, "UD5-6000");
    }

    #[test]
    fn tanggal_bios_bulan_dulu() {
        let mut t = Vec::new();
        tambah(
            &mut t,
            0,
            &[(4, &[1]), (5, &[2]), (8, &[3])],
            24,
            &["AMI", "E1.1D", "03/07/2024"],
        );
        let s = urai(&t);
        assert_eq!(s.bios, "E1.1D, 2024-03-07");
        assert_eq!(s.bios_tanggal, NaiveDate::from_ymd_opt(2024, 3, 7));
        assert_eq!(tanggal("12/31/19"), NaiveDate::from_ymd_opt(2019, 12, 31));
        for salah in [
            "",
            "31/12/2019",
            "2019-12-31",
            "00/00/0000",
            "1/2/3/4",
            "01/01/0200",
        ] {
            assert_eq!(tanggal(salah), None, "{salah}");
        }
        assert_eq!(tulis_bios("F5", "To be filled"), "F5, To be filled");
        assert_eq!(tulis_bios("F5", ""), "F5");
        assert_eq!(umur_hari(NaiveDate::from_ymd_opt(2099, 1, 1)), None);
    }

    #[test]
    fn data_rusak_tidak_membuat_macet() {
        for n in 0..64 {
            urai(&vec![17u8; n]);
            urai(&vec![0xFFu8; n]);
        }
        urai(&[17, 4, 0, 0, b'a']);
    }
}
