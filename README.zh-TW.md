<p align="center"><img src="docs/icons/icon.png" width="96" alt="Desktop Companions 標誌：一隻趴在螢幕上的橘色像素貓"></p>

<h1 align="center">Desktop Companions</h1>

<p align="center"><b>生活在工作列和視窗上緣的 Windows 像素小動物。</b><br>
以 Rust 撰寫。兩個小小的 exe，不需要執行階段，不需要帳號，不用任何設定。</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2011%20x64-e8833a" alt="Windows 11 x64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Desktop%20Companions%20License%201.0-e8833a" alt="授權：Desktop Companions License 1.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.zh-CN.md">简体中文</a> · <b>繁體中文</b> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a></p>

<p align="center"><img src="docs/screenshots/hero.png" alt="純色背景上的八隻戴配件的像素動物：戴高帽的鴨子、戴派對帽和眼鏡的企鵝、戴王冠的青蛙、戴太陽眼鏡的貓、Claude 和戴鴨舌帽的螃蟹走在工作列上，戴光環的外星人和戴巫師帽的史萊姆站在一個深色視窗上"></p>

<div align="center">

### 下載

**[最新版本中的 DesktopCompanions-Setup.exe](https://github.com/MinecollYT/desktop-companions/releases/latest)** · Windows 11 x64 · 依使用者安裝，不需要系統管理員權限

</div>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2.5 MB</h3>私有記憶體<br><sub>一個夥伴四處走動</sub></td>
    <td align="center" width="25%"><h3>~0.5 %</h3>單一 CPU 核心<br><sub>一個夥伴行走時，50 個為 3.7 %</sub></td>
    <td align="center" width="25%"><h3>1</h3>個執行緒<br><sub>動物程序中沒有 GPU，沒有介面框架</sub></td>
    <td align="center" width="25%"><h3>0</h3>帳號或追蹤<br><sub>設定和存檔都留在你的電腦上</sub></td>
  </tr>
</table>

## 為什麼選擇 Desktop Companions

- **它們使用你現有的桌面。** 動物們在工作列和開啟視窗的上緣行走，爬上視窗兩側，掛在天花板上，
  你把視窗移開時它們會掉下來。
- **它們維持小巧。** 一個夥伴行走時大約需要 2.5 MB 私有記憶體和單一核心的百分之零點五。
  沒有東西在動時，就不會繪製任何內容。數據見[效能](#效能)。
- **它們不會看你打字。** 對打字做出反應時，只會向 Windows 查詢最後一次輸入的時間。
  沒有鍵盤攔截（hook）。請參閱[隱私權](#隱私權)。
- **一切都可以關閉。** 每種行為在設定中都有各自的開關，從腳印到偷游標。

## 功能

<p align="center"><img src="docs/animations/walk.gif" alt="動畫：鴨子、貓、螃蟹、青蛙、企鵝、史萊姆、外星人和 Claude 在深色長條上由左向右走"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/window-edge.png" alt="戴光環的外星人和戴巫師帽的史萊姆站在深色視窗的上緣，身後是腳印和黏液痕跡"><br><b>視窗邊緣</b><br>每個可見的視窗上緣都是地面。視窗被遮住的部分不算。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/accessories.png" alt="工作列上，戴太陽眼鏡和圍巾的貓、戴藍色鴨舌帽的螃蟹和戴像素墨鏡的 Claude，螃蟹和 Claude 頭上有小愛心"><br><b>配件</b><br>16 種帽子、眼鏡等。每件都適合所有動物，並有各自的正面、側面和背面視圖。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/footprints.png" alt="鴨子在工作列上向左走，戴派對帽的企鵝站在一顆紅球旁邊，它們身後沿著邊緣留著灰色腳印"><br><b>腳印</b><br>每種動物都會留下自己的腳印和粒子。幾秒後就會消失。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/context-menu.png" alt="夥伴的右鍵選單：撫摸、餵食、配件、開始專注模式、取消靜音、移除這個夥伴、設定、結束"><br><b>右鍵選單</b><br>撫摸、餵食、打扮或移除單一夥伴。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-pets.png" alt="復古 8 位元風格的設定視窗，寵物分頁：八張動物卡片，每種動物的數量為 1 到 5"><br><b>挑選你的小隊</b><br>選擇動物以及每種的數量。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-wardrobe.png" alt="設定，鴨子的衣櫃分頁：16 件配件，邊框顏色代表稀有度，高帽和領結標為已穿戴，單片眼鏡、背包和彩虹光環已鎖定"><br><b>衣櫃</b><br>為每個夥伴單獨打扮。邊框顏色代表稀有度，鎖定的物品來自禮物。</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-behavior.png" alt="設定，行為分頁：移動、情緒、滑鼠和混亂的開關"><br><b>行為</b><br>每種行為一個開關：移動、情緒、滑鼠和混亂。</td>
    <td width="50%" valign="top"><img src="docs/screenshots/animals.png" alt="八隻動物排成一排的正面視圖，一次不戴配件，一次戴高帽和眼鏡"><br><b>九種動物</b><br>外星人、鴨子、螃蟹、Claude、貓、Garfield、青蛙、企鵝和史萊姆，為本專案繪製的 32x32 像素畫。</td>
  </tr>
</table>

## 所有功能

**動物**

- 九種動物：外星人、鴨子、螃蟹、Claude、貓、Garfield（以真實橘貓為原型的圓滾滾虎斑貓）、青蛙、企鵝和史萊姆。原創 32x32 像素畫，
  以整數倍縮放以保持像素清晰。每種有 17 個動畫，含正面、側面和背面視圖。
- 顏色變體：每種動物 6 種（貓 7 種，Garfield只有一種固定外觀），每個新夥伴隨機獲得一種，可在衣櫃中為每個夥伴單獨更改。另外每個夥伴的色調都略有不同（可關閉）。
- 最多同時 100 個夥伴，可任意混搭。它們會互相注意到並聚在一起。
- 大小可在設定中變更。

**移動**（每項都可關閉）

- 在工作列和視窗上緣行走，在那裡坐著和睡覺。
- 爬視窗邊緣和螢幕邊緣，在天花板上行走。
- 重力：夥伴所在的視窗被移動、最小化或關閉時，以及被你丟出去後，它會掉下來。
- 支援多螢幕，包括混合 DPI、負座標以及螢幕的插拔。
- 全螢幕遊戲或影片播放時會隱藏。
- 跳上搆得到的視窗上緣。貓、青蛙和外星人跳得最好，加菲很少跳，鴨子和企鵝只能撲騰到低處的邊緣。
  史萊姆能爬上每個螢幕邊緣並倒掛著穿過天花板；貓和螃蟹會爬視窗側邊，鴨子和企鵝從不攀爬。

**行為**（每項都可關閉）

- 你打字時會有反應，你離開時會睡著。
- 自己找事做：玩耍、玩玩具，或背對著你坐在邊緣上看螢幕。
- 追逐滑鼠游標。
- 你拿走它的玩具時會鬧彆扭。
- 個性：每種動物都有自己的脾氣。貓愛偷游標、愛睡覺，加菲睡得最多、吃得最多，鴨子跟在別人後面，
  企鵝愛依偎，Claude 愛看書且從不偷游標，史萊姆會長時間黏在牆上。關閉後所有動物行為相同。
- 不只在你離開時，平時也會打個盹。貓最常打盹，加菲最多。點一下即可叫醒。
- 各自的專屬動作：貓會舔毛、踩踩，把裝飾從視窗邊緣撥下去；加菲會躺進紙箱、翻身露肚子；鴨子排隊走、
  在水坑裡潑水；企鵝用肚子滑行；青蛙跳著走並用舌頭抓蒼蠅；螃蟹把自己埋進沙裡、搬著貝殼走；
  外星人會傳送並用牽引光束拉走便條；Claude 會思考；史萊姆從天花板滴落並吃掉便條。

**滑鼠**（每項都可關閉）

- 點一下夥伴即可撫摸。只是把滑鼠移到它上面不會有任何反應。
- 從右鍵選單餵食（食物在商店購買）。
- 拿起並丟出去。
- 點得太頻繁它會煩躁（2 秒內點 3 次），然後會咬人（2 秒內點 5 次，可調整）。
  它還可能偷走你的游標一小會兒。
- 每個夥伴都有右鍵選單。

**混亂**（每項都可關閉）

- 會消失的腳印和粒子，每種動物各不相同。
- 把你所選資料夾裡的圖片帶到桌面上。
- 帶來寫著短句的便利貼；你也可以自己寫。
- 稍微拖動其他視窗。預設關閉。
- Claude 會搬來無害的假錯誤訊息，採用自己的像素風格。點一下即可關閉。

**收集**

- 依計時器發放禮物（預設每 60 分鐘），有六種稀有度，從普通到異域。
- 重複的物品會變成金幣。金幣可在商店購買食物、玩具和裝飾。一切都儲存在本機，無法交易。
- 16 件配件，以及食物、玩具和裝飾，例如雪花球、植物和熔岩燈，夥伴們會拿來玩。
- 15 個本機成就。

**聲音與專注**

- 每種動物有自己的聲音，可調音量和靜音。
- 附計時器的專注模式：夥伴們安靜地坐著，不惡作劇，不發聲，不追游標。
- 鬧鐘和重複提醒。

**控制**

- 附選單的系統匣圖示，隨 Windows 啟動（可選），按住 Esc 結束。
- 德文和英文，可切換，所有文字都在檔案中。
- Mod：自己的動物、配件、物品、成就和文字。請參閱 [Mods](#mods)。
- 有簽章的自動更新（可關閉）。請參閱 [隱私權](#隱私權)。

## 操作

| 動作 | 效果 |
|---|---|
| 左鍵點一下夥伴 | 撫摸它。連續快速點擊會惹惱它。 |
| 拖曳夥伴 | 拿起它。在移動中放開可把它丟出去。 |
| 右鍵點一下夥伴 | 選單：撫摸、餵食、配件、專注模式、靜音、移除這個夥伴、設定、結束 |
| 右鍵點一下系統匣圖示 | 選單：新增夥伴、移除夥伴、暫停、專注模式、靜音、設定、結束 |
| 按兩下系統匣圖示 | 開啟設定 |
| 按住 Esc（預設 2 秒） | 結束。時間可以變更，設為 0 即關閉。 |

## 設定

`companions-settings.exe` 從系統匣選單開啟。它是獨立程序，所以只在視窗開啟期間佔用記憶體。
每次變更都會立即儲存，夥伴們不需重新啟動即可生效。

| 分頁 | 內容 |
|---|---|
| 寵物 | 動物及每種的數量、大小、每個夥伴的輕微色差 |
| 衣櫃 | 每個夥伴的顏色和配件、食物、玩具和裝飾商店 |
| 行為 | 移動、情緒、滑鼠和混亂的開關、圖片資料夾、自訂便利貼文字 |
| 專注 | 專注計時器、鬧鐘、提醒 |
| 聲音 | 動物聲音、音量 |
| 系統 | 隨 Windows 啟動、全螢幕時隱藏、所有螢幕、Esc 時間、mod 資料夾 |
| 成就 | 進度 |

所有檔案都在 `%APPDATA%\DesktopCompanions` 中：

| 檔案 | 內容 |
|---|---|
| `config.toml` | 設定 |
| `save.toml` | 金幣、物品、成就、統計 |
| `mods\` | Mod |
| `memes\` | 預設圖片資料夾 |

設定環境變數 `DESKTOP_COMPANIONS_DIR` 可使用其他資料夾，例如用於可攜式設定。

## Mods

允許使用 mod。它們從 mod 資料夾載入，不會改動程式本身。

一個 mod 就是 `%APPDATA%\DesktopCompanions\mods\` 中附有 `mod.toml` 的資料夾。格式與
[crates/core/builtin/builtin.toml](crates/core/builtin/builtin.toml) 中的內建定義相同：

- `[[animal]]`：一張精靈圖（PNG，32x32 影格，每個動畫一列），以及配件、聲音和腳印的錨點。
- `[[animal.variant]]`：動物的顏色變體，用於精靈圖、腳印和粒子的來源顏色到目標顏色的對照表。名稱以 `variant.<animal>.<id>` 寫入 `lang/*.toml`。
- `[[item]]`：配件（欄位為頭部、眼睛、脖子或身體）、食物、玩具和裝飾，附稀有度和價格。
- `[[achievement]]`：一項統計和一個門檻。
- `[animal.traits]`：動物的個性與能力（權重、打盹時長、跳躍高度、攀爬、專屬動作）。超出範圍的值會被限制。
- `lang/en.toml` 和 `lang/de.toml`：名稱和文字。`notes = [ ... ]` 清單可加入你自己的便利貼。
  行為分頁中的「文字」按鈕會為你建立該檔案。

與內建項目 ID 相同的項目會取代內建項目。mod 中的路徑相對於 mod 資料夾。損壞的 mod 檔案會被略過，
其餘部分照常載入。

## 隱私權

Desktop Companions 沒有帳號、沒有遙測、沒有廣告。設定、存檔和 mod 都保存在你電腦上的應用程式資料夾中。

**檢查更新：** 應用程式會詢問 GitHub 是否有較新的版本。這是它唯一的網路連線。

- **何時：** 啟動 60 秒後，之後每 24 小時一次。
- **連線到：** 檢查時連線 `api.github.com`。安裝更新時，下載還會來自 `github.com` 和 GitHub 的下載伺服器（`*.githubusercontent.com`）。
- **傳送內容：** 只有 User-Agent `desktop-companions/<版本>`。不傳送使用者資料、ID、設定或遙測。和任何網頁請求一樣，GitHub 能看到你的 IP 位址，請參閱 [GitHub 隱私權聲明](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement)。
- **簽章：** 每個更新都以 ed25519 簽章，並在安裝前驗證簽章、SHA-256，以及版本是否高於已安裝的版本。
- **關閉：** Settings > System > Updates > 關閉 "Check for updates"。之後應用程式不會自行建立任何網路連線；只有你按下 "Check now" 按鈕時才會詢問 GitHub。
- **記錄：** 最後一次結果儲存在本機的 `%LOCALAPPDATA%\DesktopCompanions\update.log`。

程式讀取和執行的內容，已對照程式碼查證：

- **打字：** 只用 `GetLastInputInfo`，它回傳最後一次鍵盤或滑鼠輸入的時間，而不是按了哪個鍵。
  沒有鍵盤攔截（hook），也不記錄任何內容。
- **Esc 結束：** `GetAsyncKeyState` 只查詢 Esc 鍵。
- **滑鼠：** 讀取游標位置用於撫摸、拖曳和追逐。偷游標時用 `SetCursorPos` 移動它。
- **視窗：** 讀取可見視窗的位置和大小，以便知道夥伴可以站在哪裡。不讀取視窗標題。
  只有「拖動視窗」會移動其他視窗，而它預設是關閉的。
- **圖片：** 只從你選擇的資料夾（或 `memes` 資料夾）讀取。
- **隨 Windows 啟動：** 僅在你開啟時才會在 `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  下寫入一個值，關閉時會將其刪除。

## 效能

Release 建置，Windows 11，2560x1440，每次執行 60 秒，聲音靜音：

| | |
|---|---|
| 1 個夥伴行走 | **2.5 MB** 私有記憶體，單核心 **0.49 %**，1 個執行緒 |
| 1 個夥伴靜止 | **2.4 MB**，**0.26 %** |
| 10 個夥伴 | **6.7 MB**，**2.66 %** |
| 50 個夥伴 | **8.8 MB**，**3.70 %** |
| 100 個夥伴 | **10.8 MB**，**8.65 %** |
| 設定視窗 | 開啟時約 54 MB，關閉後 **0**（獨立程序） |
| `companions.exe` | **2.2 MB**，內嵌精靈圖和聲音 |

做法：動物是在 CPU 上繪製的 Win32 分層視窗，沒有 GPU 內容，也沒有介面框架。
沒有變化時不會重繪，視窗變化透過事件攔截而不是輪詢取得，一個影格內的所有視窗移動會一次批次送出，
靜止的夥伴只在下一個動畫影格時更新。

所有數據以及測量方法：[docs/benchmarks.md](docs/benchmarks.md)（英文）。

## 安裝

需要 Windows 11 x64。Windows 10 x64 應該可以執行，但未經測試。

從 [Releases](https://github.com/MinecollYT/desktop-companions/releases) 頁面下載 `DesktopCompanions-Setup-<version>.exe` 並執行。它依使用者安裝到
`%LOCALAPPDATA%\Programs\Desktop Companions`，不需要系統管理員權限（資料夾可以變更）。選項：隨
Windows 啟動、桌面捷徑。更新會自動安裝（請參閱[隱私](#隱私權)）。

移除：Windows 設定 > 應用程式 > 已安裝的應用程式 > Desktop Companions > 解除安裝。除非你確認移除，否則設定和存檔會保留。

安裝程式還沒有 Authenticode 簽章，所以第一次下載時 SmartScreen 會發出警告。請改為依照
[docs/releasing.md](docs/releasing.md#verifying-a-download-yourself) 中的說明檢查版本簽章。

## 狀態與已知限制

- 僅支援 Windows。
- 腳印消失時間、行走速度或禮物權重等數值只能在 `config.toml` 中修改，設定視窗裡沒有。

## 從原始碼建置

你需要 Windows、穩定版 Rust 工具鏈，以及附 Windows SDK 的 MSVC Build Tools。
為自己使用而建置是可以的。轉交建置成品或修改後的版本是不允許的（請參閱[授權](#授權)）。

```
cargo build --release
cargo test
```

exe 檔案位於 `target\release\`。設定 `DESKTOP_COMPANIONS_PROF=1` 後，程式會把各階段的耗時資料寫入
應用程式資料夾中的 `prof.log`。

## 致謝

建構於 [GPUI](https://www.gpui.rs/)（設定視窗）、[windows-rs](https://github.com/microsoft/windows-rs)、
[png](https://github.com/image-rs/image-png)、[image](https://github.com/image-rs/image)、
[serde](https://serde.rs/) 和 [toml](https://github.com/toml-rs/toml)。

- 字型：[Pixelify Sans](https://github.com/eifetx/Pixelify-Sans) 和
  [Silkscreen](https://github.com/googlefonts/silkscreen)，SIL Open Font License 1.1
  （[crates/settings/assets/fonts](crates/settings/assets/fonts)）。
- 聲音：來自 [Kenney](https://kenney.nl/) 和 [Freesound](https://freesound.org/) 的 CC0 取樣，
  所有來源都列在 [assets/sounds/CREDITS.md](assets/sounds/CREDITS.md) 中。
- 動物、配件和物品：為本專案繪製。

## 授權

[Desktop Companions License 1.0](LICENSE)，以 PolyForm Strict License 1.0.0 為基礎，但不是 PolyForm 授權。
以 [LICENSE](LICENSE) 中的英文文字為準；這裡只是摘要：

- **允許：** 用於任何目的，包括工作和公司內使用。載入你自己的 mod。
- **不允許：** 販售或要求任何回報，包括捆綁銷售或設置付費牆。修改或以其為基礎創作新作品。
  以任何形式轉交，包括免費或在公司內部。所有人都從這個 GitHub 頁面下載；分享連結是可以的。

字型保留其 SIL Open Font License 1.1，聲音保留其 CC0 授權。

## AI 聲明

Desktop Companions 是用 Claude 製作的，但由一個普通人類測試 :)
