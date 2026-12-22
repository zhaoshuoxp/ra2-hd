# Red Alert 2 HD · 红色警戒 2 高清版

<p align="center"><strong>简体中文</strong> · <a href="README.en.md" lang="en">English</a></p>

在 macOS 和 Windows 上以高清美术游玩《命令与征服：红色警戒 2》和《尤里的复仇》。
游戏运行在 [VERA20K](https://github.com/YuriPlanet/vera20k) 引擎的修改版上；VERA20K 是用 Rust
重新实现的《尤里的复仇》引擎。高清美术来自 [Electron RA2 HD](electron/) 项目（release `0.5`）。
你需要自己拥有这两款游戏。

本项目是 VERA20K 的修改版，不是 VERA20K，VERA20K 的开发者不为它提供支持。本项目与
Electronic Arts 无关，也未获其认可。

[![Red Alert 2 HD：高清美术、实机对战、宽屏主菜单、战役选关、载入画面和高清侧边栏](ra2hd/docs/images/ra2hd-showcase.jpg)](ra2hd/docs/images/ra2hd-showcase.jpg)

## 功能

- **2x 或 4x 高清美术**：单位、建筑、地形、树木、矿石、桥梁、建造图标和建筑血格，在
  **选项 → 高清画面**里选择（关、2x、4x；按 Page Up 切换）。178% 和 200% 缩放下依然清晰。
- **两款游戏**：启动时选择红色警戒 2 或尤里的复仇，各自有自己的启动画面、片头、菜单和战役。
- **战役**：两款游戏的盟军和苏军全部任务，带选关、三种难度和存档读档。
- **遭遇战**：对战原版 AI，支持宽屏，最窄到 16:10。
- **高清界面**：主菜单、战役页、任务简报、载入画面、结算页以及胜利和失败横幅都重新以高清绘制。
- **高清过场动画**：KingsZNHONE 的高清过场和雷达通讯影片，缺失时回退到原版影片。
- **离线修改器**：资金、建造时间、治疗、无敌、全科技等，仅限离线游戏。
- **语言**：游戏文字可选英文、简体中文或繁体中文，每个界面都有高清中文字体。

联机和局域网对战来自 VERA20K，尚未在高清美术下测试。

## 需要准备

- **游戏**：你自己安装的红色警戒 2 和尤里的复仇。EA App、Steam 上的
  《Command & Conquer: The Ultimate Collection》和零售光盘安装都可以。本项目不附带任何 EA 游戏文件。
- **macOS**：Apple 芯片（M1 及以后）的 Mac。不支持 Intel Mac。
- **Windows**：64 位 Windows 10 或 11。
- **磁盘**：程序和高清美术约 8 GB，高清过场动画另需约 5.5 GB。

## 安装

1. 下载：
   - 你的系统对应的程序，在[最新的 release](https://github.com/zhaoshuoxp/ra2-hd/releases/latest)：
     `RA2HD-1.1.1-macOS-arm64.zip`（Apple Silicon）或 `RA2HD-1.1.1-Windows-x64.zip`；
   - 高清美术分卷 `RA2HD-1.0.0-Mod.7z.001` ～ `.004`，两个系统共用，需要全部下载，在
     [v1.0.0 release](https://github.com/zhaoshuoxp/ra2-hd/releases/tag/v1.0.0)（`.001` 和 `.004` 在 2026-12-21 更新过，要一起用新的）；
   - 可选的高清过场动画分卷 `RA2HD-1.0.0-Movies.7z.001` ～ `.003`，同样在 v1.0.0 release；
   - 两个 release 各自的 `SHA256SUMS.txt`，用来校验下载的文件。
2. 新建一个文件夹（例如 `D:\RA2HD` 或 `~/RA2HD`），把下面三样放在里面、互相并列：

   ```text
   RA2HD/
     RA2HD.app 或 RA2HD-Windows/   程序（解压 zip 得到）
     RA2HD-Mod/                    高清美术（解压 Mod 分卷得到）
     RA2HD-Movies/                 高清过场动画（可选，解压 Movies 分卷得到）
   ```

   解压分卷时只打开第一个 `.7z.001`，其余分卷会自动读取。Windows 用
   [7-Zip](https://www.7-zip.org/)；macOS 用 [Keka](https://www.keka.io/) 或在终端运行
   `7zz x RA2HD-1.0.0-Mod.7z.001`（`brew install sevenzip`）。
3. 准备游戏文件：你需要自己正版的《红色警戒 2》和《尤里的复仇》（EA App、Steam、Origin 或光盘版），
   即含有 `ra2.mix` 和 `ra2md.mix` 的那个文件夹。游戏原地读取，不会改动其中的任何文件。
   在 Mac 上，可以把 Windows 电脑上装好的游戏文件夹整个复制过来，CrossOver / Whisky 等
   Wine 环境里的安装也能自动找到。
4. 启动：
   - **Windows**：双击 `RA2HD-Windows\RA2HD.cmd`。第一次运行时它会在 EA App、Steam、Origin
     和光盘版的安装位置里查找游戏，找到后询问是否使用；选“否”可以自己选择文件夹。随后它会建立
     `RA2HD-Play` 文件夹和桌面快捷方式，以后从快捷方式启动即可。SmartScreen 提示“Windows 已保护你的电脑”时，
     点击**更多信息**，再点击**仍要运行**（程序没有签名）。
   - **macOS**：程序没有经过公证，第一次打开前先在终端运行一次（路径换成你的文件夹）：

     ```sh
     xattr -dr com.apple.quarantine ~/RA2HD/RA2HD.app
     ```

     然后双击 `RA2HD.app`。第一次运行时它会查找游戏文件夹，找不到时让你选择。也可以不运行上面的命令，
     改为在**系统设置 → 隐私与安全性**里点击**仍要打开**。

设置、存档和日志在 Windows 上位于 `RA2HD-Play`，在 macOS 上位于
`~/Library/Application Support/RA2HD`。

### 从 1.1.0 或 1.0.0 升级

换程序即可，`RA2HD-Movies` 保持不动，设置会自动沿用。`RA2HD-Mod` 如果是 2026-12-21 之前下载的，再装一次高清补丁：
从 [v1.1.1 release](https://github.com/zhaoshuoxp/ra2-hd/releases/tag/v1.1.1) 下载 `RA2HD-1.1.1-HD-Hotfix.zip`，
用解压出的 `voxels.mix` 替换 `RA2HD-Mod/hd_art/pack/` 里的同名文件（修复光棱坦克和多功能步兵车变回原版像素）。

- **macOS**：用新的 `RA2HD.app` 替换旧的，再运行一次上面的 `xattr` 命令。
- **Windows**：把新的 zip 解压覆盖到原来的 `RA2HD-Windows` 文件夹（不要删除其中的 `RA2HD-Play`），
  然后双击一次 `RA2HD.cmd`：它会把新程序换进 `RA2HD-Play`，之后桌面快捷方式启动的就是新版本。

1.1.0 的存档可以继续使用；1.0.0 的存档不保证能读取。联机对战需要双方版本相同。

## 从源码编译

需要 [Rust](https://rustup.rs/) 1.97 或更高版本和 Git；macOS 上还要运行
`xcode-select --install`，Windows 上需要 Visual Studio C++ 生成工具。另外需要高清美术（从
release 下载并解压的 mod 分卷）。

```sh
git clone https://github.com/zhaoshuoxp/ra2-hd.git
cd ra2-hd
cp VERA.INI.example VERA.INI
# 编辑 VERA.INI，把 [Paths] 下的 GameDir 设为你的游戏文件夹。
cargo build --release --bin vera20k
```

要用 mod 打出 macOS app 和 Windows 包，把 `ra2hd/config.example.toml` 复制为
`ra2hd/config.toml`，把 `mod` 设为解压后的 mod 文件夹，然后运行：

```sh
ra2hd/packaging/build_packages.sh ~/RA2HD-packages --no-build
```

打包脚本和开发工具见 [ra2hd/README.md](ra2hd/README.md)，本项目对 VERA20K 的每一项改动见
[tools/ra2hd/README.md](tools/ra2hd/README.md)（英文）。

## 仓库结构

| 路径 | 内容 |
| --- | --- |
| `/` | 加上本项目改动的 VERA20K 引擎（Rust）。 |
| `tools/ra2hd/` | 对 VERA20K 的改动清单、app 打包脚本和上游同步脚本。 |
| `ra2hd/` | 打包脚本、制作高清 mod 的工具，以及本项目的计划和记录。 |
| `electron/` | 之前的 Electron RA2 HD 项目（release `0.5`，标签 `electron-v0.5`），原样保留。 |

## 已知限制

- macOS 版只支持 Apple 芯片，只做了临时签名，没有公证。
- 联机和局域网对战没有在高清美术下测试。
- 引擎是 VERA20K 的：VERA20K 与原版游戏不同的地方，本项目也一样。

## 致谢

- **[VERA20K](https://github.com/YuriPlanet/vera20k)**，作者 Halvor Nikolai Rusten 和 VERA20K
  贡献者：本项目所基于的引擎。
- **Electron RA2 HD**（[`electron/`](electron/)）：高清美术的来源。它基于
  [huangkaoya/ts-redalert2](https://github.com/huangkaoya/ts-redalert2)，详见
  [electron/README.md](electron/README.md)。
- **KingsZNHONE**：高清过场动画包，由作者公开分享。
- 通过 VERA20K 包含：[Ares Contributors](LICENSES/Ares.txt)、
  [Phobos Developers](docs/en/phobos.md#original-project-and-authors) 和
  [Kratos Authors](docs/en/kratos.md#original-project-and-authors) 开发的软件。

## 许可与法律声明

- **引擎代码**（`electron/` 以外的全部内容）：GPL-3.0（[LICENSE-GPL](LICENSE-GPL)），并适用
  VERA20K 的 [LEGAL.md](LEGAL.md) 中的附加条款和声明，因为本项目是 VERA20K 的修改版。第三方组件
  保留各自的许可证（[LICENSES/](LICENSES/)）。
- **`electron/`**：适用其自己的 [LICENSE](electron/LICENSE)。其中包含从 Chrono Divide 客户端重建的
  代码，这部分不以 GPL-3.0 或任何其他开源许可证授权。
- **高清美术和高清过场动画**：由 Electronic Arts 的原版美术和影片衍生而来，仅供拥有正版游戏的
  玩家个人、非商业使用。它们不授予对原版美术的任何权利，也不适用 GPL-3.0。
- **游戏文件**：玩家自行提供红色警戒 2 和尤里的复仇的文件。Command & Conquer 和 Red Alert 是
  Electronic Arts Inc. 的商标。游戏文件仍归 Electronic Arts 所有，截图中的游戏美术归
  Electronic Arts 所有。本项目与 Electronic Arts 无关，也未获其认可。
