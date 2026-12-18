<p align="center"><img src="docs/icons/icon.png" width="96" alt="Desktop Companions logo: an orange pixel cat lying on a monitor"></p>

<h1 align="center">Desktop Companions</h1>

<p align="center"><b>Small pixel animals for Windows that live on your taskbar and the top edges of your windows.</b><br>
Written in Rust. Two small exes, no runtime, no account, nothing to set up.</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2011%20x64-e8833a" alt="Windows 11 x64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Desktop%20Companions%20License%201.0-e8833a" alt="License: Desktop Companions License 1.0"></a>
</p>

<p align="center"><b>English</b> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a></p>

<p align="center"><img src="docs/screenshots/hero.png" alt="Eight pixel animals with accessories on a plain background: a duck with a top hat, a penguin with a party hat and glasses, a frog with a crown, a cat with sunglasses, Claude and a crab with a cap walk on the taskbar, an alien with a halo and a slime with a wizard hat stand on top of a dark window"></p>

<div align="center">

### Download

**[DesktopCompanions-Setup.exe from the latest release](https://github.com/MinecollYT/desktop-companions/releases/latest)** · Windows 11 x64 · installs per user, no admin rights

</div>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2.5 MB</h3>private memory<br><sub>one companion walking around</sub></td>
    <td align="center" width="25%"><h3>~0.5 %</h3>of one CPU core<br><sub>one companion walking, 3.7 % for 50</sub></td>
    <td align="center" width="25%"><h3>1</h3>thread<br><sub>no GPU, no UI framework in the animal process</sub></td>
    <td align="center" width="25%"><h3>0</h3>accounts or tracking<br><sub>config and save stay on your PC</sub></td>
  </tr>
</table>

## Why Desktop Companions

- **They use the desktop you already have.** The animals walk along the taskbar and on the top
  edges of open windows, climb up the sides, hang from the ceiling and fall down when you move a
  window away.
- **They stay small.** One companion needs about 2.5 MB of private memory and half a percent of
  one core while it walks. When nothing moves, nothing is drawn. Numbers in
  [Performance](#performance).
- **They do not watch you type.** Reacting to typing only uses the time of the last input from
  Windows. There is no keyboard hook. See [Privacy](#privacy).
- **You can switch off everything.** Every behavior has its own switch in the settings, from
  footprints to cursor stealing.

## Features

<p align="center"><img src="docs/animations/walk.gif" alt="Animation: duck, cat, crab, frog, penguin, slime, alien and Claude walk from left to right over a dark bar"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/window-edge.png" alt="An alien with a halo and a slime with a wizard hat stand on the top edge of a dark window, footprints and slime trail behind them"><br><b>Window edges</b><br>Every visible window top is ground. Covered parts of a window are left out.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/accessories.png" alt="A cat with sunglasses and a scarf, a crab with a blue cap and Claude with pixel shades on the taskbar, small hearts above the crab and Claude"><br><b>Accessories</b><br>16 hats, glasses and more, each fits every animal and has its own front, side and back view.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/footprints.png" alt="A duck walks left on the taskbar, a penguin with a party hat stands next to a red ball, grey footprints along the edge behind them"><br><b>Footprints</b><br>Each animal leaves its own prints and particles. They fade after a few seconds.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/context-menu.png" alt="Right-click menu of a companion: Pet, Feed, Accessories, Start focus mode, Unmute, Remove this companion, Settings, Quit"><br><b>Right-click menu</b><br>Pet, feed, dress up or remove a single companion.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-pets.png" alt="Settings window in a retro 8-bit style, Pets tab: eight animal cards and a count from 1 to 5 per animal"><br><b>Pick your crew</b><br>Choose animals and how many of each.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-wardrobe.png" alt="Settings, Wardrobe tab for the duck: 16 accessories with colored borders by rarity, top hat and bow tie marked as worn, monocle, backpack and rainbow aura locked"><br><b>Wardrobe</b><br>Dress each companion. Border color shows the rarity, locked items come from gifts.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/settings-behavior.png" alt="Settings, Behavior tab: on and off switches for movement, mood, mouse and chaos"><br><b>Behavior</b><br>One switch per behavior: movement, mood, mouse and chaos.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/animals.png" alt="The eight animals in a row, front view, once plain and once with a top hat and glasses"><br><b>Nine animals</b><br>Alien, duck, crab, Claude, cat, Garfield, frog, penguin and slime, 32x32 pixel art drawn for this project.</td>
  </tr>
</table>

## All features

**Animals**

- Nine animals: alien, duck, crab, Claude, cat, Garfield (a chubby ginger tabby modeled on a real
  cat), frog, penguin and slime. Original 32x32 pixel art, scaled in whole steps so the pixels stay
  sharp. 17 animations each, front, side and back view.
- Color variants: six per animal (seven for the cat; Garfield has a single fixed look), a random one for every new companion,
  changeable per companion in the Wardrobe. Each companion is also tinted slightly differently
  (can be turned off).
- Up to 100 companions at once, any mix. They notice each other and meet up.
- Size can be changed in the settings.

**Movement** (each can be turned off)

- Walk on the taskbar and on the top edges of windows, sit and sleep there.
- Climb window and screen edges, walk along the ceiling.
- Gravity: a companion falls when its window is moved, minimized or closed, and after you throw it.
- Several monitors, also with mixed DPI, negative coordinates and monitors plugged in or out.
- Hides while a fullscreen game or video runs.
- Jump onto window edges within reach. Cat, frog and alien jump best, Garfield rarely bothers,
  duck and penguin only flutter onto low edges. The slime crawls up every screen edge and across
  the ceiling, cat and crab climb window sides, duck and penguin never climb.

**Behavior** (each can be turned off)

- Reacts when you type and falls asleep when you are away.
- Keeps itself busy: plays, plays with toys, or sits on an edge with its back to you and watches the
  screen.
- Chases the mouse cursor.
- Sulks when you take its toy away.
- Personalities: every animal has its own temperament. Cats steal the cursor and nap a lot,
  Garfield naps and eats the most, the duck follows others, the penguin cuddles, Claude reads a lot
  and never steals the cursor, the slime clings to walls. Switched off, all behave alike.
- Naps in between, not only when you are away. Cats nap most, Garfield most of all. A click wakes them.
- Own actions per animal: cats groom, knead and swat decor off window edges, Garfield lies in a
  cardboard box and rolls onto its back, the duck walks in single file and splashes in a puddle, the
  penguin slides on its belly, the frog hops and catches flies, the crab digs in and carries a shell,
  the alien beams itself around and pulls notes away with a tractor beam, Claude thinks, the slime
  drips from the ceiling and eats sticky notes.

**Mouse** (each can be turned off)

- Click a companion to pet it. Just moving the mouse over it does nothing.
- Feed it from the right-click menu (food comes from the shop).
- Pick it up and throw it.
- Click it too often and it gets annoyed (3 clicks in 2 s), then bites (5 clicks in 2 s, adjustable).
  It can also steal your cursor for a moment.
- Right-click menu on every companion.

**Chaos** (each can be turned off)

- Footprints and particles that fade, different for every animal.
- Brings pictures from a folder of your choice onto the desktop.
- Brings sticky notes with sayings; you can write your own.
- Drags other windows a little. Off by default.
- Claude brings harmless fake error messages in its own pixel style. A click closes them.

**Collecting**

- A gift on a timer (default every 60 minutes) with six rarities from Common to Exotic.
- Duplicates turn into coins. Coins buy food, toys and decor in the shop. Everything stays local and
  cannot be traded.
- 16 accessories, food, toys and decor such as a snow globe, a plant and a lava lamp that the
  companions play with.
- 15 local achievements.

**Sound and focus**

- Animal sounds per animal, volume and mute.
- Focus mode with a timer: the companions sit still, no pranks, no sounds, no cursor chasing.
- Alarms and repeating reminders.

**Control**

- Tray icon with a menu, start with Windows (optional), hold Esc to quit.
- German and English, switchable, all texts in files.
- Mods: own animals, accessories, items, achievements and texts. See [Mods](#mods).
- Signed auto-update (can be turned off). See [Privacy](#privacy).

## Controls

| Action | What happens |
|---|---|
| Left click on a companion | Pet it. Several quick clicks annoy it. |
| Drag a companion | Pick it up. Let go while moving to throw it. |
| Right click on a companion | Menu: pet, feed, accessories, focus mode, mute, remove this companion, settings, quit |
| Right click on the tray icon | Menu: add companion, remove companion, pause, focus mode, mute, settings, quit |
| Double click on the tray icon | Open the settings |
| Hold Esc (2 s by default) | Quit. The time can be changed or set to 0 to turn it off. |

## Settings

`companions-settings.exe` opens from the tray menu. It is its own process, so it uses memory only
while the window is open. Every change is saved at once and the companions pick it up without a
restart.

| Tab | Contents |
|---|---|
| Pets | Animals and how many of each, size, slight color deviation per companion |
| Wardrobe | Color and accessories per companion, shop for food, toys and decor |
| Behavior | Switches for movement, mood, mouse and chaos, picture folder, own sticky note texts |
| Focus | Focus timer, alarms, reminders |
| Sound | Animal sounds, volume |
| System | Start with Windows, hide during fullscreen, all monitors, Esc time, mod folder |
| Achievements | Progress |

All files live in `%APPDATA%\DesktopCompanions`:

| File | Contents |
|---|---|
| `config.toml` | Settings |
| `save.toml` | Coins, items, achievements, statistics |
| `mods\` | Mods |
| `memes\` | Default picture folder |

Set the environment variable `DESKTOP_COMPANIONS_DIR` to use another folder, for example for a
portable setup.

## Mods

Mods are allowed. They are loaded from the mod folder and do not change the program itself.

A mod is a folder in `%APPDATA%\DesktopCompanions\mods\` with a `mod.toml`. It uses the same format
as the built-in definitions in [crates/core/builtin/builtin.toml](crates/core/builtin/builtin.toml):

- `[[animal]]`: a sprite sheet (PNG, 32x32 frames, one row per animation), anchor points for
  accessories, sounds and footprints.
- `[[animal.variant]]`: color variants of an animal, a table of source color to target color for the
  sprite sheet, footprints and particles. Names go into `lang/*.toml` as `variant.<animal>.<id>`.
- `[[item]]`: accessories (slot head, eyes, neck or body), food, toys and decor, with rarity and price.
- `[[achievement]]`: a statistic and a threshold.
- `[animal.traits]`: temperament and abilities of an animal (weights, nap length, jump height,
  climbing, own actions). Values out of range are clamped.
- `lang/en.toml` and `lang/de.toml`: names and texts. A `notes = [ ... ]` list adds your own sticky
  notes. The Texts button in the Behavior tab creates that file for you.

An entry with the same ID as a built-in one replaces it. Paths in a mod are relative to the mod
folder. Broken mod files are skipped; the rest still loads.

## Privacy

Desktop Companions has no accounts, no telemetry and no ads. Config, save and mods stay in the app
folder on your PC.

**Update check:** the app asks GitHub whether a newer version exists. This is the only network
connection it makes.

- **When:** 60 s after start, then every 24 h.
- **Where:** `api.github.com` for the check. When you install an update, the download also comes
  from `github.com` and GitHub's download host (`*.githubusercontent.com`).
- **What is sent:** only the User-Agent `desktop-companions/<version>`. No user data, no IDs, no
  settings, no telemetry. GitHub sees your IP address like with any web request, see the
  [GitHub Privacy Statement](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).
- **Signed:** every update is signed with ed25519 and verified before it is installed: signature,
  SHA-256 and a higher version than the installed one.
- **Turn it off:** Settings > System > Updates > "Check for updates" off. Then the app makes no
  network connection on its own; only the "Check now" button still asks GitHub when you click it.
- **Log:** the last result is stored locally in `%LOCALAPPDATA%\DesktopCompanions\update.log`.

What the program reads and does, checked against the code:

- **Typing:** only `GetLastInputInfo`, which tells the time of the last keyboard or mouse input,
  not which key. There is no keyboard hook and nothing is logged.
- **Esc to quit:** `GetAsyncKeyState` asks for the Esc key only.
- **Mouse:** the cursor position is read for petting, dragging and chasing. Stealing the cursor
  moves it with `SetCursorPos`.
- **Windows:** position and size of visible windows, to know where the companions can stand.
  Window titles are not read. Only "drag windows" moves other windows, and that is off by default.
- **Pictures:** read only from the folder you pick (or the `memes` folder).
- **Start with Windows:** writes a value under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
  only when you turn it on, and removes it when you turn it off.

## Performance

Release build, Windows 11, 2560x1440, 60 s per run, sound muted:

| | |
|---|---|
| 1 companion walking | **2.5 MB** private memory, **0.49 %** of one core, 1 thread |
| 1 companion standing still | **2.4 MB**, **0.26 %** |
| 10 companions | **6.7 MB**, **2.66 %** |
| 50 companions | **8.8 MB**, **3.70 %** |
| 100 companions | **10.8 MB**, **8.65 %** |
| Settings window | ~54 MB while open, **0** after closing (own process) |
| `companions.exe` | **2.2 MB**, sprites and sounds embedded |

How: the animals are Win32 layered windows drawn on the CPU, no GPU context and no UI framework.
Nothing is redrawn while nothing changes, window changes come in through event hooks instead of
polling, all window moves of a frame go out in one batch and companions that rest are only updated
at their next animation frame.

All numbers and how they were measured: [docs/benchmarks.md](docs/benchmarks.md).

## Install

Requires Windows 11 x64. Windows 10 x64 should work but has not been tested.

Download `DesktopCompanions-Setup-<version>.exe` from the [Releases](https://github.com/MinecollYT/desktop-companions/releases) page and run it. It installs
per user to `%LOCALAPPDATA%\Programs\Desktop Companions` without admin rights (the folder can be
changed). Options: start with Windows, desktop shortcut. Updates install themselves (see
[Privacy](#privacy)).

To remove it: Windows Settings > Apps > Installed apps > Desktop Companions > Uninstall. Your settings
and save game stay unless you answer yes when asked to remove them.

The installer has no Authenticode signature yet, so SmartScreen warns on the first download. Check the
release signature instead, as described in [docs/releasing.md](docs/releasing.md#verifying-a-download-yourself).

## Status and known limitations

- Windows only.
- Values like footprint fade time, walking speed or gift weights are only in `config.toml`, not in
  the settings window.

## Building from source

You need Windows, the stable Rust toolchain and the MSVC Build Tools with a Windows SDK. Building for
your own use is fine. Passing on builds or modified versions is not allowed (see [License](#license)).

```
cargo build --release
cargo test
```

The exes end up in `target\release\`. Set `DESKTOP_COMPANIONS_PROF=1` to write timing data per
phase to `prof.log` in the app folder.

## Credits

Built on [GPUI](https://www.gpui.rs/) (settings window), [windows-rs](https://github.com/microsoft/windows-rs),
[png](https://github.com/image-rs/image-png), [image](https://github.com/image-rs/image),
[serde](https://serde.rs/) and [toml](https://github.com/toml-rs/toml).

- Fonts: [Pixelify Sans](https://github.com/eifetx/Pixelify-Sans) and
  [Silkscreen](https://github.com/googlefonts/silkscreen), SIL Open Font License 1.1
  ([crates/settings/assets/fonts](crates/settings/assets/fonts)).
- Sounds: CC0 samples from [Kenney](https://kenney.nl/) and [Freesound](https://freesound.org/),
  every source listed in [assets/sounds/CREDITS.md](assets/sounds/CREDITS.md).
- Animals, accessories and items: drawn for this project.

## License

[Desktop Companions License 1.0](LICENSE), based on the PolyForm Strict License 1.0.0 but not a
PolyForm license.

- **Allowed:** using it for any purpose, also at work and in companies. Loading your own mods.
- **Not allowed:** selling it or asking for anything in return, also in bundles or behind a paywall.
  Changing it or building new works on it. Passing it on in any form, also for free or within a
  company. Everyone downloads it from this GitHub page; sharing the link is fine.

The fonts keep their SIL Open Font License 1.1 and the sounds their CC0 license.

## AI Disclaimer

Desktop Companions is made with Claude but tested by a normal human :)
