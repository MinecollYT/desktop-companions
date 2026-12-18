<p align="center"><img src="docs/icons/icon.png" width="96" alt="Desktop Companions 标志：一只趴在显示器上的橙色像素猫"></p>

<h1 align="center">Desktop Companions</h1>

<p align="center"><b>生活在任务栏和窗口上边缘的 Windows 像素小动物。</b><br>
用 Rust 编写。两个小小的 exe，无需运行时，无需账号，无需任何设置。</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2011%20x64-e8833a" alt="Windows 11 x64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Desktop%20Companions%20License%201.0-e8833a" alt="许可证：Desktop Companions License 1.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <b>简体中文</b> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a></p>

<p align="center"><img src="docs/screenshots/hero.png" alt="纯色背景上的八只戴配饰的像素动物：戴礼帽的鸭子、戴派对帽和眼镜的企鹅、戴王冠的青蛙、戴墨镜的猫、Claude 和戴鸭舌帽的螃蟹走在任务栏上，戴光环的外星人和戴巫师帽的史莱姆站在一个深色窗口上"></p>

<div align="center">

### 下载

**[最新版本中的 DesktopCompanions-Setup.exe](https://github.com/MinecollYT/desktop-companions/releases/latest)** · Windows 11 x64 · 按用户安装，无需管理员权限

</div>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2.5 MB</h3>专用内存<br><sub>一个伙伴四处走动</sub></td>
    <td align="center" width="25%"><h3>~0.5 %</h3>单个 CPU 核心<br><sub>一个伙伴行走时，50 个为 3.7 %</sub></td>
    <td align="center" width="25%"><h3>1</h3>个线程<br><sub>动物进程中没有 GPU，没有界面框架</sub></td>
    <td align="center" width="25%"><h3>0</h3>账号或追踪<br><sub>配置和存档都留在你的电脑上</sub></td>
  </tr>
</table>

## 为什么选择 Desktop Companions

- **它们使用你现有的桌面。** 动物们在任务栏和打开窗口的上边缘行走，爬上窗口两侧，挂在天花板上，
  你把窗口移走时它们会掉下来。
- **它们保持小巧。** 一个伙伴行走时大约需要 2.5 MB 专用内存和单个核心的百分之零点五。
  没有东西在动时，就不会绘制任何内容。数据见[性能](#性能)。
- **它们不会看你打字。** 对打字做出反应时，只会向 Windows 查询最后一次输入的时间。
  没有键盘钩子。参见[隐私](#隐私)。
- **一切都可以关闭。** 每种行为在设置中都有各自的开关，从脚印到偷光标。

## 功能

<p align="center"><img src="docs/animations/walk.gif" alt="动画：鸭子、猫、螃蟹、青蛙、企鹅、史莱姆、外星人和 Claude 在深色条上从左向右走"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/window-edge.png" alt="戴光环的外星人和戴巫师帽的史莱姆站在深色窗口的上边缘，身后是脚印和黏液痕迹"><br><b>窗口边缘</b><br>每个可见的窗口上边缘都是地面。窗口被遮住的部分不算。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/accessories.png" alt="任务栏上，戴墨镜和围巾的猫、戴蓝色鸭舌帽的螃蟹和戴像素墨镜的 Claude，螃蟹和 Claude 头上有小爱心"><br><b>配饰</b><br>16 种帽子、眼镜等。每件都适合所有动物，并有各自的正面、侧面和背面视图。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/footprints.png" alt="鸭子在任务栏上向左走，戴派对帽的企鹅站在一个红球旁边，它们身后沿着边缘留着灰色脚印"><br><b>脚印</b><br>每种动物都会留下自己的脚印和粒子。几秒后就会消失。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/context-menu.png" alt="伙伴的右键菜单：抚摸、喂食、配饰、开始专注模式、取消静音、移除这个伙伴、设置、退出"><br><b>右键菜单</b><br>抚摸、喂食、打扮或移除单个伙伴。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-pets.png" alt="复古 8 位风格的设置窗口，宠物标签页：八张动物卡片，每种动物的数量为 1 到 5"><br><b>挑选你的小队</b><br>选择动物以及每种的数量。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-wardrobe.png" alt="设置，鸭子的衣橱标签页：16 件配饰，边框颜色表示稀有度，礼帽和领结标为已佩戴，单片眼镜、背包和彩虹光环已锁定"><br><b>衣橱</b><br>为每个伙伴单独打扮。边框颜色表示稀有度，锁定的物品来自礼物。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-behavior.png" alt="设置，行为标签页：移动、情绪、鼠标和混乱的开关"><br><b>行为</b><br>每种行为一个开关：移动、情绪、鼠标和混乱。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/animals.png" alt="八只动物排成一排的正面视图，一次不戴配饰，一次戴礼帽和眼镜"><br><b>九种动物</b><br>外星人、鸭子、螃蟹、Claude、猫、Garfield、青蛙、企鹅和史莱姆，为本项目绘制的 32x32 像素画。</td>
  </tr>
</table>

## 全部功能

**动物**

- 九种动物：外星人、鸭子、螃蟹、Claude、猫、Garfield（以真实橘猫为原型的圆滚滚虎斑猫）、青蛙、企鹅和史莱姆。原创 32x32 像素画，
  按整数倍缩放以保持像素清晰。每种有 17 个动画，含正面、侧面和背面视图。
- 颜色变体：每种动物 6 种（猫 7 种，Garfield只有一种固定外观），每个新伙伴随机获得一种，可在衣橱中为每个伙伴单独更改。另外每个伙伴的色调都略有不同（可关闭）。
- 最多同时 100 个伙伴，可任意混搭。它们会互相注意到并聚在一起。
- 大小可在设置中更改。

**移动**（每项都可关闭）

- 在任务栏和窗口上边缘行走，在那里坐着和睡觉。
- 爬窗口边缘和屏幕边缘，在天花板上行走。
- 重力：伙伴所在的窗口被移动、最小化或关闭时，以及被你扔出去后，它会掉下来。
- 支持多显示器，包括混合 DPI、负坐标以及显示器的插拔。
- 全屏游戏或视频播放时会隐藏。
- 跳上够得着的窗口上沿。猫、青蛙和外星人跳得最好，加菲很少跳，鸭子和企鹅只能扑腾到低处的边缘。
  史莱姆能爬上每个屏幕边缘并倒挂着穿过天花板；猫和螃蟹会爬窗口侧边，鸭子和企鹅从不攀爬。

**行为**（每项都可关闭）

- 你打字时会做出反应，你离开时会睡着。
- 自己找事做：玩耍、玩玩具，或背对着你坐在边缘上看屏幕。
- 追逐鼠标光标。
- 你拿走它的玩具时会生闷气。
- 性格：每种动物都有自己的脾气。猫爱偷光标、爱睡觉，加菲睡得最多、吃得最多，鸭子跟在别人后面，
  企鹅爱依偎，Claude 爱看书且从不偷光标，史莱姆会长时间贴在墙上。关闭后所有动物行为相同。
- 不只在你离开时，平时也会打个盹。猫最常打盹，加菲最多。点击即可叫醒。
- 各自的专属动作：猫会舔毛、踩奶，把装饰从窗口边缘拍下去；加菲会躺进纸箱、翻身露肚皮；鸭子排队走、
  在水坑里扑水；企鹅用肚皮滑行；青蛙跳着走并用舌头抓苍蝇；螃蟹把自己埋进沙里、搬着贝壳走；
  外星人会传送并用牵引光束拉走便签；Claude 会思考；史莱姆从天花板滴落并吃掉便签。

**鼠标**（每项都可关闭）

- 点击伙伴即可抚摸。只是把鼠标移到它上面不会有任何反应。
- 从右键菜单喂食（食物在商店购买）。
- 拿起并扔出去。
- 点得太频繁它会烦躁（2 秒内点 3 次），然后会咬人（2 秒内点 5 次，可调）。
  它还可能偷走你的光标一小会儿。
- 每个伙伴都有右键菜单。

**混乱**（每项都可关闭）

- 会消失的脚印和粒子，每种动物各不相同。
- 把你所选文件夹里的图片带到桌面上。
- 带来写着短句的便利贴；你也可以自己写。
- 稍微拖动其他窗口。默认关闭。
- Claude 会搬来无害的假错误提示，采用自己的像素风格。点击即可关闭。

**收集**

- 按计时器发放礼物（默认每 60 分钟），有六种稀有度，从普通到异域。
- 重复的物品会变成金币。金币可在商店购买食物、玩具和装饰。一切都保存在本地，不能交易。
- 16 件配饰，以及食物、玩具和装饰，例如雪景球、植物和熔岩灯，伙伴们会拿来玩。
- 15 个本地成就。

**声音与专注**

- 每种动物有自己的声音，可调音量和静音。
- 带计时器的专注模式：伙伴们安静地坐着，不恶作剧，不发声，不追光标。
- 闹钟和重复提醒。

**控制**

- 带菜单的托盘图标，随 Windows 启动（可选），按住 Esc 退出。
- 德语和英语，可切换，所有文本都在文件中。
- Mod：自己的动物、配饰、物品、成就和文本。参见 [Mods](#mods)。
- 带签名的自动更新（可关闭）。参见 [隐私](#隐私)。

## 操作

| 操作 | 效果 |
|---|---|
| 左键点击伙伴 | 抚摸它。连续快速点击会惹恼它。 |
| 拖动伙伴 | 拿起它。在移动中松开可把它扔出去。 |
| 右键点击伙伴 | 菜单：抚摸、喂食、配饰、专注模式、静音、移除这个伙伴、设置、退出 |
| 右键点击托盘图标 | 菜单：添加伙伴、移除伙伴、暂停、专注模式、静音、设置、退出 |
| 双击托盘图标 | 打开设置 |
| 按住 Esc（默认 2 秒） | 退出。时间可以更改，设为 0 即关闭。 |

## 设置

`companions-settings.exe` 从托盘菜单打开。它是独立进程，所以只在窗口打开期间占用内存。
每次更改都会立即保存，伙伴们无需重启即可生效。

| 标签页 | 内容 |
|---|---|
| 宠物 | 动物及每种的数量、大小、每个伙伴的轻微色差 |
| 衣橱 | 每个伙伴的颜色和配饰、食物、玩具和装饰商店 |
| 行为 | 移动、情绪、鼠标和混乱的开关、图片文件夹、自定义便利贴文本 |
| 专注 | 专注计时器、闹钟、提醒 |
| 声音 | 动物声音、音量 |
| 系统 | 随 Windows 启动、全屏时隐藏、所有显示器、Esc 时间、mod 文件夹 |
| 成就 | 进度 |

所有文件都在 `%APPDATA%\DesktopCompanions` 中：

| 文件 | 内容 |
|---|---|
| `config.toml` | 设置 |
| `save.toml` | 金币、物品、成就、统计 |
| `mods\` | Mod |
| `memes\` | 默认图片文件夹 |

设置环境变量 `DESKTOP_COMPANIONS_DIR` 可使用其他文件夹，例如用于便携式设置。

## Mods

允许使用 mod。它们从 mod 文件夹加载，不会改动程序本身。

一个 mod 就是 `%APPDATA%\DesktopCompanions\mods\` 中带有 `mod.toml` 的文件夹。格式与
[crates/core/builtin/builtin.toml](crates/core/builtin/builtin.toml) 中的内置定义相同：

- `[[animal]]`：一张精灵图（PNG，32x32 帧，每个动画一行），以及配饰、声音和脚印的锚点。
- `[[animal.variant]]`：动物的颜色变体，用于精灵图、脚印和粒子的源颜色到目标颜色的对照表。名称以 `variant.<animal>.<id>` 写入 `lang/*.toml`。
- `[[item]]`：配饰（槽位为头部、眼睛、脖子或身体）、食物、玩具和装饰，带稀有度和价格。
- `[[achievement]]`：一项统计和一个阈值。
- `[animal.traits]`：动物的性格与能力（权重、打盹时长、跳跃高度、攀爬、专属动作）。超出范围的值会被限制。
- `lang/en.toml` 和 `lang/de.toml`：名称和文本。`notes = [ ... ]` 列表可添加你自己的便利贴。
  行为标签页中的“文本”按钮会为你创建该文件。

与内置项 ID 相同的条目会替换内置项。mod 中的路径相对于 mod 文件夹。损坏的 mod 文件会被跳过，
其余部分照常加载。

## 隐私

Desktop Companions 没有账号、没有遥测、没有广告。配置、存档和 mod 都保存在你电脑上的应用文件夹中。

**检查更新：** 应用会询问 GitHub 是否有更新的版本。这是它唯一的网络连接。

- **何时：** 启动 60 秒后，之后每 24 小时一次。
- **连接到：** 检查时连接 `api.github.com`。安装更新时，下载还会来自 `github.com` 和 GitHub 的下载服务器（`*.githubusercontent.com`）。
- **发送内容：** 只有 User-Agent `desktop-companions/<版本>`。不发送用户数据、ID、设置或遥测。和任何网页请求一样，GitHub 能看到你的 IP 地址，参见 [GitHub 隐私声明](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement)。
- **签名：** 每个更新都用 ed25519 签名，并在安装前验证签名、SHA-256，以及版本是否高于已安装版本。
- **关闭：** Settings > System > Updates > 关闭 "Check for updates"。之后应用不会自行建立任何网络连接；只有你点击 "Check now" 按钮时才会询问 GitHub。
- **日志：** 最后一次结果保存在本地的 `%LOCALAPPDATA%\DesktopCompanions\update.log`。

程序读取和执行的内容，已对照代码核实：

- **打字：** 只用 `GetLastInputInfo`，它返回最后一次键盘或鼠标输入的时间，而不是按了哪个键。
  没有键盘钩子，也不记录任何内容。
- **Esc 退出：** `GetAsyncKeyState` 只查询 Esc 键。
- **鼠标：** 读取光标位置用于抚摸、拖动和追逐。偷光标时用 `SetCursorPos` 移动它。
- **窗口：** 读取可见窗口的位置和大小，以便知道伙伴可以站在哪里。不读取窗口标题。
  只有“拖动窗口”会移动其他窗口，而它默认是关闭的。
- **图片：** 只从你选择的文件夹（或 `memes` 文件夹）读取。
- **随 Windows 启动：** 仅在你开启时才会在 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  下写入一个值，关闭时会将其删除。

## 性能

Release 构建，Windows 11，2560x1440，每次运行 60 秒，声音静音：

| | |
|---|---|
| 1 个伙伴行走 | **2.5 MB** 专用内存，单核 **0.49 %**，1 个线程 |
| 1 个伙伴静止 | **2.4 MB**，**0.26 %** |
| 10 个伙伴 | **6.7 MB**，**2.66 %** |
| 50 个伙伴 | **8.8 MB**，**3.70 %** |
| 100 个伙伴 | **10.8 MB**，**8.65 %** |
| 设置窗口 | 打开时约 54 MB，关闭后 **0**（独立进程） |
| `companions.exe` | **2.2 MB**，内嵌精灵图和声音 |

做法：动物是在 CPU 上绘制的 Win32 分层窗口，没有 GPU 上下文，也没有界面框架。
没有变化时不会重绘，窗口变化通过事件钩子而不是轮询获得，一帧内的所有窗口移动会一次性批量发出，
静止的伙伴只在下一个动画帧时更新。

所有数据以及测量方法：[docs/benchmarks.md](docs/benchmarks.md)（英文）。

## 安装

需要 Windows 11 x64。Windows 10 x64 应该可以运行，但未经测试。

从 [Releases](https://github.com/MinecollYT/desktop-companions/releases) 页面下载 `DesktopCompanions-Setup-<version>.exe` 并运行。它按用户安装到
`%LOCALAPPDATA%\Programs\Desktop Companions`，无需管理员权限（文件夹可以更改）。选项：随 Windows
启动、桌面快捷方式。更新会自动安装（参见[隐私](#隐私)）。

卸载：Windows 设置 > 应用 > 已安装的应用 > Desktop Companions > 卸载。除非你确认删除，否则设置和存档会保留。

安装程序还没有 Authenticode 签名，所以首次下载时 SmartScreen 会发出警告。请改为按
[docs/releasing.md](docs/releasing.md#verifying-a-download-yourself) 中的说明检查版本签名。

## 状态和已知限制

- 仅支持 Windows。
- 脚印消失时间、行走速度或礼物权重等数值只能在 `config.toml` 中修改，设置窗口里没有。

## 从源码构建

你需要 Windows、稳定版 Rust 工具链，以及带 Windows SDK 的 MSVC Build Tools。
为自己使用而构建是可以的。转交构建产物或修改后的版本是不允许的（参见[许可证](#许可证)）。

```
cargo build --release
cargo test
```

exe 文件位于 `target\release\`。设置 `DESKTOP_COMPANIONS_PROF=1` 后，程序会把各阶段的耗时数据写入
应用文件夹中的 `prof.log`。

## 致谢

基于 [GPUI](https://www.gpui.rs/)（设置窗口）、[windows-rs](https://github.com/microsoft/windows-rs)、
[png](https://github.com/image-rs/image-png)、[image](https://github.com/image-rs/image)、
[serde](https://serde.rs/) 和 [toml](https://github.com/toml-rs/toml) 构建。

- 字体：[Pixelify Sans](https://github.com/eifetx/Pixelify-Sans) 和
  [Silkscreen](https://github.com/googlefonts/silkscreen)，SIL Open Font License 1.1
  （[crates/settings/assets/fonts](crates/settings/assets/fonts)）。
- 声音：来自 [Kenney](https://kenney.nl/) 和 [Freesound](https://freesound.org/) 的 CC0 采样，
  所有来源都列在 [assets/sounds/CREDITS.md](assets/sounds/CREDITS.md) 中。
- 动物、配饰和物品：为本项目绘制。

## 许可证

[Desktop Companions License 1.0](LICENSE)，基于 PolyForm Strict License 1.0.0，但不是 PolyForm 许可证。
以 [LICENSE](LICENSE) 中的英文文本为准；这里只是摘要：

- **允许：** 用于任何目的，包括工作和公司内使用。加载你自己的 mod。
- **不允许：** 出售或要求任何回报，包括捆绑销售或设置付费墙。修改或在其基础上创作新作品。
  以任何形式转交，包括免费或在公司内部。所有人都从这个 GitHub 页面下载；分享链接是可以的。

字体保留其 SIL Open Font License 1.1，声音保留其 CC0 许可。

## AI 免责声明

Desktop Companions 由 Claude 制作，但由普通人类测试 :)
