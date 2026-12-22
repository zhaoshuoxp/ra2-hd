# RA2 HD 1.1.1

红色警戒 2 与尤里的复仇高清版，运行在 VERA20K 引擎的修改版上（VERA20K 0.5.0）。
Red Alert 2 and Yuri's Revenge in HD, in a changed version of the VERA20K
engine (VERA20K 0.5.0).

## 简体中文

> **2026-12-21 高清补丁：** 修复光棱坦克开火和蓄力时、多功能步兵车载员后整车变回原版像素的问题。
> 程序没有变化，不用重新下载。
>
> **已经装好游戏的：**
> 1. 退出游戏，下载 [RA2HD-1.1.1-HD-Hotfix.zip][hotfix]（约 176 MB）并解压，得到 `voxels.mix`。
> 2. 把它放进 `RA2HD-Mod` 文件夹里的 `hd_art/pack/`，替换同名文件。Windows 和 macOS 都一样。
> 3. 重新启动游戏即可，设置和存档不受影响。
>
> **2026-12-21 之后才下载高清美术分卷的：** 分卷已包含这个修复，不需要补丁。

**这个发布不包含任何 EA 的游戏文件。** 你需要自己正版的《红色警戒 2》和《尤里的复仇》
（EA App、Steam、Origin 或光盘版）。游戏原地读取你的安装，不会改动其中的文件。

### 下载

这是一个修复版本。高清美术和高清过场动画的分卷在 v1.0.0 下载；已经装过 1.0.0 或 1.1.0 的话，
`RA2HD-Movies` 直接沿用，`RA2HD-Mod` 装上面的高清补丁即可，不用重新下载分卷。

| 文件 | 内容 | 位置 |
|---|---|---|
| `RA2HD-1.1.1-macOS-arm64.zip` | macOS 程序（Apple Silicon，未公证） | 本页 |
| `RA2HD-1.1.1-Windows-x64.zip` | Windows 程序 | 本页 |
| `RA2HD-1.1.1-HD-Hotfix.zip` | 高清补丁，只给 2026-12-21 之前下载过高清美术的玩家 | 本页 |
| `SHA256SUMS.txt` | 上面三个文件的校验值 | 本页 |
| `RA2HD-1.0.0-Mod.7z.001` ～ `.004` | 高清美术（`.001`、`.004` 于 2026-12-21 更新），两个系统共用，全部下载 | [v1.0.0][v100]：[.001][m1] [.002][m2] [.003][m3] [.004][m4] |
| `RA2HD-1.0.0-Movies.7z.001` ～ `.003` | 高清过场动画（可选） | [v1.0.0][v100]：[.001][v1] [.002][v2] [.003][v3] |
| 分卷的校验值 | | [v1.0.0 的 SHA256SUMS.txt][sums] |

第一次安装：把程序、`RA2HD-Mod` 和 `RA2HD-Movies` 解压到同一个文件夹里并列放好，然后启动：Windows 双击
`RA2HD-Windows\RA2HD.cmd`，macOS 先运行 `xattr -dr com.apple.quarantine RA2HD.app` 再打开。
第一次运行会查找游戏文件夹，找不到时让你选择。详细步骤见仓库首页的 README。

### 从 1.1.0 或 1.0.0 升级

- **macOS**：用新的 `RA2HD.app` 替换旧的，再运行一次 `xattr -dr com.apple.quarantine RA2HD.app`。
- **Windows**：把新的 zip 解压覆盖到原来的 `RA2HD-Windows` 文件夹（保留其中的 `RA2HD-Play`），
  然后双击一次 `RA2HD.cmd`，它会把新程序换进 `RA2HD-Play`；之后桌面快捷方式启动的就是新版本。
- 设置自动沿用。1.1.0 的存档和回放可以继续使用；1.0.0 的存档不保证能读取。
- 局域网和在线对战需要双方都是 1.1.1，1.1.1 不能和 1.1.0 联机。

### 这个版本的变化

- Windows 程序不再需要单独安装 VC++ 运行库（之前在没有装过它的电脑上会提示找不到 `VCRUNTIME140.dll`）。
- 开着修改器的“无限电力”“全科技”或“科技加速”结束的对局，回放现在能完整播放到最后；1.1.0 录下的这类回放也能播放。
- 4x 高清美术（`HdArtDensity=4`）下，雪地等地形的部分建筑（例如坦克碉堡和民房）不再画成两倍大、偏离原位。
- 在对局中或选项里切换高清美术后，缩放立即更新，不用再调整窗口大小。
- 关闭垂直同步时，暂停、打开菜单或切换窗口后回到游戏，不再暂时掉回限速模式。
- 接近 4:3 的窗口（例如 1440x1050）使用原版的 4:3 遭遇战页面，选图预览不再被挤成窄条。
- 从任务浏览器开始的关卡也有开局自动存档。
- Windows 版的高清过场动画按解码器给出的显示区域裁剪，底部不再多出一条杂色。
- Windows 包被移动或改名后，`RA2HD.cmd` 会自动重新连接高清美术和过场动画；Steam 库在已拔掉的硬盘上、
  文件夹名带方括号时，安装也不再中断。
- 加载页左下角的许可证说明只显示仓库地址，不再显示一长串具体版本链接。
- 一些中文界面文字和简报换行的小修正。

致谢：VERA20K 引擎（GPL-3.0）；高清美术来自 Electron RA2 HD v0.5；高清过场动画由 KingsZNHONE
公开分享。本项目与 EA 和 VERA20K 的开发者均无关联；高清美术和影片仅供拥有正版游戏的玩家个人、非商业使用。

## English

> **HD hotfix, 2026-12-21:** the Prism Tank no longer turns to its original
> pixels while it fires and recharges, nor the IFV with a passenger aboard.
> The programs are the same; there is no need to download them again.
>
> **If the game is already installed:**
> 1. Quit the game, download [RA2HD-1.1.1-HD-Hotfix.zip][hotfix] (about
>    176 MB) and unpack it: it holds `voxels.mix`.
> 2. Put it into `hd_art/pack/` in your `RA2HD-Mod` folder, replacing the file
>    of that name. Windows and macOS are the same.
> 3. Start the game again. Settings and saves are not touched.
>
> **If you download the HD art volumes after 2026-12-21:** they have the fix
> already; you do not need the hotfix.

**This release contains no EA game files.** You need your own copy of Red
Alert 2 and Yuri's Revenge (EA App, Steam, Origin or CD). The game reads your
installation in place and changes nothing in it.

### Downloads

A bug fix release. The HD art and HD movie volumes are in v1.0.0. If you have
1.0.0 or 1.1.0 already, keep your `RA2HD-Movies`, and give your `RA2HD-Mod`
the hotfix above instead of downloading the volumes again.

| File | What it is | Where |
|---|---|---|
| `RA2HD-1.1.1-macOS-arm64.zip` | the macOS program (Apple Silicon, not notarised) | this page |
| `RA2HD-1.1.1-Windows-x64.zip` | the Windows program | this page |
| `RA2HD-1.1.1-HD-Hotfix.zip` | the HD hotfix, only for HD art downloaded before 2026-12-21 | this page |
| `SHA256SUMS.txt` | checksums of the three files above | this page |
| `RA2HD-1.0.0-Mod.7z.001` to `.004` | the HD art (`.001` and `.004` updated 2026-12-21), shared by both systems; download all | [v1.0.0][v100]: [.001][m1] [.002][m2] [.003][m3] [.004][m4] |
| `RA2HD-1.0.0-Movies.7z.001` to `.003` | the HD movies (optional) | [v1.0.0][v100]: [.001][v1] [.002][v2] [.003][v3] |
| checksums of the volumes | | [v1.0.0's SHA256SUMS.txt][sums] |

A first install: unpack the program, `RA2HD-Mod` and `RA2HD-Movies` side by
side in one folder, then start: on Windows double-click
`RA2HD-Windows\RA2HD.cmd`; on macOS run
`xattr -dr com.apple.quarantine RA2HD.app` once, then open it. The first run
looks for the game folder and asks for it when it finds none. The README on
the repository's front page has every step.

### Upgrading from 1.1.0 or 1.0.0

- **macOS**: replace the old `RA2HD.app` with the new one and run
  `xattr -dr com.apple.quarantine RA2HD.app` once more.
- **Windows**: unpack the new zip over the old `RA2HD-Windows` folder (keep
  the `RA2HD-Play` folder in it), then double-click `RA2HD.cmd` once: it puts
  the new program into `RA2HD-Play`, and the desktop shortcut starts the new
  version from then on.
- Your settings carry over. Saves and replays from 1.1.0 keep working; saves
  from 1.0.0 may not load.
- LAN and online games need 1.1.1 on both sides: 1.1.1 does not play with
  1.1.0.

### What changed

- The Windows program no longer needs the Visual C++ runtime installed (it
  used to stop with "VCRUNTIME140.dll was not found" on a PC without it).
- A game ended with the trainer's Full Power, All Technology or Tech Boost
  still on now keeps a replay that plays to the end; such replays recorded by
  1.1.0 play too.
- With the 4x HD art (`HdArtDensity=4`), some buildings on snow and other
  theaters (the tank bunker and civilian houses, for example) are no longer
  drawn at double size and out of place.
- Turning the HD art on or off, in a match or in Options, updates the zoom at
  once, without resizing the window.
- With VSync off, coming back from a pause, a menu or another window no
  longer drops the game to the capped frame rate for a while.
- Windows close to 4:3 (1440x1050, for example) use the original 4:3
  skirmish pages, so the map preview is no longer squeezed into a strip.
- A mission started from the mission browser gets its initial autosave.
- On Windows, the HD movies are cropped to the area the decoder shows, so no
  noisy strip appears at the bottom.
- When the Windows package is moved or renamed, `RA2HD.cmd` reconnects the HD
  art and movies; the setup no longer stops on a Steam library on an
  unplugged drive or on folder names with brackets.
- The licence line in the loading page's lower left corner names the
  repository alone, without a long link to the exact version.
- Small fixes to Chinese texts and to the briefing's line wrapping.

Credits: the VERA20K engine (GPL-3.0); the HD art from Electron RA2 HD v0.5;
the HD movies shared publicly by KingsZNHONE. Not affiliated with EA or the
VERA20K developers; the HD art and movies are for personal, non-commercial
use by owners of the games.

[hotfix]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.1.1/RA2HD-1.1.1-HD-Hotfix.zip
[v100]: https://github.com/zhaoshuoxp/ra2-hd/releases/tag/v1.0.0
[m1]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.001
[m2]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.002
[m3]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.003
[m4]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.004
[v1]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Movies.7z.001
[v2]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Movies.7z.002
[v3]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Movies.7z.003
[sums]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/SHA256SUMS.txt
