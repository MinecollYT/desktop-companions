# Benchmarks

All numbers come from release builds on one machine: Windows 11 Pro 26200, 32 logical cores,
2560x1440, Rust 1.100.1. Memory and threads were read with PowerShell `Get-Process`, CPU is the
process CPU time divided by wall time, as a share of one core. The companions move at random, so
runs differ a bit depending on how much they walk or sit.

## One process per job

`companions.exe` runs the animals: Win32 layered windows, sprites drawn on the CPU into a DIB
section, one thread with a message loop and timers. `companions-settings.exe` is the settings window
(GPUI). It is a separate process that only runs while the window is open.

| | Working set | Private bytes | Threads |
|---|---|---|---|
| `companions-settings.exe`, window open | 53.9 MB | 68.4 MB | 113 |
| `companions-settings.exe`, window closed | 0 | 0 | 0 |

Keeping the settings out of the animal process means those ~54 MB are gone as soon as the window
closes.

## Many companions

60 s per run without input, all 8 animals mixed with accessories, footprints and particles on,
sound muted. GDI/USER objects via `GetGuiResources`. Tick time from the built-in profiler
(`DESKTOP_COMPANIONS_PROF=1`, writes `prof.log` in the app folder), wall time per 30 fps tick
including the wait on DWM.

| Companions | Working set | Private bytes | Threads | GDI | USER | CPU | Tick mean / max |
|---|---|---|---|---|---|---|---|
| 1 | 15.0 MB | 2.5 MB | 1 | 9-11 | 12-14 | 0.49 % | 0.15 / 0.53 ms |
| 10 | 17.7 MB | 6.7 MB | 1 | 31 | 25 | 2.66 % | 1.2 / 2.1 ms |
| 25 | 19.9 MB | 7.5 MB | 2 | 64 | 42 | 2.84 % | 1.7 / 1.9 ms |
| 50 | 21.8 MB | 8.8 MB | 2 | 114 | 67 | 3.70 % | 2.8 / 3.3 ms |
| 100 | 26.2 MB | 10.8 MB | 2 | 216 | 118 | 8.65 % | 5.1 / 6.2 ms |

The second thread from 25 companions on is most likely a Windows worker thread (sound was muted). Behavior and physics
cost almost nothing: 6 to 11 µs per tick for 100 companions. Each extra companion adds about 0.1 MB
of private memory (window DIB, canvas, footprint buffer) and about 2.2 GDI and 1.2 USER objects.
Windows allows 10,000 of each per process.

### What changed to get there

Before these fixes, 100 companions took 31.25 % of a core and 19 ms per tick, 50 took 15 %.

- All window moves of one tick go through a single `BeginDeferWindowPos`/`EndDeferWindowPos` block
  instead of one `SetWindowPos` per companion.
- The footprint window is redrawn on the effect clock only, with all steps of a tick batched.
  Footprints are cached and only re-rendered every 200 ms; a frame copies the cache and draws the
  particles on top.
- Companions that neither move nor get touched are not updated on every 30 fps tick, only at their
  next animation frame or state change (at most 500 ms). Window changes and typing wake all of them
  at once.
- No allocation per companion and tick for animation data.

## Personalities and species actions

100 companions, all nine animals mixed, 60 s each, release builds, sleeping on inactivity switched
off so they keep moving. "Before" is the build without personalities, "after" adds personalities,
naps, species actions, jumping and the 18 extra animation rows per sheet.

| Build | Working set | Private bytes | GDI | USER | CPU | Tick mean / max |
|---|---|---|---|---|---|---|
| Before | 26.6 MB | 11.7 MB | 213 | 117 | 8.18 % | 6.2 / 8.4 ms |
| After, naps off | 30.3 MB | 15.3 MB | 217 | 119 | 6.46 % | 6.1 / 8.4 ms |
| After, naps on (default) | 30.2 MB | 14.9 MB | 217 | 119 | 4.40 % | 4.3 / 6.2 ms |

The extra memory is the larger sprite sheets (39 instead of 21 rows). CPU drops with naps on because
napping companions are only redrawn at their next animation frame. Behavior and physics stay at about
10 µs per tick for 100 companions.

## Standing still

| Case | Working set | Private bytes | CPU |
|---|---|---|---|
| 1 companion, walking off, 30 s | 12.0 MB | 2.4 MB | 0.26 % |

Nothing is drawn when nothing changes. The idle animation runs at 4 fps; between frames the process
sleeps until the next frame or the next decision of a companion. Window changes arrive through
`SetWinEventHook`, config changes through `FindFirstChangeNotification`, so there is no polling of
windows or files. Typing and Esc are checked with `GetLastInputInfo` and `GetAsyncKeyState` at most
every 500 ms while idle.

## Memory per animal type

Sprite sheets are kept as 8-bit palette images: a 256x544 sheet takes about 140 KB instead of
557 KB as BGRA. The same animal several times shares one sheet; each copy then costs only its window
buffer and canvas (about 45 KB).

## File sizes

| File | Size |
|---|---|
| `companions.exe` | 2.2 MB (sprites, accessories, items and sounds embedded) |
| `companions-settings.exe` | 11.3 MB |
