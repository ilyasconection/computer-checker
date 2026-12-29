use crate::data::*;

pub fn info() -> Info {
    let keping = |slot: &str| Keping {
        slot: slot.into(),
        mb: 16384,
        jenis: "DDR5".into(),
        mts_pabrik: 5600,
        mts_dipakai: 5600,
        pembuat: "Example".into(),
        nomor: "DDR5-5600-16".into(),
    };
    Info {
        komputer: "PC-CONTOH".into(),
        prosesor: "Intel(R) Core(TM) i5-14400F".into(),
        utas: 16,
        papan: "Example B760M".into(),
        bios: "Example 1.20, 2026-03-07".into(),
        bios_umur_hari: Some(290),
        uefi: Some(true),
        secure_boot: Some(true),
        tpm: Some(Tpm::Versi(2)),
        ram_mb: 32600,
        keping: vec![keping("DIMM A2"), keping("DIMM B2")],
        cakram: vec![Cakram {
            nomor: 0,
            nama: "Example NVMe 1TB".into(),
            byte: 1_000_204_886_016,
            jenis: JenisCakram::Nvme,
            usb: false,
            sistem: true,
            sehat: Some(Kesehatan {
                terpakai_persen: Some(4),
                jam_nyala: Some(1830),
                ditulis_tb: Some(12.4),
                suhu: Some(41),
                galat_media: Some(0),
                mati_paksa: Some(9),
                cadangan: Some((100, 10)),
                peringatan: false,
            }),
        }],
        vga: vec![Vga {
            nama: "NVIDIA GeForce RTX 5060".into(),
            vram_mb: 8151,
            pabrik: 0x10DE,
            perangkat: 0x2D05,
            merek: 0x10B0,
            inti: Some(3840),
            lebar_bit: Some(128),
            driver: "591.44".into(),
            nvml: true,
        }],
        monitor: vec![Monitor {
            gdi: r"\\.\DISPLAY1".into(),
            nama: "Example 360".into(),
            lebar: 1920,
            tinggi: 1080,
            hz: 360,
            hz_maks: 360,
            tahun: Some(2025),
            inci: Some(24.5),
        }],
        jaringan: vec!["LAN".into(), "Wi-Fi".into()],
        sistem: "Windows 11 Home".into(),
        windows_aktif: Some(true),
        windows_kanal: vec!["Retail".into()],
        sistem_umur_hari: Some(240),
        riwayat: Riwayat {
            didukung: true,
            terbaca: true,
            mati_mendadak: Some(0),
            layar_biru: Some(0),
            galat_perangkat: Some(0),
            galat_cakram: Some(0),
            galat_vga: Some(0),
            log_mulai_hari: Some(200),
            ..Default::default()
        },
        admin: false,
    }
}

pub fn hasil() -> HasilUji {
    let vga = HasilVga {
        detik: 300,
        vram_mb: 6656,
        suhu_maks: Some(68),
        watt_maks: Some(145),
        mhz_akhir: Some(2670),
        jalur: Some((5, 8, 8)),
        ..Default::default()
    };
    HasilUji {
        ssd: Uji::Selesai(HasilSsd {
            baca_mbs: 5200.0,
            tulis_mbs: 4100.0,
            galat: 0,
            mb: 4096,
        }),
        ram: Uji::Selesai(HasilRam {
            detik: 240,
            galat: 0,
            mb: 25600,
            putaran: 6,
        }),
        cpu: Uji::Selesai(HasilCpu {
            detik: 180,
            galat: 0,
            turun_persen: 12.0,
        }),
        vga: Uji::Selesai(vga.clone()),
        penuh: Uji::Selesai(vga),
    }
}
