<img src="aset/logo.gif" width="112" alt="">

# Computer Checker

[English](README.md) · [Bahasa Indonesia](README.id.md) · 简体中文

买二手电脑，付款之前先检查。从 U 盘打开一个文件，就能看到电脑的配置、过去出过的故障，以及各部件在高负载下是否稳定。无需安装，无需联网，也不会向任何地方发送数据。

## 下载

[![下载 Windows 版](https://img.shields.io/badge/下载-Windows-blue?style=for-the-badge)](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Windows.exe) [![下载 Linux 版](https://img.shields.io/badge/下载-Linux-gray?style=for-the-badge)](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Linux.tar.gz) [![下载 Mac 版](https://img.shields.io/badge/下载-Mac-black?style=for-the-badge)](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Mac.zip)

| 要检查的电脑 | 文件 | 然后 |
|---|---|---|
| **Windows** 10 或 11 | [Computer-Checker-Windows.exe](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Windows.exe) | 直接打开 |
| **Linux**，64 位 Intel 或 AMD | [Computer-Checker-Linux.tar.gz](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Linux.tar.gz) | 解压后打开 `computer-checker` |
| **Mac**，macOS 11 或更高 | [Computer-Checker-Mac.zip](https://github.com/ilyasconection/computer-checker/releases/latest/download/Computer-Checker-Mac.zip) | 双击解压，然后打开 `Computer Checker` |

不确定选哪个？请下载 Windows 版。请按要检查的那台电脑来选，而不是按正在下载的这台。

[Releases](https://github.com/ilyasconection/computer-checker/releases/latest) 页面上的其他文件不需要下载：`SHA256SUMS.txt` 用于[核对下载的文件](#核对下载的文件)，“Source code” 是给程序员的。

### “Windows 已保护你的电脑”

出现这个提示，是因为应用没有使用付费证书签名，而且目前下载的人还不多。如果文件来自上面的链接，请点击**更多信息**，再点击**仍要运行**。

### Mac：“Apple 无法验证”

应用没有在 Apple 注册，因为注册需要每年付费。如果文件来自上面的链接，请先尝试打开一次应用并关闭提示，然后打开**系统设置**、**隐私与安全性**，向下滚动到**安全性**，点击**仍要打开**。这个按钮在尝试打开后大约保留一小时。

## 界面

| 选择检查时长 | 等待 | 查看结果 |
|---|---|---|
| ![起始界面，有三种检查时长](screenshots/start-zh.png) | ![正在检查](screenshots/running-zh.png) | ![检查结果：发现严重问题](screenshots/result-zh.png) |

图中的电脑是虚构的。

## 使用方法

1. 把文件复制到 U 盘。Linux 版和 Mac 版请先解压。
2. 请卖家关闭正在使用的程序并接上电源。风扇声音会变大。
3. 在要买的电脑上打开应用，选择**快速检查**（5 分钟）、**标准检查**（15 分钟）或**全面检查**（30 分钟）。
4. 完成**人工检查**：屏幕、声音、USB 接口、电源铭牌、外观、购买凭证。
5. 查看结果。报告保存在应用旁边；如果那里无法写入，则保存在“文稿”文件夹：`.html` 用来阅读，`.txt` 包含全部数据，可以发给懂电脑的人。

报告中有电脑名称和配置信息。公开发布之前，请先删掉电脑名称。

## 检查内容

| 部件 | 方法 |
|---|---|
| 处理器、内存、硬盘、显卡、显示器、主板 | 从固件和系统读取，不看贴纸，也不看广告 |
| BIOS | 版本和发布时间、UEFI 或 Legacy 模式、Secure Boot、TPM 版本 |
| 工程样品处理器、假显卡 | 看处理器名称；把核心数和显存位宽与真实 NVIDIA 显卡的数据表对比 |
| SSD 状况 | 从硬盘自身的健康记录读取磨损、通电时间、写入量和错误 |
| 最近 90 天的故障 | 系统日志中的突然断电、蓝屏，以及硬件、SSD 和显卡错误 |
| Windows 许可证 | 是否已激活，是否通过企业批量许可（KMS）激活 |
| 内存 | 用固定图案写满空闲内存，读回核对，再取反重复 |
| 处理器 | 所有线程计算已知答案的题目，并测量速度下降多少 |
| 显卡和显存 | 运行计算任务并核对结果 |
| 电源 | 处理器和显卡同时满载 |

没有检查过的项目绝不会显示为正常。如果电脑在测试中突然关机，下次打开应用时会提示。

## 各系统的差别

| | Windows | Linux | macOS |
|---|---|---|---|
| 压力测试 | 支持 | 支持 | 支持 |
| SSD 状况 | NVMe 始终可读，SATA 需要管理员权限 | 需要 root | 只有通过或故障 |
| 内存条 | 支持 | 需要 root | 取决于 macOS 是否提供 |
| BIOS 模式、Secure Boot、TPM | 支持 | 支持 | 不支持 |
| 突然断电、蓝屏 | 支持 | 不支持 | 不支持 |
| 日志中的处理器、SSD 和显卡故障 | 支持 | 日志可读时支持 | 不支持 |
| 显卡温度和功耗 | NVIDIA | NVIDIA | 不支持 |

## 测试情况

| 系统 | 状态 |
|---|---|
| Windows | 已在一台带 NVIDIA 显卡的 Windows 11 笔记本上测试；尚未在 Windows 10 上试过 |
| Linux，glibc 2.28 或更高 | 只在虚拟屏幕上运行过，没有真实显卡 |
| macOS 11 或更高 | 已在虚拟的 macOS 15 电脑（Intel 和 Apple 芯片）上完成一分钟检查；尚未在真实 Mac 或其他 macOS 版本上试过 |

### 核对下载的文件

`SHA256SUMS.txt` 是文件的校验值。Windows 上可在 PowerShell 中用 `Get-FileHash Computer-Checker-Windows.exe` 对比；Linux 上运行 `sha256sum -c --ignore-missing SHA256SUMS.txt`；Mac 上可用 `shasum -a 256 Computer-Checker-Mac.zip` 对比。

## 局限

- 结果良好可以降低风险，但不是保证。
- 尚未试过：声音测试、管理员模式、通过 KMS 激活的电脑，以及在有真实显卡的电脑上运行 Linux 版。在 Windows 上测试时，那台笔记本的可用内存太少，因此跳过了内存测试。
- 不读取处理器温度。这需要安装驱动，而别人的电脑上不该装驱动。应用改为测量负载下速度下降多少。
- 读不到 BIOS 密码和 BIOS 中的其他设置。请重启电脑，按 Del 或 F2，确认不用密码就能进入 BIOS。
- 软件读不到电源的品牌和功率，请看铭牌。
- 系统正在使用的内存不会被测试。
- “已激活”不能证明 Windows 是正版。应用只能识别批量激活（KMS）；这在办公电脑上很正常，在家用电脑上很少见。
- 假显卡检查只认识 NVIDIA GeForce RTX 30、40、50 系列的部分台式机显卡。其他显卡（包括笔记本显卡）只做压力测试。

## 自行编译

需要 [Rust](https://rustup.rs)。在 Linux 上编译 Windows 版还需要 mingw-w64 和 `rustup target add x86_64-pc-windows-gnu`。

```sh
cargo run --release        # 编译并在本机打开应用
cargo test                 # 运行测试
bash rakit.sh windows      # dist/Computer Checker.exe
bash rakit.sh linux        # dist/Computer Checker Linux.tar.gz，适用于 glibc 2.28 及以上
bash rakit.sh mac          # 只能在 Mac 上运行
```

Linux 包使用 Zig 链接，`rakit.sh` 会把它下载到 `~/.cache/computer-checker` 下的 Python 环境中。代码结构见 [CONTRIBUTING.md](CONTRIBUTING.md)（英文）。

## 许可证

[MIT](LICENSE)。应用所含各个库的许可证见 [THIRD-PARTY-LICENSES.txt](THIRD-PARTY-LICENSES.txt)。
