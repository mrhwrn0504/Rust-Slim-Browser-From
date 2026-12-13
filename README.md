<div align="center">

<img src="branding/form_logo.png" alt="浏览器 Logo" width="96" height="96" />

# 浏览器 (`Rust-Slim-Browser-From`)

**轻盈瓷白视觉 · 微软三引擎起始页 · 低内存 Rust Win32 启动器与 Gecko 深度调优桌面浏览器**

[![Platform](https://img.shields.io/badge/Platform-Windows%2010%2F11%20x64-0078D4?style=flat-square&logo=windows)](#)
[![Engine](https://img.shields.io/badge/Engine-Gecko%20160-FF7139?style=flat-square&logo=firefox)](#)
[![Launcher](https://img.shields.io/badge/Launcher-Rust%20Win32-DEA584?style=flat-square&logo=rust)](#)
[![CI](https://img.shields.io/github/actions/workflow/status/mrhwrn0504/Rust-Slim-Browser-From/launcher-ci.yml?label=Launcher%20CI&style=flat-square)](https://github.com/mrhwrn0504/Rust-Slim-Browser-From/actions)
[![License](https://img.shields.io/badge/License-MPL--2.0-5B21B6?style=flat-square)](LICENSE)
[![Stars](https://img.shields.io/github/stars/mrhwrn0504/Rust-Slim-Browser-From?style=flat-square)](https://github.com/mrhwrn0504/Rust-Slim-Browser-From/stargazers)

[核心特性](#-核心特性) · [实测数据](#-性能与内存实测) · [架构设计](#-架构设计) · [目录结构](#-仓库结构) · [构建与打包](#-构建与部署) · [开源协议](#-开源协议)

</div>

---

## ✨ 核心特性

### 🎨 现代瓷白极简界面
- **去框一体视口与悬浮圆角标签**：采用单一无冲突单通道 [userChrome.css](theme/chrome/userChrome.css)，打造冬日雾灰渐变顶栏、独立悬浮圆角矩形标签页、清晰对比度边框与 46px 高亮地址栏。
- **macOS 风格三色点缀与清晰导航图标**：顶部集成高对比三色圆点，导航栏、书签、历史、下载、截图与扩展按钮全部采用高清矢量 SVG。
- **Windows 11 自适应收放滚动条**：平时静息收窄不占视口宽度，鼠标悬停至底部或右侧边缘时自动平滑展开至 `16px`，兼顾极简美感与拖拽手感。

### 🔍 微软挂载起始页 & 多引擎一键切换
- **经典微软标识居中挂载**：内置纯本地零外网请求静态起始页 [blanktab.html](startpage/blanktab.html)，搭配温柔浅色渐变与可一键开关的 30fps 飘雪彩蛋（失焦或隐藏页面时自动暂停，零后台耗电）。
- **三引擎即时切换**：支持在首页搜索框内一键切换 **Bing（国内版）**、**Google** 与 **Baidu**，并持久化同步为浏览器默认搜索引擎；支持自由增删底部常用快捷网页。

### ⚡ 极致响应与低内存架构
- **零警告 Rust Win32 启动器**：[launcher/src/main.rs](launcher/src/main.rs) 仅 `277` 行，自动清理遗留 `parent.lock`、毫秒级绑定窗口标题与原生图标，并释放全部 `HICON` 句柄。
- **三段式启动稳态与空闲工作集修剪**：冷启动期零前台干扰，窗口稳定后（`4.5s / 9.0s / 14.0s`）及最小化或用户空闲时，通过 `SetProcessWorkingSetSize` 温和回收未激活内存页，避免长期运行内存膨胀。
- **SpiderMonkey 与 WebRender 精细边界**：启用 `javascript.options.discardSystemSource`、`6ms` 增量 GC 切片、`1MB` 苗圃上限及合理贴图/解码缓存配额，保持高刷平滑拖拽不掉帧。

---

## 📊 性能与内存实测

> 测试环境：Windows x64 本地实测（未打开外部网页时的空载桌面启动对比；底层 Gecko `xul.dll` 通过 Windows 原生 LZX 透明压缩减少磁盘占用）。

| 评测维度 | 优化前基线 | 当前实测表现 | 说明 |
| :--- | :---: | :---: | :--- |
| **热启动窗口弹出耗时** | `639 ms` | **`171.0 ms`**（区间 `142.7–238.9 ms`） | 移除冗余 `autoconfig` 同步写盘与骨架屏停滞 |
| **未开网页工作集内存（+6 秒）** | `518.60 MB` | **`96.42 MB`** | 启动稳定期修剪后 |
| **未开网页工作集内存（+16 秒）** | — | **`73.55 MB`** | 含主进程与所有子进程总工作集 |
| **本地运行目录磁盘占用** | `2928.1 MB` | **`398.2 MB`**（实际占盘） | 清理 600+ 杂项文件并启用 NTFS LZX 透明压缩 |
| **Rust 启动器编译状态** | `5` 条警告 | **`0` 条警告 · `2/2` 测试通过** | `cargo test --offline` & `--release` 验证 |

---

## 🏗 架构设计

```mermaid
flowchart LR
    A["桌面入口 浏览器.lnk"] --> B["Rust Win32 启动器 (launcher)"]
    B -->|"清理 parent.lock · 标题/图标守护"| C["Gecko 内核 (zen.exe)"]
    B -->|"4.5s / 9.0s / 14s 及空闲修剪"| D["OS 工作集回收 (SetProcessWorkingSetSize)"]
    C --> E["瓷白主题层 (userChrome.css / userContent.css)"]
    C --> F["低内存配置层 (user.js / aether-defaults.js)"]
    C --> G["微软居中起始页 (startpage / blanktab.html)"]
```

---

## 📁 仓库结构

```text
.
├── .github/
│   ├── ISSUE_TEMPLATE/         # Bug 反馈与功能建议模板
│   ├── workflows/launcher-ci.yml # Windows Rust 启动器自动编译与单元测试 CI
│   └── PULL_REQUEST_TEMPLATE.md
├── branding/                   # 统一品牌图标与徽标资源 (ICO / PNG / SVG)
├── config/                     # 运行时高性能配置 (user.js / aether-defaults.js / policies.json)
├── launcher/                   # 零警告 Rust Win32 启动器源码与资源脚本
│   ├── src/main.rs
│   ├── build.rs
│   ├── app.rc
│   └── Cargo.toml
├── scripts/
│   └── apply-and-package.ps1   # 一键部署配置、编译启动器并生成干净绿色发布包
├── startpage/                  # 微软居中挂载 + Bing/Google/Baidu 起始页源码
├── theme/chrome/               # 单通道精简极简瓷白浏览器样式
├── .gitignore
├── LICENSE
└── README.md
```

---

## 🛠 构建与部署

### 1. 克隆仓库并编译 Rust Win32 启动器
需要安装 Rust 工具链（edition 2024）及 Windows 10/11 SDK（含 `rc.exe`）：

```powershell
git clone https://github.com/mrhwrn0504/Rust-Slim-Browser-From.git
cd Rust-Slim-Browser-From\launcher
cargo test
cargo build --release
```

### 2. 一键同步主题、配置与打包发布
在已准备好的运行时或发布目录上运行打包脚本（不会包含任何个人隐私数据）：

```powershell
.\scripts\apply-and-package.ps1 -TargetDir "$env:LOCALAPPDATA\Browser"
```

---

## 🤝 参与贡献

欢迎通过 [Issues](../../issues) 提交 Bug 反馈或界面/性能优化建议，提交 PR 前请确认：
- Rust 启动器通过 `cargo test` 且无新增编译警告；
- CSS 修改避免使用全局 `*` 通配符选择器；
- 不在仓库中提交任何包含个人浏览历史、Cookies、凭据或调试日志的文件。

---

## 📜 开源协议

本项目启动器、主题、配置与起始页定制代码基于 [Mozilla Public License 2.0 (MPL-2.0)](LICENSE) 开源发布。底层渲染引擎及组件归属 Mozilla Firefox 与 Zen Browser 上游开源社区版权所有。
