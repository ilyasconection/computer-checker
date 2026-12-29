# Contributing

Bug reports from real computers help most. Say which system, processor and graphics card it was, and remove the name of the computer from the report before you attach it.

## Before you send a change

```sh
cargo fmt --check
cargo test
```

The screen tests need a Vulkan driver. A software one is enough (`mesa-vulkan-drivers` on Debian and Ubuntu). `GAMBAR_LAYAR=<folder> cargo test uji_layar -- --test-threads=1` also saves a picture of every screen; the folder has to exist.

## Rules of the app

- Something that was not checked is never shown as good.
- No accusation without a reading. If a value cannot be read, say so or leave it out.
- Nothing is installed, nothing is sent, and no driver is loaded.
- Every text on the screen is written in three languages side by side, with `t!` or `f!` from `src/bahasa.rs`. If you do not speak one of them, write your best attempt and say so in the pull request.
- Test data is made up. Do not add reports of real computers.

## Map of the code

Names in the code are Indonesian.

| File | What it does |
|---|---|
| `src/aplikasi.rs`, `src/gaya.rs`, `src/logo.rs` | window, style, logo |
| `src/jalan.rs` | runs the tests one after another |
| `src/data.rs` | everything that was read and measured |
| `src/nilai.rs` | turns that into good, ask or problem |
| `src/laporan.rs` | writes the report |
| `src/sys/` | reads the computer, one file per system |
| `src/smbios.rs`, `src/urai.rs`, `src/nvml.rs` | read firmware tables, drive health logs, monitor data and NVIDIA values |
| `src/uji_ram.rs`, `src/uji_cpu.rs`, `src/uji_ssd.rs`, `src/uji_vga.rs`, `src/beban.wgsl` | load tests |
| `src/uji_layar.rs`, `src/contoh.rs` | screen tests and their made-up computer |

The app shows `aset/logo.gif`. Without that file it shows `aset/ikon.png`.

`.github/workflows/check.yml` runs the tests and builds all three packages. `cargo test cek_sungguhan -- --ignored --nocapture` runs a real check of one minute without a window and prints the report.
