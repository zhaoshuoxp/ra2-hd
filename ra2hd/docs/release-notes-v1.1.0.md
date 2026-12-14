# RA2 HD 1.1.0

红色警戒 2 与尤里的复仇高清版，运行在 VERA20K 引擎的修改版上（VERA20K 0.5.0）。
Red Alert 2 and Yuri's Revenge in HD, in a changed version of the VERA20K
engine (VERA20K 0.5.0).

## 简体中文

**这个发布不包含任何 EA 的游戏文件。** 你需要自己正版的《红色警戒 2》和《尤里的复仇》
（EA App、Steam、Origin 或光盘版）。游戏原地读取你的安装，不会改动其中的文件。

### 下载

这个版本只更新了程序。**高清美术和高清过场动画与 1.0.0 完全相同，没有重新上传**，请从 v1.0.0 下载；
已经装过 1.0.0 的话，`RA2HD-Mod` 和 `RA2HD-Movies` 直接沿用。

| 文件 | 内容 | 位置 |
|---|---|---|
| `RA2HD-1.1.0-macOS-arm64.zip` | macOS 程序（Apple Silicon，未公证） | 本页 |
| `RA2HD-1.1.0-Windows-x64.zip` | Windows 程序 | 本页 |
| `SHA256SUMS.txt` | 上面两个文件的校验值 | 本页 |
| `RA2HD-1.0.0-Mod.7z.001` ～ `.004` | 高清美术，两个系统共用，全部下载 | [v1.0.0][v100]：[.001][m1] [.002][m2] [.003][m3] [.004][m4] |
| `RA2HD-1.0.0-Movies.7z.001` ～ `.003` | 高清过场动画（可选） | [v1.0.0][v100]：[.001][v1] [.002][v2] [.003][v3] |
| 分卷的校验值 | | [v1.0.0 的 SHA256SUMS.txt][sums] |

第一次安装：把程序、`RA2HD-Mod` 和 `RA2HD-Movies` 解压到同一个文件夹里并列放好，然后启动：Windows 双击
`RA2HD-Windows\RA2HD.cmd`，macOS 先运行 `xattr -dr com.apple.quarantine RA2HD.app` 再打开。
第一次运行会查找游戏文件夹，找不到时让你选择。详细步骤见仓库首页的 README。

### 从 1.0.0 升级

- **macOS**：用新的 `RA2HD.app` 替换旧的，再运行一次 `xattr -dr com.apple.quarantine RA2HD.app`。
- **Windows**：把新的 zip 解压覆盖到原来的 `RA2HD-Windows` 文件夹（保留其中的 `RA2HD-Play`），
  然后双击一次 `RA2HD.cmd`，它会把新程序换进 `RA2HD-Play`；之后桌面快捷方式启动的就是新版本。
- 设置自动沿用：引擎现在把游戏文件夹和模组记在 `VERA.INI` 里，旧的 `config.toml` 在第一次启动时自动导入。
- 1.0.0 的存档不保证能在 1.1.0 里读取。

### 这个版本的变化

引擎从 VERA20K 0.4.7 更新到 0.5.0：

- 模拟分摊到多个处理器核心，单位很多的后期对局更流畅。
- 新的寻路，桥梁和隘口处的行进更好；可以在遭遇战的游戏选项里关掉“VERA20K 寻路”改回原来的移动方式。
- 按 Esc 打开新的暂停菜单；高回报率鼠标不再造成延迟；选图页可以筛选和用滚轮翻页。
- 修复了一批问题：桥梁（两端被毁后中段下沉、桥下的矿石可以采集）、间谍卫星与战争迷雾、奴隶矿场在悬崖边展开。
- 新的可选项：“修复原版游戏 Bug”、超级武器数量限制。

本项目自己的变化：

- 离线修改器继续可用，使用修改器的对局现在也会保存回放。
- 引擎自带的作弊面板和作弊码在本项目里不提供，修改器是唯一的作弊工具。
- 进入对局时不再有画面缓动到位的过渡，第一帧就是最终视野。

致谢：VERA20K 引擎（GPL-3.0）；高清美术来自 Electron RA2 HD v0.5；高清过场动画由 KingsZNHONE
公开分享。本项目与 EA 和 VERA20K 的开发者均无关联；高清美术和影片仅供拥有正版游戏的玩家个人、非商业使用。

## English

**This release contains no EA game files.** You need your own copy of Red
Alert 2 and Yuri's Revenge (EA App, Steam, Origin or CD). The game reads your
installation in place and changes nothing in it.

### Downloads

Only the programs are new. **The HD art and the HD movies are exactly those of
1.0.0 and were not uploaded again**: download them from v1.0.0, or keep the
`RA2HD-Mod` and `RA2HD-Movies` you already have.

| File | What it is | Where |
|---|---|---|
| `RA2HD-1.1.0-macOS-arm64.zip` | the macOS program (Apple Silicon, not notarised) | this page |
| `RA2HD-1.1.0-Windows-x64.zip` | the Windows program | this page |
| `SHA256SUMS.txt` | checksums of the two files above | this page |
| `RA2HD-1.0.0-Mod.7z.001` to `.004` | the HD art, shared by both systems; download all | [v1.0.0][v100]: [.001][m1] [.002][m2] [.003][m3] [.004][m4] |
| `RA2HD-1.0.0-Movies.7z.001` to `.003` | the HD movies (optional) | [v1.0.0][v100]: [.001][v1] [.002][v2] [.003][v3] |
| checksums of the volumes | | [v1.0.0's SHA256SUMS.txt][sums] |

A first install: unpack the program, `RA2HD-Mod` and `RA2HD-Movies` side by
side in one folder, then start: on Windows double-click
`RA2HD-Windows\RA2HD.cmd`; on macOS run
`xattr -dr com.apple.quarantine RA2HD.app` once, then open it. The first run
looks for the game folder and asks for it when it finds none. The README on
the repository's front page has every step.

### Upgrading from 1.0.0

- **macOS**: replace the old `RA2HD.app` with the new one and run
  `xattr -dr com.apple.quarantine RA2HD.app` once more.
- **Windows**: unpack the new zip over the old `RA2HD-Windows` folder (keep
  the `RA2HD-Play` folder in it), then double-click `RA2HD.cmd` once: it puts
  the new program into `RA2HD-Play`, and the desktop shortcut starts the new
  version from then on.
- Your settings carry over: the engine now keeps the game folder and the mod
  in `VERA.INI`, and imports the old `config.toml` on the first start.
- Saves from 1.0.0 may not load in 1.1.0.

### What changed

The engine goes from VERA20K 0.4.7 to 0.5.0:

- The simulation is spread over several processor cores, so late games with
  many units run more smoothly.
- New pathfinding, better at bridges and chokepoints; turn "VERA20K
  Pathfinding" off in the skirmish Game Options for the earlier movement.
- A new pause menu on Esc; a high polling rate mouse no longer causes lag; the
  map page can be filtered and scrolled with the wheel.
- Fixes: bridges (the middle sinks when both ends are destroyed, ore under a
  bridge can be harvested), Spy Satellites and fog of war, Slave Miners
  deploying by a cliff.
- New options: "Fix Original Gameplay Bugs" and a superweapon limit.

RA2 HD's own changes:

- The offline trainer still works, and a game played with it now keeps its
  replay.
- The engine's own Cheat Panel and cheat codes are not offered; the trainer
  is the one cheat tool.
- A match no longer eases the view into place as it starts: the first frame
  is the final view.

Credits: the VERA20K engine (GPL-3.0); the HD art from Electron RA2 HD v0.5;
the HD movies shared publicly by KingsZNHONE. Not affiliated with EA or the
VERA20K developers; the HD art and movies are for personal, non-commercial
use by owners of the games.

[v100]: https://github.com/zhaoshuoxp/ra2-hd/releases/tag/v1.0.0
[m1]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.001
[m2]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.002
[m3]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.003
[m4]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.004
[v1]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Movies.7z.001
[v2]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Movies.7z.002
[v3]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Movies.7z.003
[sums]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/SHA256SUMS.txt
