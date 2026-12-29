use std::collections::VecDeque;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use eframe::wgpu;

use crate::bahasa::{Galat, VGA_HENTI};
use crate::data::HasilVga;
use crate::uji_cpu::penurunan;

const KATA_TENAGA: u32 = 1 << 20;
const KATA_KOLAM: u64 = 1 << 24;
const BARIS: u32 = 1024;
const JALUR: wgpu::Backends = wgpu::Backends::DX12
    .union(wgpu::Backends::VULKAN)
    .union(wgpu::Backends::METAL);

#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
struct Atur {
    benih: u32,
    mode: u32,
    putaran: u32,
    panjang: u32,
}

pub struct Kartu {
    alat: wgpu::Device,
    antre: wgpu::Queue,
    memori: wgpu::ComputePipeline,
    tenaga: wgpu::ComputePipeline,
    galat: wgpu::Buffer,
    kolam: wgpu::Buffer,
    kecil: wgpu::Buffer,
    masalah: Arc<Mutex<Option<Galat>>>,
}

fn kata(b: &wgpu::Buffer) -> u32 {
    (b.size() / 4) as u32
}

#[cfg(unix)]
pub fn daftar() -> Vec<(u32, u32, String)> {
    let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
    d.backends = JALUR;
    let mut hasil: Vec<(u32, u32, String)> = Vec::new();
    for a in pollster::block_on(wgpu::Instance::new(d).enumerate_adapters(JALUR)) {
        let i = a.get_info();
        if i.device_type != wgpu::DeviceType::Cpu
            && !hasil.iter().any(|h| (h.0, h.1) == (i.vendor, i.device))
        {
            hasil.push((i.vendor, i.device, i.name));
        }
    }
    hasil
}

impl Kartu {
    pub fn buka(pabrik: Option<u32>) -> Result<Self, Galat> {
        Self::pilih(pabrik, false)
    }

    fn pilih(pabrik: Option<u32>, tiruan: bool) -> Result<Self, Galat> {
        let mut d = wgpu::InstanceDescriptor::new_without_display_handle();
        d.backends = JALUR;
        let semua = pollster::block_on(wgpu::Instance::new(d).enumerate_adapters(JALUR));
        let kartu = semua
            .into_iter()
            .filter(|a| tiruan || a.get_info().device_type != wgpu::DeviceType::Cpu)
            .max_by_key(|a| {
                let i = a.get_info();
                (
                    pabrik.is_some_and(|p| p == i.vendor),
                    match i.device_type {
                        wgpu::DeviceType::DiscreteGpu => 3,
                        wgpu::DeviceType::IntegratedGpu => 2,
                        wgpu::DeviceType::VirtualGpu => 1,
                        _ => 0,
                    },
                    i.backend == wgpu::Backend::Dx12,
                )
            })
            .ok_or([
                "The graphics card cannot be used. Its driver is not installed.",
                "VGA tidak bisa dipakai. Driver belum terpasang.",
                "显卡无法使用，驱动程序未安装。",
            ])?;
        let (alat, antre) = pollster::block_on(kartu.request_device(&wgpu::DeviceDescriptor {
            label: None,
            required_features: wgpu::Features::empty(),
            required_limits: kartu.limits(),
            memory_hints: wgpu::MemoryHints::MemoryUsage,
            ..Default::default()
        }))
        .map_err(|e| {
            Galat::dengan(
                [
                    "The graphics card cannot be opened",
                    "VGA tidak bisa dibuka",
                    "无法打开显卡",
                ],
                e,
            )
        })?;
        let masalah = Arc::new(Mutex::new(None));
        let m = masalah.clone();
        alat.on_uncaptured_error(Arc::new(move |e: wgpu::Error| {
            m.lock().unwrap().get_or_insert_with(|| {
                Galat::dengan(
                    [
                        "The graphics card rejected a command",
                        "VGA menolak perintah",
                        "显卡拒绝执行命令",
                    ],
                    e,
                )
            });
        }));
        let m = masalah.clone();
        alat.set_device_lost_callback(move |sebab, _| {
            if sebab != wgpu::DeviceLostReason::Destroyed {
                m.lock().unwrap().get_or_insert_with(|| VGA_HENTI.into());
            }
        });
        let modul = alat.create_shader_module(wgpu::include_wgsl!("beban.wgsl"));
        let ikat = |n: u32, ty: wgpu::BufferBindingType| wgpu::BindGroupLayoutEntry {
            binding: n,
            visibility: wgpu::ShaderStages::COMPUTE,
            ty: wgpu::BindingType::Buffer {
                ty,
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        };
        let simpan = |read_only| wgpu::BufferBindingType::Storage { read_only };
        let susunan = alat.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                ikat(0, simpan(false)),
                ikat(1, simpan(false)),
                ikat(2, wgpu::BufferBindingType::Uniform),
                ikat(3, simpan(true)),
            ],
        });
        let tata = alat.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: None,
            bind_group_layouts: &[Some(&susunan)],
            immediate_size: 0,
        });
        let pipa = |masuk: &str| {
            alat.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
                label: None,
                layout: Some(&tata),
                module: &modul,
                entry_point: Some(masuk),
                compilation_options: Default::default(),
                cache: None,
            })
        };
        let (memori, tenaga) = (pipa("memori"), pipa("tenaga"));
        let wadah = |byte: u64, usage| {
            alat.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: byte,
                usage,
                mapped_at_creation: false,
            })
        };
        let s = wgpu::BufferUsages::STORAGE;
        let galat = wadah(
            16,
            s | wgpu::BufferUsages::COPY_SRC | wgpu::BufferUsages::COPY_DST,
        );
        let kolam = wadah(KATA_KOLAM * 4, s);
        let kecil = wadah(16, s);
        let k = Self {
            alat,
            antre,
            memori,
            tenaga,
            galat,
            kolam,
            kecil,
            masalah,
        };
        k.jalan_memori(&k.kolam, 7, 0);
        k.tunggu()?;
        Ok(k)
    }

    fn tunggu(&self) -> Result<(), Galat> {
        let hasil = self.alat.poll(wgpu::PollType::Wait {
            submission_index: None,
            timeout: Some(Duration::from_secs(20)),
        });
        self.periksa()?;
        hasil.map(|_| ()).map_err(|_| VGA_HENTI.into())
    }

    fn periksa(&self) -> Result<(), Galat> {
        self.masalah.lock().unwrap().clone().map_or(Ok(()), Err)
    }

    fn kirim(
        &self,
        pipa: &wgpu::ComputePipeline,
        data: &wgpu::Buffer,
        kolam: &wgpu::Buffer,
        atur: Atur,
        ukuran: (u32, u32),
    ) -> wgpu::SubmissionIndex {
        let setel = self.alat.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 16,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        self.antre
            .write_buffer(&setel, 0, bytemuck::bytes_of(&atur));
        let ikat = self.alat.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &pipa.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry {
                    binding: 0,
                    resource: data.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 1,
                    resource: self.galat.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 2,
                    resource: setel.as_entire_binding(),
                },
                wgpu::BindGroupEntry {
                    binding: 3,
                    resource: kolam.as_entire_binding(),
                },
            ],
        });
        let mut tulis = self.alat.create_command_encoder(&Default::default());
        {
            let mut lintas = tulis.begin_compute_pass(&Default::default());
            lintas.set_pipeline(pipa);
            lintas.set_bind_group(0, &ikat, &[]);
            lintas.dispatch_workgroups(ukuran.0, ukuran.1, 1);
        }
        self.antre.submit([tulis.finish()])
    }

    fn jalan_memori(&self, data: &wgpu::Buffer, benih: u32, mode: u32) -> wgpu::SubmissionIndex {
        let panjang = kata(data);
        self.kirim(
            &self.memori,
            data,
            &self.kecil,
            Atur {
                benih,
                mode,
                putaran: 0,
                panjang,
            },
            (BARIS, panjang.div_ceil(BARIS * 256)),
        )
    }

    fn jalan_tenaga(&self, acuan: &wgpu::Buffer, putaran: u32, mode: u32) -> wgpu::SubmissionIndex {
        self.kirim(
            &self.tenaga,
            acuan,
            &self.kolam,
            Atur {
                benih: 99,
                mode,
                putaran,
                panjang: KATA_TENAGA,
            },
            (KATA_TENAGA / 256, 1),
        )
    }

    fn baca_galat(&self) -> Result<u64, Galat> {
        let bawa = self.alat.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 16,
            usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let mut tulis = self.alat.create_command_encoder(&Default::default());
        tulis.copy_buffer_to_buffer(&self.galat, 0, &bawa, 0, 16);
        tulis.clear_buffer(&self.galat, 0, None);
        self.antre.submit([tulis.finish()]);
        bawa.map_async(wgpu::MapMode::Read, .., |_| {});
        self.tunggu()?;
        let isi = bawa.get_mapped_range(..).map_err(|_| {
            [
                "The graphics card result cannot be read",
                "Hasil VGA tidak bisa dibaca",
                "无法读取显卡测试结果",
            ]
        })?;
        Ok(u64::from(u32::from_le_bytes([
            isi[0], isi[1], isi[2], isi[3],
        ])))
    }

    fn sampai(&self, urutan: wgpu::SubmissionIndex) -> Result<(), Galat> {
        let hasil = self.alat.poll(wgpu::PollType::Wait {
            submission_index: Some(urutan),
            timeout: Some(Duration::from_secs(20)),
        });
        self.periksa()?;
        hasil.map(|_| ()).map_err(|_| VGA_HENTI.into())
    }

    pub fn uji_memori(
        &self,
        target_mb: u64,
        lama: Duration,
        berhenti: &AtomicBool,
    ) -> Result<(u64, u64), Galat> {
        let batas = self.alat.limits();
        let byte = (256u64 << 20)
            .min(batas.max_buffer_size)
            .min(batas.max_storage_buffer_binding_size)
            / (1 << 20)
            * (1 << 20);
        let mut blok = Vec::new();
        while (blok.len() as u64 + 1) * byte <= target_mb << 20 {
            let jaga = self.alat.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
            let b = self.alat.create_buffer(&wgpu::BufferDescriptor {
                label: None,
                size: byte,
                usage: wgpu::BufferUsages::STORAGE,
                mapped_at_creation: false,
            });
            if pollster::block_on(jaga.pop()).is_some() {
                break;
            }
            blok.push(b);
        }
        let mulai = Instant::now();
        let mut galat = 0;
        let mut putaran = 0u32;
        while !berhenti.load(Ordering::Relaxed) && (putaran == 0 || mulai.elapsed() < lama) {
            for mode in [0, 1] {
                for (n, b) in blok.iter().enumerate() {
                    if berhenti.load(Ordering::Relaxed) {
                        break;
                    }
                    let benih = (putaran + 1).wrapping_mul(0x9E37_79B9) ^ (n as u32) << 8;
                    self.sampai(self.jalan_memori(b, benih, mode))?;
                }
            }
            let g = self.baca_galat()?;
            if !berhenti.load(Ordering::Relaxed) {
                galat += g;
            }
            putaran += 1;
        }
        let mb = (blok.len() as u64 * byte) >> 20;
        blok.iter().for_each(wgpu::Buffer::destroy);
        self.tunggu()?;
        Ok((mb, galat))
    }

    pub fn uji_tenaga(&self, lama: Duration, berhenti: &AtomicBool) -> Result<HasilVga, Galat> {
        let acuan = self.alat.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: u64::from(KATA_TENAGA) * 4,
            usage: wgpu::BufferUsages::STORAGE,
            mapped_at_creation: false,
        });
        let mut putaran = 8u32;
        loop {
            let t = Instant::now();
            for _ in 0..4 {
                self.sampai(self.jalan_tenaga(&acuan, putaran, 0))?;
            }
            let ms = t.elapsed().as_secs_f64() * 250.0;
            if ms >= 9.0 || putaran >= 4096 {
                break;
            }
            putaran = (f64::from(putaran) * (12.0 / ms.max(0.5)).clamp(1.3, 4.0)) as u32;
        }
        self.sampai(self.jalan_tenaga(&acuan, putaran, 0))?;
        self.baca_galat()?;
        let mulai = Instant::now();
        let mut antre = VecDeque::new();
        let (mut galat, mut jumlah) = (0, 0u64);
        let mut lalu = (Instant::now(), 0u64);
        let mut laju = Vec::new();
        while mulai.elapsed() < lama && !berhenti.load(Ordering::Relaxed) {
            antre.push_back(self.jalan_tenaga(&acuan, putaran, 1));
            jumlah += 1;
            if antre.len() > 2
                && let Some(u) = antre.pop_front()
            {
                self.sampai(u)?;
            }
            let sela = lalu.0.elapsed();
            if sela >= Duration::from_secs(1) {
                galat += self.baca_galat()?;
                antre.clear();
                laju.push((jumlah - lalu.1) as f64 / sela.as_secs_f64());
                lalu = (Instant::now(), jumlah);
            }
        }
        galat += self.baca_galat()?;
        Ok(HasilVga {
            detik: mulai.elapsed().as_secs(),
            galat,
            turun_persen: penurunan(&laju),
            ..Default::default()
        })
    }
}

#[cfg(test)]
mod uji {
    use super::*;

    #[test]
    fn penggerak_tiruan_ditolak() {
        #[cfg(unix)]
        if daftar().is_empty() {
            assert!(Kartu::buka(None).is_err());
        }
    }

    #[test]
    fn vga_perangkat_lunak() {
        let k = Kartu::pilih(None, true).unwrap();
        let mati = AtomicBool::new(false);
        let (mb, galat) = k.uji_memori(256, Duration::from_millis(10), &mati).unwrap();
        assert!(mb >= 128, "{mb}");
        assert_eq!(galat, 0);
        let h = k.uji_tenaga(Duration::from_millis(1500), &mati).unwrap();
        assert_eq!(h.galat, 0);
    }

    #[test]
    fn data_rusak_ketahuan() {
        let k = Kartu::pilih(None, true).unwrap();
        let b = k.alat.create_buffer(&wgpu::BufferDescriptor {
            label: None,
            size: 4 << 20,
            usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        k.jalan_memori(&b, 5, 0);
        k.antre.write_buffer(&b, 400, &[0; 8]);
        k.jalan_memori(&b, 5, 1);
        assert_eq!(k.baca_galat().unwrap(), 2);
        k.jalan_memori(&b, 5, 0);
        k.jalan_memori(&b, 5, 1);
        assert_eq!(k.baca_galat().unwrap(), 0);
    }
}
