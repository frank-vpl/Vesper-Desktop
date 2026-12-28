<div align="center">

[English](README.md) · [فارسی](README.fa.md) · [中文](README.zh.md) · [Русский](README.ru.md)

<img src="docs/brand/vesper.svg" width="120" alt="Vesper VPS logo" />

# Vesper VPS Desktop

**适用于 Windows、Linux 和 macOS 的原生桌面 SSH 与 VPS 管理器——服务器舰队、终端、SFTP、隧道和加密凭据保险库，无需账户，无需云服务。**
- 打开时自动加载的 Linux 指标仪表盘，以及可点击的 SFTP 路径面包屑
- 私钥凭据可粘贴或从密钥文件加载；保险库入口密码可在设置中禁用（默认启用）

[![Latest release](https://img.shields.io/github/v/release/frank-vpl/Vesper-Desktop?style=for-the-badge&label=Latest%20release&color=101719)](https://github.com/frank-vpl/Vesper-Desktop/releases/latest)
[![Downloads](https://img.shields.io/github/downloads/frank-vpl/Vesper-Desktop/total?style=for-the-badge&label=Downloads&color=73E2BE)](https://github.com/frank-vpl/Vesper-Desktop/releases)
[![Platforms](https://img.shields.io/badge/Windows%20%7C%20Linux%20%7C%20macOS-Universal-101719?style=for-the-badge)](https://github.com/frank-vpl/Vesper-Desktop/releases/latest)
[![License](https://img.shields.io/badge/License-GPL--3.0-blue?style=for-the-badge)](LICENSE)

[![Stars](https://img.shields.io/github/stars/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/stargazers)
[![Forks](https://img.shields.io/github/forks/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/forks)
[![Issues](https://img.shields.io/github/issues/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/issues)
[![Last commit](https://img.shields.io/github/last-commit/frank-vpl/Vesper-Desktop?style=flat-square)](https://github.com/frank-vpl/Vesper-Desktop/commits)

[下载](https://github.com/frank-vpl/Vesper-Desktop/releases/latest) · [快速开始](docs/Getting-Started.md) · [文档](docs/README.md) · [更新日志](CHANGELOG.md) · [讨论](https://github.com/frank-vpl/Vesper-Desktop/discussions)

</div>

---

## 亮点

- **服务器优先**——搜索、收藏、分组、备注、操作系统徽章和快速 SSH 地址解析
- **真实 SSH 会话**——多会话、密码与私钥认证、严格主机密钥验证和首次指纹确认
- **终端与 SFTP**——带搜索和代码片段的 xterm.js 终端，以及 SFTP 浏览、上传、下载、重命名、复制、移动和删除
- **加密保险库**——口令保护的凭据、RSA 密钥生成，以及与 Android 版 Vesper VPS 兼容的加密备份
- 复制代码片段、公钥和终端所选文本时显示 Toast 确认提示
- **无账户、无广告、无分析、无云**——服务器和秘密只留在您的电脑上
- **8 种语言**——英语、波斯语和阿拉伯语 RTL、简体中文、俄语、土耳其语、德语和法语
- **43 个终端主题**——明暗配色、实时外观设置和服务器列表 IP 隐藏

## 截图

|  |  |
| --- | --- |
| ![深色主题的主机列表](docs/screenshots/fleet-dark.jpg) | ![深色主题的 SSH 终端](docs/screenshots/terminal-dark.jpg) |
| **主机列表 — 深色** | **终端 — 深色** |
| ![SFTP 文件管理器](docs/screenshots/sftp.jpg) | ![Linux 指标面板](docs/screenshots/metrics.jpg) |
| **SFTP 文件管理器** | **指标面板** |
| ![浅色主题的主机列表](docs/screenshots/fleet-light.jpg) | ![浅色主题的全屏终端](docs/screenshots/terminal-light.jpg) |
| **主机列表 — 浅色** | **终端 — 浅色** |

## 功能

### 服务器与连接

- 创建、编辑和删除服务器，支持搜索、收藏、分组、排序和备注
- 粘贴 SSH 命令或地址即可快速连接
- 使用密码或 SSH 密钥的多会话连接
- 首次连接确认 SHA-256 主机指纹，之后严格验证；密钥变化会被阻止，绝不静默替换
- 已知主机管理和不记录命令的有限活动历史

### 终端、文件与隧道

- 完整终端会话，支持输出搜索、可关闭的历史命令补全、代码片段和 43 个主题
- SFTP 目录浏览与搜索、创建文件夹、多文件上传下载、进度和取消
- 重命名、复制、移动和删除远程文件与文件夹，破坏性操作需确认
- 按需 Linux 指标：发行版、内核、架构、运行时间、CPU、负载、内存、交换、磁盘和网络
- 连接期间添加和移除本地 TCP SSH 端口转发

### 保险库、备份与隐私

- 至少 12 个字符的本地口令保护保险库；密码和私钥在存储时保持加密
- RSA 密钥生成与可复制公钥，支持密码和私钥凭据
- 口令保护的加密备份导出与恢复，包括导入 Android Vesper 备份
- 服务器列表 IP 隐藏、可选屏幕内容保护和保险库锁定
- 无账户、广告、分析或云依赖

### 体验

- 桌面服务器、会话、工具和设置集中在一个工作区
- 支持波斯语和阿拉伯语 RTL 界面；终端地址和输出保持 LTR
- Windows x64、Linux x86_64 和 macOS Universal（Apple Silicon + Intel）构建
- 与 [Android 版 Vesper VPS](https://github.com/frank-vpl/Vesper-VPS) 共享身份、主题和备份格式

## 下载

从 [GitHub Releases](https://github.com/frank-vpl/Vesper-Desktop/releases/latest) 获取最新构建。Windows 构建未签名，macOS 构建为 ad-hoc 签名，首次启动时系统可能要求确认。

| Build |  |
| --- | --- |
| **Windows x64 Setup** | 64 位 Windows 安装程序，可选桌面快捷方式 |
| **Windows x64 Portable** | 64 位 Windows 便携 ZIP |
| **Linux x86_64 AppImage** | 64 位 Linux 便携 AppImage |
| **Linux x86_64 .deb** | Debian/Ubuntu 软件包 |
| **Linux x86_64 .rpm** | Fedora/RHEL/openSUSE 软件包 |
| **Linux x86_64 .tar.gz** | 便携归档；需要 GTK/WebKitGTK 运行库 |
| **macOS Universal .dmg** | 包含 Apple Silicon（ARM64）和 Intel（x86_64）的磁盘映像 |
| **macOS Universal .zip** | 包含 Universal 应用的 ZIP |

> 安装前请使用每个版本附带的 `SHA256SUMS.txt` 验证下载。

## 快速开始

1. **下载**[最新版本](https://github.com/frank-vpl/Vesper-Desktop/releases/latest)中适合您平台的构建。
2. **创建保险库**，使用至少 12 个字符的本地口令并妥善保存；口令无法恢复。
3. **添加凭据和服务器**，首次连接前独立核对 SHA-256 主机指纹。

## 项目状态

Vesper VPS Desktop 正在积极公开开发。请先使用非关键服务器测试，并报告问题时附上操作系统、版本和架构。终端兼容性取决于远程 shell 和程序，高级 TUI 行为应在您的工作流程中验证。

## 从源码构建

需要 Rust stable。Linux 还需要 GTK 3、WebKitGTK 4.1、OpenSSL、libxdo、Ayatana AppIndicator 和 D-Bus 开发包。Windows 使用 MSVC、WebView2 和 NSIS。macOS 打包使用 Xcode 命令行工具并创建 Universal 应用。

```bash
cargo test --locked
cargo build --release --locked
```

## 技术栈

- **界面**——Rust · Dioxus Desktop · xterm.js
- **SSH**——通过 ssh2 使用 libssh2 · SFTP · 本地端口转发
- **存储**——加密本地保险库 · 口令派生密钥 · Android 兼容加密备份
- **构建**——Cargo · GitHub Actions · NSIS · Universal macOS 打包

## 开发者

**Hossein Pira** — Telegram [@h3dev](https://t.me/h3dev) · GitHub [@frank-vpl](https://github.com/frank-vpl) · h3dev.pira@gmail.com

## 许可证

Vesper VPS Desktop 是采用 [GNU General Public License v3.0](LICENSE) 的自由软件。第三方组件及其许可证见 [licenses/README.md](licenses/README.md)。
