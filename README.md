<img src="aset/logo.gif" width="112" alt="">

# Computer Checker

English · [Bahasa Indonesia](README.id.md) · [简体中文](README.zh-CN.md)

Checks a used computer before you pay for it. Run one file from a flash drive and it shows what is inside, what has gone wrong before, and whether the parts hold up under load. It needs no installation and no internet, and it sends nothing anywhere.

## Download

[![Download for Windows](https://img.shields.io/badge/Download-Windows-blue?style=for-the-badge)](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Windows.exe) [![Download for Linux](https://img.shields.io/badge/Download-Linux-gray?style=for-the-badge)](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Linux.tar.gz) [![Download for Mac](https://img.shields.io/badge/Download-Mac-black?style=for-the-badge)](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Mac.zip)

| The computer you want to check | File | Then |
|---|---|---|
| **Windows** 10 or 11 | [Computer-Checker-Windows.exe](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Windows.exe) | open it |
| **Linux**, 64-bit Intel or AMD | [Computer-Checker-Linux.tar.gz](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Linux.tar.gz) | extract it, then open `computer-checker` |
| **Mac**, macOS 11 or later | [Computer-Checker-Mac.zip](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Mac.zip) | double-click it, then open `Computer Checker` |

Not sure? Take the Windows file. Choose by the computer you want to check, not by the one you are downloading with.

The other files on the [Releases](https://github.com/ilyasconection/computer-checker/releases/latest) page are not needed to use the app: `SHA256SUMS.txt` is for [checking the download](#check-the-download), and "Source code" is for programmers.

### "Windows protected your PC"

Windows shows this because the app is not signed with a paid certificate and few people have downloaded it so far. If you got the file from the links above, choose **More info**, then **Run anyway**.

### Mac: "Apple could not verify"

The app is not registered with Apple, which costs money every year. If you got the file from the links above, try to open the app once and close the warning. Then open **System Settings**, **Privacy & Security**, scroll down to **Security** and choose **Open Anyway**. The button stays there for about an hour after you tried.

## What it looks like

| Choose a check | Wait | Read the result |
|---|---|---|
| ![Start screen with three lengths of check](screenshots/start-en.png) | ![Check in progress](screenshots/running-en.png) | ![Result with a serious problem found](screenshots/result-en.png) |

The computer in these pictures is made up.

## Use

1. Copy the file to a flash drive. On Linux and Mac, extract it first.
2. Ask the seller to close their work and plug in the charger. The fans will get loud.
3. Open the app on the computer you want to buy and choose **Quick check** (5 min), **Standard check** (15 min) or **Full check** (30 min).
4. Go through **Check by eye**: screen, sound, USB ports, power supply label, condition, receipt.
5. Read the result. A report is saved next to the app, or in Documents if that place cannot be written to: `.html` to read, `.txt` with all the data to send to someone who knows computers.

The report contains the name of the computer and its parts. Remove the name before you post a report in public.

## What it checks

| Part | How |
|---|---|
| Processor, memory, storage, graphics card, monitor, motherboard | read from the firmware and the system, not from stickers or the advertisement |
| BIOS | version and age, UEFI or Legacy mode, Secure Boot, TPM version |
| Engineering sample processors, fake graphics cards | processor name; number of cores and width of the memory bus against a table of real NVIDIA cards |
| SSD condition | wear, hours, data written and errors, from the drive's own health log |
| Faults in the last 90 days | sudden shutdowns, blue screens, hardware, SSD and graphics errors in the system log |
| Windows license | whether Windows is activated, and whether through a company volume license (KMS) |
| Memory | fills the free memory with patterns, reads them back, then inverts them |
| Processor | every thread computes something with a known answer; the drop in speed is measured |
| Graphics card and its memory | compute work whose result is checked |
| Power supply | processor and graphics card at full load together |

Anything that was not checked is never reported as good. If the computer dies during a test, the app says so the next time you open it.

## Differences between systems

| | Windows | Linux | macOS |
|---|---|---|---|
| Load tests | yes | yes | yes |
| SSD condition | NVMe always, SATA as administrator | as root | passed or failing only |
| Memory sticks | yes | as root | when macOS reports them |
| BIOS mode, Secure Boot, TPM | yes | yes | no |
| Sudden shutdowns, blue screens | yes | no | no |
| Processor, SSD and graphics faults in the log | yes | when the journal is readable | no |
| Graphics temperature and power | NVIDIA | NVIDIA | no |

## What was tested

| System | State |
|---|---|
| Windows | tested on a Windows 11 laptop with NVIDIA graphics; not yet tried on Windows 10 |
| Linux, glibc 2.28 or later | only run on a virtual screen, without a real graphics card |
| macOS 11 or later | a one-minute check ran on virtual macOS 15 computers, Intel and Apple silicon; not yet tried on a real Mac or another macOS version |

### Check the download

`SHA256SUMS.txt` holds the checksums. On Windows, compare with `Get-FileHash Computer-Checker-Windows.exe` in PowerShell; on Linux, run `sha256sum -c --ignore-missing SHA256SUMS.txt`; on a Mac, compare with `shasum -a 256 Computer-Checker-Mac.zip`.

## Limits

- A good result lowers the risk. It is not a guarantee.
- Not tried yet: the sound test, running as administrator, a computer that was activated through KMS, and Linux on a computer with a real graphics card. In the Windows test the laptop had too little free memory, so the memory test was skipped there.
- Processor temperature is not read. That needs a driver, which does not belong on somebody else's computer. The app measures how much speed drops under load instead.
- A BIOS password and the other settings inside the BIOS cannot be read. Restart the computer, press Del or F2, and make sure the BIOS opens without a password.
- Software cannot read the brand or wattage of a power supply. Look at its label.
- Memory that the system is using is not tested.
- "Activated" does not prove that a Windows license is official. The app only recognizes volume activation (KMS), which is normal on office computers and unusual at home.
- The fake card check only knows desktop NVIDIA GeForce cards of the RTX 30, 40 and 50 series, and not all of them. Every other card, including laptop cards, is only tested under load.

## Build

You need [Rust](https://rustup.rs). To build the Windows version on Linux, you also need mingw-w64 and `rustup target add x86_64-pc-windows-gnu`.

```sh
cargo run --release        # build and open the app on this computer
cargo test                 # run the tests
bash rakit.sh windows      # dist/Computer Checker.exe
bash rakit.sh linux        # dist/Computer Checker Linux.tar.gz, for glibc 2.28 and later
bash rakit.sh mac          # only on a Mac
```

The Linux package is linked with Zig, which `rakit.sh` downloads into a Python environment under `~/.cache/computer-checker`. See [CONTRIBUTING.md](CONTRIBUTING.md) for a map of the code.

## License

[MIT](LICENSE). The licenses of the libraries inside the app are in [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt).
