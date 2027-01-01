# RA2 HD 1.0.0

> **2026-12-31 更新 / Updated:** 高清美术分卷 `RA2HD-1.0.0-Mod.7z.001` 和 `.004` 再次替换（`.002`、`.003` 不变），
> 加入 [1.2.1](https://github.com/zhaoshuoxp/ra2-hd/releases/tag/v1.2.1) 底栏修改器开关的图标，也包含 2026-12-21 的修复。
> `.001` 和 `.004` 要一起用新的，不能一新一旧。程序请用 1.2.1。
>
> HD art volumes `.001` and `.004` were replaced again (`.002` and `.003` are the
> same files): they add the icon of 1.2.1's Cheat Panel switch on the bottom bar,
> and include the fix of 2026-12-21. Use the new `.001` and `.004` together, never
> one new and one old. For the program, take 1.2.1.
>
> **2026-12-21 更新 / Updated:** 高清美术分卷 `RA2HD-1.0.0-Mod.7z.001` 和 `.004` 已替换（`.002`、`.003` 不变）：光棱坦克开火蓄力时、
> 多功能步兵车载员后不再变回原版像素。`.001` 和 `.004` 要一起用新的，不能一新一旧。已经装好的不用重下，
> 用 [v1.1.1 的高清补丁](https://github.com/zhaoshuoxp/ra2-hd/releases/tag/v1.1.1)替换一个文件即可。
> 程序和过场动画分卷不变。
>
> HD art volumes `.001` and `.004` were replaced (`.002` and `.003` are the same files): the Prism Tank keeps its HD picture while it fires and
> recharges, and so does the IFV with a passenger. Use the new `.001` and `.004`
> together, never one new and one old. If the HD art is already installed, v1.1.1's hotfix replaces one file instead.
> The programs and the movie volumes are unchanged.
>
> **2026-12-11 更新 / Updated:** 程序和高清美术分卷已替换为修复版，过场动画分卷不变。
> 修复：战役胜负后等雷达影片和语音播完再退出；尤里的复仇盟军第 1 关时光传送等语音播完；
> 作弊菜单不再被建筑遮挡；营火不再跳动；防空履带车、盖特林坦克炮塔、攻城/夜鹰直升机（旋翼转动）、
> RA2 模式的心灵探测器、克隆缸和城市地标改用高清图；盖特林坦克、狂风坦克和吉普的高清涂装改回原版颜色；
> 海豹部队有了高清图；高清美术打包成少量归档；启动画面的源代码地址缩短。
>
> The programs and the HD art volumes were replaced with fixed ones; the movie volumes are
> unchanged. Fixes: a campaign mission's result waits for its radar movie and voice lines;
> YR Allied 1's time shift waits for its line; the trainer pop-up is no longer hidden behind
> buildings; the campfire no longer jitters; the Flak Track, the Gattling Tank's turret, the
> Siege Chopper and Nighthawk (with turning rotors) and RA2 mode's Psychic Sensor, Cloning
> Vats and city landmarks use HD pictures; the Gattling Tank, Lasher and Jeep pictures take
> the original colours; the Navy SEAL has an HD picture; the HD art comes in a few archives;
> the splash's source line is shorter.

红色警戒 2 与尤里的复仇高清版，运行在 VERA20K 引擎的修改版上（VERA20K 0.4.7）。
Red Alert 2 and Yuri's Revenge in HD, in a changed version of the VERA20K
engine (VERA20K 0.4.7).

## 简体中文

**这个发布不包含任何 EA 的游戏文件。** 你需要自己正版的《红色警戒 2》和《尤里的复仇》
（EA App、Steam、Origin 或光盘版）。游戏原地读取你的安装，不会改动其中的文件。

下载：

| 文件 | 内容 |
|---|---|
| `RA2HD-1.0.0-macOS-arm64.zip` | macOS 程序（Apple Silicon，未公证） |
| `RA2HD-1.0.0-Windows-x64.zip` | Windows 程序 |
| `RA2HD-1.0.0-Mod.7z.001` ～ `.004` | 高清美术，两个系统共用，全部下载 |
| `RA2HD-1.0.0-Movies.7z.001` ～ `.003` | 高清过场动画（可选） |
| `SHA256SUMS.txt` | 校验值 |

把程序、`RA2HD-Mod` 和 `RA2HD-Movies` 解压到同一个文件夹里并列放好，然后启动：Windows 双击
`RA2HD-Windows\RA2HD.cmd`，macOS 先运行 `xattr -dr com.apple.quarantine RA2HD.app` 再打开。
第一次运行会查找游戏文件夹，找不到时让你选择。详细步骤见仓库首页的 README。

这个版本包括：高清单位、建筑、地形和界面美术（2 倍与 4 倍）；宽屏菜单；简体中文、繁体中文和英文界面，
影片与雷达通讯字幕始终跟随所选语言；战役选关；可选的高清过场动画。

致谢：VERA20K 引擎（GPL-3.0）；高清美术来自 Electron RA2 HD v0.5；高清过场动画由 KingsZNHONE
公开分享。本项目与 EA 和 VERA20K 的开发者均无关联；高清美术和影片仅供拥有正版游戏的玩家个人、非商业使用。

## English

**This release contains no EA game files.** You need your own copy of Red
Alert 2 and Yuri's Revenge (EA App, Steam, Origin or CD). The game reads your
installation in place and changes nothing in it.

Downloads:

| File | What it is |
|---|---|
| `RA2HD-1.0.0-macOS-arm64.zip` | the macOS program (Apple Silicon, not notarised) |
| `RA2HD-1.0.0-Windows-x64.zip` | the Windows program |
| `RA2HD-1.0.0-Mod.7z.001` to `.004` | the HD art, shared by both systems; download all |
| `RA2HD-1.0.0-Movies.7z.001` to `.003` | the HD movies (optional) |
| `SHA256SUMS.txt` | checksums |

Unpack the program, `RA2HD-Mod` and `RA2HD-Movies` side by side in one folder,
then start: on Windows double-click `RA2HD-Windows\RA2HD.cmd`; on macOS run
`xattr -dr com.apple.quarantine RA2HD.app` once, then open it. The first run
looks for the game folder and asks for it when it finds none. The README on
the repository's front page has every step.

This version has: HD units, buildings, terrain and interface art (2x and 4x);
widescreen menus; Simplified Chinese, Traditional Chinese and English, with
movie and radar subtitles always in the chosen language; the campaign mission
browser; the optional HD movies.

Credits: the VERA20K engine (GPL-3.0); the HD art from Electron RA2 HD v0.5;
the HD movies shared publicly by KingsZNHONE. Not affiliated with EA or the
VERA20K developers; the HD art and movies are for personal, non-commercial
use by owners of the games.
