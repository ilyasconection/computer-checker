use std::collections::BTreeSet;
use std::ffi::c_void;
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{
    CloseHandle, GENERIC_READ, GENERIC_WRITE, HANDLE, HLOCAL, LocalFree,
};
use windows::Win32::Graphics::Dwm::DwmFlush;
use windows::Win32::Graphics::Dxgi::{
    CreateDXGIFactory1, DXGI_ADAPTER_FLAG_SOFTWARE, IDXGIFactory1,
};
use windows::Win32::Graphics::Gdi::{
    CDS_FULLSCREEN, CDS_TYPE, ChangeDisplaySettingsExW, DEVMODEW, DISP_CHANGE_SUCCESSFUL,
    DISPLAY_DEVICEW, DM_DISPLAYFREQUENCY, DM_PELSHEIGHT, DM_PELSWIDTH, ENUM_CURRENT_SETTINGS,
    ENUM_DISPLAY_SETTINGS_MODE, EnumDisplayDevicesW, EnumDisplaySettingsW,
};
use windows::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};
use windows::Win32::Storage::FileSystem::{
    CREATE_ALWAYS, CreateFileW, FILE_BEGIN, FILE_FLAG_DELETE_ON_CLOSE, FILE_FLAG_NO_BUFFERING,
    FILE_FLAG_WRITE_THROUGH, FILE_FLAGS_AND_ATTRIBUTES, FILE_SHARE_MODE, FILE_SHARE_READ,
    FILE_SHARE_WRITE, GetDiskFreeSpaceExW, OPEN_EXISTING, ReadFile, SetFilePointerEx, WriteFile,
};
use windows::Win32::System::EventLog::{
    EVT_HANDLE, EvtClose, EvtNext, EvtQuery, EvtQueryChannelPath, EvtQueryForwardDirection,
    EvtRender, EvtRenderEventXml,
};
use windows::Win32::System::IO::DeviceIoControl;
use windows::Win32::System::Ioctl::{
    IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, IOCTL_STORAGE_QUERY_PROPERTY, SMART_RCV_DRIVE_DATA,
};
use windows::Win32::System::Power::{
    ES_CONTINUOUS, ES_DISPLAY_REQUIRED, ES_SYSTEM_REQUIRED, SetThreadExecutionState,
};
use windows::Win32::System::Registry::{
    HKEY, HKEY_LOCAL_MACHINE, KEY_READ, REG_VALUE_TYPE, RRF_RT_ANY, RRF_RT_REG_DWORD,
    RRF_RT_REG_SZ, RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW,
};
use windows::Win32::System::SystemInformation::{
    FIRMWARE_TABLE_PROVIDER, FIRMWARE_TYPE, FirmwareTypeBios, FirmwareTypeUefi, GetFirmwareType,
    GetSystemFirmwareTable, GlobalMemoryStatusEx, MEMORYSTATUSEX,
};
use windows::Win32::System::Threading::{
    GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_BELOW_NORMAL,
};
use windows::Win32::UI::Shell::{IsUserAnAdmin, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK, MessageBoxW, SW_SHOWNORMAL};
use windows::core::{GUID, HRESULT, HSTRING, PCWSTR, PWSTR, w};

use crate::bahasa::Galat;
use crate::data::{Cakram, Info, JenisCakram, Kesehatan, Monitor, Riwayat, Tpm, Vga};
use crate::nvml::Nvml;
use crate::{smbios, urai};

fn dari_lebar(b: &[u16]) -> String {
    let n = b.iter().position(|c| *c == 0).unwrap_or(b.len());
    String::from_utf16_lossy(&b[..n]).trim().to_string()
}

fn reg_teks(kunci: &str, nama: &str) -> Option<String> {
    let mut b = [0u16; 512];
    let mut n = std::mem::size_of_val(&b) as u32;
    unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            &HSTRING::from(kunci),
            &HSTRING::from(nama),
            RRF_RT_REG_SZ,
            None,
            Some(b.as_mut_ptr().cast()),
            Some(&mut n),
        )
    }
    .is_ok()
    .then(|| dari_lebar(&b))
    .filter(|s| !s.is_empty())
}

fn reg_angka(kunci: &str, nama: &str) -> Option<u32> {
    let mut v = 0u32;
    let mut n = 4;
    unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            &HSTRING::from(kunci),
            &HSTRING::from(nama),
            RRF_RT_REG_DWORD,
            None,
            Some((&raw mut v).cast()),
            Some(&mut n),
        )
    }
    .is_ok()
    .then_some(v)
}

fn reg_byte(kunci: &str, nama: &str) -> Option<Vec<u8>> {
    let mut b = vec![0u8; 1024];
    let mut n = b.len() as u32;
    let mut jenis = REG_VALUE_TYPE(0);
    unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            &HSTRING::from(kunci),
            &HSTRING::from(nama),
            RRF_RT_ANY,
            Some(&mut jenis),
            Some(b.as_mut_ptr().cast()),
            Some(&mut n),
        )
    }
    .is_ok()
    .then(|| {
        b.truncate(n as usize);
        b
    })
}

fn reg_anak(kunci: &str) -> Vec<String> {
    let mut hasil = Vec::new();
    unsafe {
        let mut h = HKEY::default();
        if RegOpenKeyExW(
            HKEY_LOCAL_MACHINE,
            &HSTRING::from(kunci),
            None,
            KEY_READ,
            &mut h,
        )
        .is_err()
        {
            return hasil;
        }
        for i in 0.. {
            let mut b = [0u16; 256];
            let mut n = 256;
            if RegEnumKeyExW(
                h,
                i,
                Some(PWSTR(b.as_mut_ptr())),
                &mut n,
                None,
                None,
                None,
                None,
            )
            .is_err()
            {
                break;
            }
            hasil.push(dari_lebar(&b));
        }
        let _ = RegCloseKey(h);
    }
    hasil
}

fn baca_smbios() -> smbios::Smbios {
    let rsmb = FIRMWARE_TABLE_PROVIDER(u32::from_be_bytes(*b"RSMB"));
    unsafe {
        let n = GetSystemFirmwareTable(rsmb, 0, None);
        let mut b = vec![0u8; n as usize];
        GetSystemFirmwareTable(rsmb, 0, Some(&mut b));
        smbios::urai(b.get(8..).unwrap_or_default())
    }
}

fn baca_uefi() -> Option<bool> {
    let mut jenis = FIRMWARE_TYPE::default();
    unsafe { GetFirmwareType(&mut jenis) }.ok()?;
    [(FirmwareTypeUefi, true), (FirmwareTypeBios, false)]
        .into_iter()
        .find_map(|(j, uefi)| (j == jenis).then_some(uefi))
}

fn baca_tpm() -> Option<Tpm> {
    type Cek = unsafe extern "system" fn(u32, *mut [u32; 4]) -> u32;
    const TIDAK_ADA: u32 = 0x8028_400F;
    let mut b = [0u32; 4];
    let kode = unsafe {
        let p = pustaka_sistem("tbs.dll")?;
        let f = p.get::<Cek>(b"Tbsi_GetDeviceInfo\0").ok()?;
        f(size_of_val(&b) as u32, &mut b)
    };
    match (kode, b[1]) {
        (0, 1) => Some(Tpm::Versi(1)),
        (0, 2) => Some(Tpm::Versi(2)),
        (TIDAK_ADA, _) => Some(Tpm::Tidak),
        _ => None,
    }
}

pub fn memori_mb() -> (u64, u64) {
    let mut m = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    match unsafe { GlobalMemoryStatusEx(&mut m) } {
        Ok(()) => (m.ullTotalPhys >> 20, m.ullAvailPhys >> 20),
        Err(_) => (0, 0),
    }
}

fn buka_alat(jalur: &str, akses: u32) -> Option<HANDLE> {
    unsafe {
        CreateFileW(
            &HSTRING::from(jalur),
            akses,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            None,
            OPEN_EXISTING,
            FILE_FLAGS_AND_ATTRIBUTES(0),
            None,
        )
    }
    .ok()
}

fn kendali(h: HANDLE, kode: u32, masuk: &[u8], keluar: usize) -> Option<Vec<u8>> {
    let mut b = vec![0u8; keluar];
    let mut n = 0;
    unsafe {
        DeviceIoControl(
            h,
            kode,
            Some(masuk.as_ptr().cast::<c_void>()).filter(|_| !masuk.is_empty()),
            masuk.len() as u32,
            Some(b.as_mut_ptr().cast()),
            keluar as u32,
            Some(&mut n),
            None,
        )
    }
    .ok()?;
    b.truncate(n as usize);
    Some(b)
}

fn u32_di(b: &[u8], di: usize) -> u32 {
    b.get(di..di + 4)
        .map_or(0, |s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]))
}

fn sehat_nvme(h: HANDLE) -> Option<Kesehatan> {
    for properti in [50u32, 49] {
        let mut m = Vec::new();
        for n in [properti, 0, 3, 2, 2, 0, 40, 512, 0, 0, 0, 0] {
            m.extend(n.to_le_bytes());
        }
        m.resize(48 + 512, 0);
        if let Some(b) = kendali(h, IOCTL_STORAGE_QUERY_PROPERTY, &m, 48 + 512)
            && b.len() >= 560
        {
            let mulai = 8 + u32_di(&b, 8 + 16) as usize;
            if let Some(k) = b.get(mulai..mulai + 512).and_then(urai::nvme) {
                return Some(k);
            }
        }
    }
    None
}

fn sehat_sata(nomor: u32) -> Option<Kesehatan> {
    let h = buka_alat(
        &format!(r"\\.\PhysicalDrive{nomor}"),
        GENERIC_READ.0 | GENERIC_WRITE.0,
    )?;
    let mut m = vec![0u8; 33];
    m[..4].copy_from_slice(&512u32.to_le_bytes());
    m[4..11].copy_from_slice(&[0xD0, 1, 1, 0x4F, 0xC2, 0xA0, 0xB0]);
    let b = kendali(h, SMART_RCV_DRIVE_DATA, &m, 16 + 512 + 1);
    unsafe {
        let _ = CloseHandle(h);
    }
    b.and_then(|b| urai::sata(b.get(16..)?))
}

fn nomor_sistem() -> Option<u32> {
    const IOCTL_STORAGE_GET_DEVICE_NUMBER: u32 = 0x2D1080;
    let huruf = std::env::var("SystemDrive").unwrap_or_else(|_| "C:".into());
    let h = buka_alat(&format!(r"\\.\{huruf}"), 0)?;
    let b = kendali(h, IOCTL_STORAGE_GET_DEVICE_NUMBER, &[], 12);
    unsafe {
        let _ = CloseHandle(h);
    }
    b.map(|b| u32_di(&b, 4))
}

fn baca_cakram() -> Vec<Cakram> {
    let sistem = nomor_sistem();
    let mut hasil = Vec::new();
    for nomor in 0..16 {
        let Some(h) = buka_alat(&format!(r"\\.\PhysicalDrive{nomor}"), 0) else {
            continue;
        };
        let tanya = |p: u32| {
            let mut m = p.to_le_bytes().to_vec();
            m.resize(12, 0);
            kendali(h, IOCTL_STORAGE_QUERY_PROPERTY, &m, 1024)
        };
        let uraian = tanya(0).unwrap_or_default();
        let kata = |di: usize| -> String {
            match u32_di(&uraian, di) as usize {
                0 => String::new(),
                n => uraian
                    .get(n..)
                    .map(|s| {
                        let akhir = s.iter().position(|b| *b == 0).unwrap_or(s.len());
                        String::from_utf8_lossy(&s[..akhir]).trim().to_string()
                    })
                    .unwrap_or_default(),
            }
        };
        let bus = u32_di(&uraian, 28);
        let berputar = tanya(7).is_some_and(|b| b.get(8) == Some(&1));
        let byte = kendali(h, IOCTL_DISK_GET_DRIVE_GEOMETRY_EX, &[], 256)
            .and_then(|b| Some(u64::from_le_bytes(b.get(24..32)?.try_into().ok()?)))
            .unwrap_or(0);
        let jenis = match bus {
            17 => JenisCakram::Nvme,
            _ if berputar => JenisCakram::Hdd,
            3 | 8 | 11 => JenisCakram::SsdSata,
            _ => JenisCakram::Lain,
        };
        let nama = [kata(12), kata(16)]
            .into_iter()
            .filter(|s| !s.is_empty() && !["NVMe", "ATA"].contains(&s.as_str()))
            .collect::<Vec<_>>()
            .join(" ");
        let sehat = sehat_nvme(h).or_else(|| (bus != 7).then(|| sehat_sata(nomor)).flatten());
        unsafe {
            let _ = CloseHandle(h);
        }
        if byte == 0 || [14, 15, 16].contains(&bus) {
            continue;
        }
        hasil.push(Cakram {
            nomor,
            nama: if nama.is_empty() {
                format!("Disk {}", nomor + 1)
            } else {
                nama
            },
            byte,
            jenis,
            usb: [7, 12, 13].contains(&bus),
            sistem: sistem == Some(nomor),
            sehat,
        });
    }
    hasil
}

fn baca_vga() -> Vec<Vga> {
    let mut hasil = Vec::new();
    unsafe {
        let Ok(pabrik) = CreateDXGIFactory1::<IDXGIFactory1>() else {
            return hasil;
        };
        for i in 0.. {
            let Ok(k) = pabrik.EnumAdapters1(i) else {
                break;
            };
            let Ok(d) = k.GetDesc1() else { continue };
            if d.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let v = Vga {
                nama: dari_lebar(&d.Description),
                vram_mb: (d.DedicatedVideoMemory >> 20) as u64,
                pabrik: d.VendorId,
                perangkat: d.DeviceId,
                merek: d.SubSysId & 0xFFFF,
                ..Default::default()
            };
            if !hasil
                .iter()
                .any(|a: &Vga| a.perangkat == v.perangkat && a.nama == v.nama)
            {
                hasil.push(v);
            }
        }
    }
    if let Some(id) = Nvml::buka().and_then(|n| n.identitas()) {
        id.gabung(&mut hasil);
    }
    hasil
}

fn mode(gdi: &HSTRING, n: ENUM_DISPLAY_SETTINGS_MODE) -> Option<DEVMODEW> {
    let mut m = DEVMODEW {
        dmSize: size_of::<DEVMODEW>() as u16,
        ..Default::default()
    };
    unsafe { EnumDisplaySettingsW(gdi, n, &mut m) }
        .as_bool()
        .then_some(m)
}

fn hz_tertinggi(gdi: &HSTRING, kini: &DEVMODEW) -> DEVMODEW {
    (0..)
        .map_while(|i| mode(gdi, ENUM_DISPLAY_SETTINGS_MODE(i)))
        .filter(|m| m.dmPelsWidth == kini.dmPelsWidth && m.dmPelsHeight == kini.dmPelsHeight)
        .max_by_key(|m| m.dmDisplayFrequency)
        .unwrap_or(*kini)
}

fn baca_monitor() -> Vec<Monitor> {
    let mut hasil = Vec::new();
    for i in 0.. {
        let mut d = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        if !unsafe { EnumDisplayDevicesW(PCWSTR::null(), i, &mut d, 0) }.as_bool() {
            break;
        }
        let gdi = dari_lebar(&d.DeviceName);
        let nama_gdi = HSTRING::from(gdi.as_str());
        let Some(kini) = mode(&nama_gdi, ENUM_CURRENT_SETTINGS).filter(|m| m.dmPelsWidth > 0)
        else {
            continue;
        };
        let mut m = DISPLAY_DEVICEW {
            cb: size_of::<DISPLAY_DEVICEW>() as u32,
            ..Default::default()
        };
        let ada = unsafe { EnumDisplayDevicesW(&nama_gdi, 0, &mut m, 1) }.as_bool();
        let id = dari_lebar(&m.DeviceID);
        let bagian: Vec<&str> = id.split('#').collect();
        let e = (ada && bagian.len() > 2)
            .then(|| {
                reg_byte(
                    &format!(
                        r"SYSTEM\CurrentControlSet\Enum\DISPLAY\{}\{}\Device Parameters",
                        bagian[1], bagian[2]
                    ),
                    "EDID",
                )
            })
            .flatten()
            .and_then(|b| urai::edid(&b))
            .unwrap_or_default();
        hasil.push(Monitor {
            nama: if e.nama.is_empty() {
                "Monitor".into()
            } else {
                e.nama
            },
            lebar: kini.dmPelsWidth,
            tinggi: kini.dmPelsHeight,
            hz: kini.dmDisplayFrequency,
            hz_maks: hz_tertinggi(&nama_gdi, &kini).dmDisplayFrequency,
            tahun: e.tahun,
            inci: e.inci,
            gdi,
        });
    }
    hasil
}

pub fn pasang_hz(gdi: &str, hz: Option<u32>) -> bool {
    let nama = HSTRING::from(gdi);
    unsafe {
        let Some(hz) = hz else {
            return ChangeDisplaySettingsExW(&nama, None, None, CDS_TYPE(0), None)
                == DISP_CHANGE_SUCCESSFUL;
        };
        let Some(kini) = mode(&nama, ENUM_CURRENT_SETTINGS) else {
            return false;
        };
        let mut m = hz_tertinggi(&nama, &kini);
        if m.dmDisplayFrequency != hz {
            return false;
        }
        m.dmFields = DM_PELSWIDTH | DM_PELSHEIGHT | DM_DISPLAYFREQUENCY;
        ChangeDisplaySettingsExW(&nama, Some(&m), None, CDS_FULLSCREEN, None)
            == DISP_CHANGE_SUCCESSFUL
    }
}

pub fn tunggu_layar() -> bool {
    unsafe { DwmFlush() }.is_ok()
}

fn catatan(tanya: &str, batas: usize) -> Option<Vec<String>> {
    let mut hasil = Vec::new();
    unsafe {
        let q = EvtQuery(
            None,
            w!("System"),
            &HSTRING::from(tanya),
            EvtQueryChannelPath.0 | EvtQueryForwardDirection.0,
        )
        .ok()?;
        'luar: loop {
            let mut h = [0isize; 32];
            let mut n = 0;
            if EvtNext(q, &mut h, 2000, 0, &mut n).is_err() || n == 0 {
                break;
            }
            for (i, e) in h[..n as usize].iter().enumerate() {
                let e = EVT_HANDLE(*e);
                if hasil.len() < batas {
                    let mut b = vec![0u16; 32768];
                    let (mut dipakai, mut jumlah) = (0, 0);
                    if EvtRender(
                        None,
                        e,
                        EvtRenderEventXml.0,
                        (b.len() * 2) as u32,
                        Some(b.as_mut_ptr().cast()),
                        &mut dipakai,
                        &mut jumlah,
                    )
                    .is_ok()
                    {
                        hasil.push(dari_lebar(&b));
                    } else {
                        hasil.push(String::new());
                    }
                }
                let _ = EvtClose(e);
                if hasil.len() >= batas {
                    for sisa in &h[i + 1..n as usize] {
                        let _ = EvtClose(EVT_HANDLE(*sisa));
                    }
                    break 'luar;
                }
            }
        }
        let _ = EvtClose(q);
    }
    Some(hasil)
}

fn hari_sejak(xml: &str) -> Option<i64> {
    let mulai = xml.find("SystemTime=")? + 12;
    let t = xml.get(mulai..mulai + 19)?;
    let t = chrono::NaiveDateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%S").ok()?;
    Some((chrono::Utc::now().naive_utc() - t).num_days())
}

fn baca_riwayat() -> Riwayat {
    let hitung = |syarat: &str| {
        let q =
            format!("*[System[({syarat}) and TimeCreated[timediff(@SystemTime) <= 7776000000]]]");
        catatan(&q, 999).map(|v| v.len() as u32)
    };
    let mati = hitung("Provider[@Name='Microsoft-Windows-Kernel-Power'] and EventID=41");
    Riwayat {
        didukung: true,
        terbaca: mati.is_some(),
        mati_mendadak: mati,
        layar_biru: hitung(
            "Provider[@Name='Microsoft-Windows-WER-SystemErrorReporting'] and EventID=1001",
        ),
        galat_perangkat: hitung(
            "Provider[@Name='Microsoft-Windows-WHEA-Logger'] and (Level=1 or Level=2 or Level=3)",
        ),
        galat_cakram: hitung(
            "(Provider[@Name='disk'] and (EventID=7 or EventID=11 or EventID=51)) or ((Provider[@Name='stornvme'] or Provider[@Name='storahci']) and (EventID=11 or EventID=129))",
        ),
        galat_vga: hitung(
            "(Provider[@Name='Display'] and EventID=4101) or (Provider[@Name='nvlddmkm'] and (EventID=13 or EventID=14 or EventID=153))",
        ),
        log_mulai_hari: catatan("*", 1).and_then(|v| v.first().and_then(|x| hari_sejak(x))),
    }
}

pub fn jaga_pustaka() {
    unsafe {
        let _ = windows::Win32::System::LibraryLoader::SetDefaultDllDirectories(
            windows::Win32::System::LibraryLoader::LOAD_LIBRARY_SEARCH_SYSTEM32,
        );
    }
}

pub fn pustaka_sistem(nama: &str) -> Option<libloading::Library> {
    use libloading::os::windows::{LOAD_LIBRARY_SEARCH_SYSTEM32, Library};
    unsafe { Library::load_with_flags(nama, LOAD_LIBRARY_SEARCH_SYSTEM32) }
        .ok()
        .map(Into::into)
}

const WINDOWS: GUID = GUID::from_u128(0x55c92734_d682_4d71_983e_d6ec3f16059f);

fn windows_aktif() -> Option<bool> {
    type Cek = unsafe extern "system" fn(*const GUID, *mut i32, *mut c_void) -> HRESULT;
    let mut keadaan = -1;
    unsafe {
        let p = pustaka_sistem("slwga.dll")?;
        let f = p.get::<Cek>(b"SLIsGenuineLocal\0").ok()?;
        f(&WINDOWS, &mut keadaan, std::ptr::null_mut())
            .is_ok()
            .then_some(keadaan == 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
struct StatusLisensi {
    sku: GUID,
    status: u32,
    tenggang: u32,
    hari: u32,
    alasan: HRESULT,
    sampai: u64,
}

unsafe fn ambil_larik<T: Copy>(p: *mut T, n: u32) -> Vec<T> {
    if p.is_null() {
        return Vec::new();
    }
    unsafe {
        let v = std::slice::from_raw_parts(p, n as usize).to_vec();
        LocalFree(Some(HLOCAL(p.cast())));
        v
    }
}

fn windows_kanal() -> Option<Vec<String>> {
    type Sesi = *mut c_void;
    type Buka = unsafe extern "system" fn(*mut Sesi) -> HRESULT;
    type Tutup = unsafe extern "system" fn(Sesi) -> HRESULT;
    type Status = unsafe extern "system" fn(
        Sesi,
        *const GUID,
        *const GUID,
        PCWSTR,
        *mut u32,
        *mut *mut StatusLisensi,
    ) -> HRESULT;
    type Kunci = unsafe extern "system" fn(Sesi, *const GUID, *mut u32, *mut *mut GUID) -> HRESULT;
    type Keterangan = unsafe extern "system" fn(
        Sesi,
        *const GUID,
        PCWSTR,
        *mut u32,
        *mut u32,
        *mut *mut u8,
    ) -> HRESULT;
    const BERLISENSI: u32 = 1;
    const TEKS: u32 = 1;
    unsafe {
        let p = pustaka_sistem("slc.dll")?;
        let buka = p.get::<Buka>(b"SLOpen\0").ok()?;
        let tutup = p.get::<Tutup>(b"SLClose\0").ok()?;
        let status = p.get::<Status>(b"SLGetLicensingStatusInformation\0").ok()?;
        let kunci = p.get::<Kunci>(b"SLGetInstalledProductKeyIds\0").ok()?;
        let keterangan = p.get::<Keterangan>(b"SLGetPKeyInformation\0").ok()?;
        let mut sesi = std::ptr::null_mut();
        buka(&mut sesi).ok().ok()?;
        let mut hasil = BTreeSet::new();
        let (mut n, mut daftar) = (0, std::ptr::null_mut());
        let nol = std::ptr::null();
        if status(sesi, &WINDOWS, nol, PCWSTR::null(), &mut n, &mut daftar).is_ok() {
            for s in ambil_larik(daftar, n) {
                let (mut n, mut daftar) = (0, std::ptr::null_mut());
                if s.status != BERLISENSI || kunci(sesi, &s.sku, &mut n, &mut daftar).is_err() {
                    continue;
                }
                for k in ambil_larik(daftar, n) {
                    let (mut jenis, mut byte, mut isi) = (0, 0, std::ptr::null_mut());
                    let nama = w!("Channel");
                    if keterangan(sesi, &k, nama, &mut jenis, &mut byte, &mut isi).is_err() {
                        continue;
                    }
                    let isi = ambil_larik(isi, byte);
                    if jenis == TEKS {
                        let lebar: Vec<u16> = isi
                            .chunks_exact(2)
                            .map(|b| u16::from_le_bytes([b[0], b[1]]))
                            .collect();
                        hasil.insert(dari_lebar(&lebar));
                    }
                }
            }
        }
        let _ = tutup(sesi);
        Some(hasil.into_iter().filter(|k| !k.is_empty()).collect())
    }
}

fn baca_jaringan() -> Vec<String> {
    let akar = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion\NetworkCards";
    let mut hasil = BTreeSet::new();
    for k in reg_anak(akar) {
        let Some(nama) = reg_teks(&format!(r"{akar}\{k}"), "Description") else {
            continue;
        };
        let n = nama.to_lowercase();
        if [
            "virtual",
            "vpn",
            "tap-",
            "wintun",
            "wireguard",
            "hyper-v",
            "loopback",
        ]
        .iter()
        .any(|x| n.contains(x))
        {
            continue;
        }
        let wifi = ["wi-fi", "wifi", "wireless", "802.11", "wlan"]
            .iter()
            .any(|x| n.contains(x));
        if wifi {
            hasil.insert("Wi-Fi");
        } else if !n.contains("bluetooth") {
            hasil.insert("LAN");
        }
    }
    hasil.into_iter().map(String::from).collect()
}

pub fn kumpulkan() -> Info {
    let s = baca_smbios();
    let versi = r"SOFTWARE\Microsoft\Windows NT\CurrentVersion";
    let build = reg_teks(versi, "CurrentBuildNumber")
        .and_then(|b| b.parse::<u32>().ok())
        .unwrap_or(0);
    let mut nama = reg_teks(versi, "ProductName").unwrap_or_else(|| "Windows".into());
    if build >= 22000 {
        nama = nama.replace("Windows 10", "Windows 11");
    }
    let prosesor = reg_teks(
        r"HARDWARE\DESCRIPTION\System\CentralProcessor\0",
        "ProcessorNameString",
    )
    .unwrap_or(s.prosesor);
    Info {
        komputer: nama_komputer(),
        prosesor,
        utas: std::thread::available_parallelism().map_or(0, |n| n.get() as u32),
        papan: s.papan,
        bios: s.bios,
        bios_umur_hari: smbios::umur_hari(s.bios_tanggal),
        uefi: baca_uefi(),
        secure_boot: reg_angka(
            r"SYSTEM\CurrentControlSet\Control\SecureBoot\State",
            "UEFISecureBootEnabled",
        )
        .map(|n| n == 1),
        tpm: baca_tpm(),
        ram_mb: memori_mb().0,
        keping: s.keping,
        cakram: baca_cakram(),
        vga: baca_vga(),
        monitor: baca_monitor(),
        jaringan: baca_jaringan(),
        sistem: nama,
        windows_aktif: windows_aktif(),
        windows_kanal: windows_kanal().unwrap_or_default(),
        sistem_umur_hari: reg_angka(versi, "InstallDate")
            .filter(|t| *t > 0)
            .map(|t| (chrono::Utc::now().timestamp() - i64::from(t)) / 86400),
        riwayat: baca_riwayat(),
        admin: unsafe { IsUserAnAdmin() }.as_bool(),
    }
}

pub fn nama_komputer() -> String {
    std::env::var("COMPUTERNAME").unwrap_or_default()
}

pub fn ruang_bebas() -> u64 {
    let folder = HSTRING::from(folder_uji().as_os_str());
    let mut n = 0;
    match unsafe { GetDiskFreeSpaceExW(&folder, Some(&mut n), None, None) } {
        Ok(()) => n,
        Err(_) => 0,
    }
}

fn folder_uji() -> PathBuf {
    std::env::temp_dir()
}

pub fn folder_cadangan() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(|p| PathBuf::from(p).join("Documents"))
        .filter(|p| p.is_dir())
        .unwrap_or_else(std::env::temp_dir)
}

pub fn utas_rendah() {
    unsafe {
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_BELOW_NORMAL);
    }
}

pub fn tetap_nyala(nyala: bool) {
    unsafe {
        SetThreadExecutionState(if nyala {
            ES_CONTINUOUS | ES_SYSTEM_REQUIRED | ES_DISPLAY_REQUIRED
        } else {
            ES_CONTINUOUS
        });
    }
}

pub fn bunyikan(wav: &'static [u8]) -> bool {
    unsafe {
        PlaySoundW(
            PCWSTR(wav.as_ptr().cast()),
            None,
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        )
    }
    .as_bool()
}

fn jalankan(kata: PCWSTR, berkas: &Path) -> bool {
    let b = HSTRING::from(berkas.as_os_str());
    let h = unsafe {
        ShellExecuteW(
            None,
            kata,
            &b,
            PCWSTR::null(),
            PCWSTR::null(),
            SW_SHOWNORMAL,
        )
    };
    h.0 as usize > 32
}

pub fn buka(berkas: &Path) -> bool {
    jalankan(w!("open"), berkas)
}

pub fn buka_admin() -> bool {
    std::env::current_exe().is_ok_and(|e| jalankan(w!("runas"), &e))
}

pub fn kabari(pesan: &str) {
    unsafe {
        MessageBoxW(
            None,
            &HSTRING::from(pesan),
            w!("Computer Checker"),
            MB_OK | MB_ICONERROR,
        );
    }
}

pub struct BerkasUji(HANDLE);

impl BerkasUji {
    pub fn buat() -> Result<Self, Galat> {
        let jalur = folder_uji().join(format!("computer-checker-test-{}.tmp", std::process::id()));
        unsafe {
            CreateFileW(
                &HSTRING::from(jalur.as_os_str()),
                GENERIC_READ.0 | GENERIC_WRITE.0,
                FILE_SHARE_MODE(0),
                None,
                CREATE_ALWAYS,
                FILE_FLAG_NO_BUFFERING | FILE_FLAG_WRITE_THROUGH | FILE_FLAG_DELETE_ON_CLOSE,
                None,
            )
        }
        .map(Self)
        .map_err(|_| {
            [
                "The test file cannot be created on the SSD",
                "Berkas uji tidak bisa dibuat di SSD",
                "无法在固态硬盘上创建测试文件",
            ]
            .into()
        })
    }

    pub fn tulis(&mut self, blok: &[u8]) -> Result<(), Galat> {
        let mut n = 0;
        unsafe { WriteFile(self.0, Some(blok), Some(&mut n), None) }
            .ok()
            .filter(|()| n as usize == blok.len())
            .ok_or_else(|| {
                [
                    "The SSD failed to write",
                    "SSD gagal menulis",
                    "固态硬盘写入失败",
                ]
                .into()
            })
    }

    pub fn awal(&mut self) -> Result<(), Galat> {
        unsafe { SetFilePointerEx(self.0, 0, None, FILE_BEGIN) }.map_err(|_| {
            [
                "The SSD failed to read",
                "SSD gagal membaca",
                "固态硬盘读取失败",
            ]
            .into()
        })
    }

    pub fn baca(&mut self, blok: &mut [u8]) -> Result<(), Galat> {
        let mut n = 0;
        unsafe { ReadFile(self.0, Some(blok), Some(&mut n), None) }
            .ok()
            .filter(|()| n as usize == blok.len())
            .ok_or_else(|| {
                [
                    "The SSD failed to read",
                    "SSD gagal membaca",
                    "固态硬盘读取失败",
                ]
                .into()
            })
    }
}

impl Drop for BerkasUji {
    fn drop(&mut self) {
        unsafe {
            let _ = CloseHandle(self.0);
        }
    }
}
