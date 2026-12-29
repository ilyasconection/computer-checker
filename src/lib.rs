mod aplikasi;
pub mod bahasa;
pub mod contoh;
pub mod data;
mod gaya;
pub mod jalan;
pub mod laporan;
mod logo;
pub mod nilai;
mod nvml;
#[cfg(any(not(target_os = "macos"), test))]
mod smbios;
mod suara;
pub mod sys;
mod uji_cpu;
#[cfg(test)]
mod uji_layar;
mod uji_ram;
mod uji_ssd;
mod uji_vga;
#[cfg(any(not(target_os = "macos"), test))]
mod urai;

pub use aplikasi::jalankan;
