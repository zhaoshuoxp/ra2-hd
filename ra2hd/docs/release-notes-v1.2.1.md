# RA2 HD 1.2.1

红色警戒 2 与尤里的复仇高清版，运行在 VERA20K 引擎的修改版上（VERA20K 0.5.4）。
Red Alert 2 and Yuri's Revenge in HD, in a changed version of the VERA20K
engine (VERA20K 0.5.4).

## 简体中文

**这个发布不包含任何 EA 的游戏文件。** 你需要自己正版的《红色警戒 2》和《尤里的复仇》
（EA App、Steam、Origin 或光盘版）。游戏原地读取你的安装，不会改动其中的文件。

### 下载

| 文件 | 内容 | 位置 |
|---|---|---|
| `RA2HD-1.2.1-macOS-arm64.zip` | macOS 程序（Apple Silicon，未公证） | 本页 |
| `RA2HD-1.2.1-Windows-x64.zip` | Windows 程序 | 本页 |
| `SHA256SUMS.txt` | 上面两个文件的校验值 | 本页 |
| `RA2HD-1.0.0-Mod.7z.001` ～ `.004` | 高清美术（`.001`、`.004` 于 2026-12-31 更新），两个系统共用，全部下载 | [v1.0.0][v100]：[.001][m1] [.002][m2] [.003][m3] [.004][m4] |
| `RA2HD-1.0.0-Movies.7z.001` ～ `.003` | 高清过场动画（可选） | [v1.0.0][v100]：[.001][v1] [.002][v2] [.003][v3] |
| 分卷的校验值 | | [v1.0.0 的 SHA256SUMS.txt][sums] |

第一次安装：把程序、`RA2HD-Mod` 和 `RA2HD-Movies` 解压到同一个文件夹里并列放好，然后启动：Windows 双击
`RA2HD-Windows\RA2HD.cmd`，macOS 先运行 `xattr -dr com.apple.quarantine RA2HD.app` 再打开。
第一次运行会查找游戏文件夹，找不到时让你选择。详细步骤见仓库首页的 README。

### 从 1.1.1、1.1.0 或 1.0.0 升级

- **macOS**：用新的 `RA2HD.app` 替换旧的，再运行一次 `xattr -dr com.apple.quarantine RA2HD.app`。
- **Windows**：把新的 zip 解压覆盖到原来的 `RA2HD-Windows` 文件夹（保留其中的 `RA2HD-Play`），
  然后双击一次 `RA2HD.cmd`，它会把新程序换进 `RA2HD-Play`；之后桌面快捷方式启动的就是新版本。
- **高清美术**：只有分卷 `.001` 和 `.004` 变了。还留着旧的 `.002`、`.003` 的话，只需重新下载这两个；否则四个都要下载。
  解压后用新的 `RA2HD-Mod` 换掉旧的。不更新也能玩，只是修改器窗口的开关会留在右上角，不在底栏；
  2026-12-21 之前下载的美术还缺光棱坦克和多功能步兵车的修复。
- 设置自动沿用，`RA2HD-Movies` 不用动。
- **存档**：1.1.1 的存档要先转换。在读取存档的页面选中它，点击“转换”，游戏会另存一份新的。更早版本的存档和旧版本的回放不保证能用。
- 局域网和在线对战需要双方都是 1.2.1。

### 这个版本的变化

引擎从 VERA20K 0.5.0 更新到 0.5.4。另外：

**画面**
- 载具在斜坡上、以及大量单位同屏时，保持高清，不再变回原版像素。
- 放大画面时，阴影、黑幕和迷雾的边缘，以及激光、电击等线条变得平滑。
- 16:10 到 16:9 等宽屏窗口的战役载入画面使用完整的高清宽屏页面。
- 可以在选项里关闭高清文字，改用原版字体。
- 主菜单的按钮从一开始就是高清的；32:9 超宽屏上，红色警戒 2 标志的顶部不再被裁掉。
- 在 macOS 27 上，地图预览图恢复正常。

**修改器**
- 和引擎自带的作弊面板合成一个工具，共用“选项 → 游戏选项 → 修改器”这一个开关。
- 底栏最右边的新图标打开和关闭修改器窗口（也可以按 Ctrl+Alt+C）。
- 使用修改器后，录像会在那一刻结束，和引擎自带的作弊一样。
- 建筑回血后，不再显示破损和着火的样子。
- 右键拖动地图时在修改器按钮上松开，鼠标不再卡住。

**其他**
- 在对局中切换语言，建造图标上的名字会一起变。
- 高清过场动画无法解码时，改放原版影片，画面不再停住。
- 新安装的 macOS 版默认关闭 Ares 规则，和 Windows 版一致。已有的设置不变。
- Windows 包带上了 DirectX 着色器编译器（`dxcompiler.dll`）；两个系统的包都补上了引擎的冰面地形文件。

致谢：VERA20K 引擎（GPL-3.0）；平滑阴影、黑幕和线条来自 jhaizhou-ops/ra2-hd（GPL-3.0）；高清美术来自
Electron RA2 HD v0.5；高清过场动画由 KingsZNHONE 公开分享。本项目与 EA 和 VERA20K 的开发者均无关联；
高清美术和影片仅供拥有正版游戏的玩家个人、非商业使用。

## English

**This release contains no EA game files.** You need your own copy of Red
Alert 2 and Yuri's Revenge (EA App, Steam, Origin or CD). The game reads your
installation in place and changes nothing in it.

### Downloads

| File | What it is | Where |
|---|---|---|
| `RA2HD-1.2.1-macOS-arm64.zip` | the macOS program (Apple Silicon, not notarised) | this page |
| `RA2HD-1.2.1-Windows-x64.zip` | the Windows program | this page |
| `SHA256SUMS.txt` | checksums of the two files above | this page |
| `RA2HD-1.0.0-Mod.7z.001` to `.004` | the HD art (`.001` and `.004` updated 2026-12-31), shared by both systems; download all | [v1.0.0][v100]: [.001][m1] [.002][m2] [.003][m3] [.004][m4] |
| `RA2HD-1.0.0-Movies.7z.001` to `.003` | the HD movies (optional) | [v1.0.0][v100]: [.001][v1] [.002][v2] [.003][v3] |
| checksums of the volumes | | [v1.0.0's SHA256SUMS.txt][sums] |

A first install: unpack the program, `RA2HD-Mod` and `RA2HD-Movies` side by
side in one folder, then start: on Windows double-click
`RA2HD-Windows\RA2HD.cmd`; on macOS run
`xattr -dr com.apple.quarantine RA2HD.app` once, then open it. The first run
looks for the game folder and asks for it when it finds none. The README on
the repository's front page has every step.

### Upgrading from 1.1.1, 1.1.0 or 1.0.0

- **macOS**: replace the old `RA2HD.app` with the new one and run
  `xattr -dr com.apple.quarantine RA2HD.app` once more.
- **Windows**: unpack the new zip over the old `RA2HD-Windows` folder (keep
  the `RA2HD-Play` folder in it), then double-click `RA2HD.cmd` once: it puts
  the new program into `RA2HD-Play`, and the desktop shortcut starts the new
  version from then on.
- **HD art**: only volumes `.001` and `.004` changed. If you still have the
  old `.002` and `.003`, download those two again, else all four. Unpack them
  and put the new `RA2HD-Mod` in the old one's place. The game also plays
  without the new art: the Cheat Panel's switch then stays in the top right
  corner instead of the bottom bar, and art downloaded before 2026-12-21
  lacks the Prism Tank and IFV fix.
- Your settings carry over, and `RA2HD-Movies` stays as it is.
- **Saves**: a save from 1.1.1 has to be converted once. Select it on the
  load page and choose "Convert"; the game saves a new copy. Older saves, and
  replays from any older version, may not work.
- LAN and online games need 1.2.1 on both sides.

### What changed

The engine moves from VERA20K 0.5.0 to 0.5.4. Besides that:

**Picture**
- Vehicles stay in HD on slopes and in large crowds instead of turning to
  their original pixels.
- Zoomed in, the edges of shadows, shroud and fog, and lines such as lasers
  and bolts, are smooth.
- Campaign loading screens in wide windows (16:10 and 16:9 among them) use
  the full wide page in HD.
- HD text can be turned off in Options, for the original font.
- The main menu's buttons are in HD from the start, and the Red Alert 2 logo
  is no longer cut at the top on a 32:9 screen.
- Map previews work again on macOS 27.

**Trainer**
- It is now one tool with the engine's own Cheat Panel, under one switch:
  Options, Game Options, Trainer.
- A new icon at the right end of the bottom bar opens and closes its window
  (Ctrl+Alt+C does too).
- Using the trainer ends the game's recording at that moment, as the engine's
  own cheats do.
- Healed buildings no longer keep their damaged, burning look.
- Ending a right-button map drag over a trainer button no longer holds the
  mouse.

**Other**
- Changing the language in a match changes the names on the build icons too.
- When an HD movie cannot be decoded, the original movie plays instead of the
  picture freezing.
- A new macOS install starts with Ares rules off, as on Windows. Settings you
  already have are not changed.
- The Windows package carries the DirectX Shader Compiler
  (`dxcompiler.dll`), and both packages the engine's ice terrain files.

Credits: the VERA20K engine (GPL-3.0); smooth shadows, shroud and lines from
jhaizhou-ops/ra2-hd (GPL-3.0); the HD art from Electron RA2 HD v0.5; the HD
movies shared publicly by KingsZNHONE. Not affiliated with EA or the VERA20K
developers; the HD art and movies are for personal, non-commercial use by
owners of the games.

[v100]: [.001][m1] [.002][m2] [.003][m3] [.004][m4] |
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

[v100]: https://github.com/zhaoshuoxp/ra2-hd/releases/tag/v1.0.0
[m1]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.001
[m2]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.002
[m3]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.003
[m4]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Mod.7z.004
[v1]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Movies.7z.001
[v2]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Movies.7z.002
[v3]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/RA2HD-1.0.0-Movies.7z.003
[sums]: https://github.com/zhaoshuoxp/ra2-hd/releases/download/v1.0.0/SHA256SUMS.txt
