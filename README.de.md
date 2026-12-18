<p align="center"><img src="docs/icons/icon.png" width="96" alt="Desktop-Companions-Logo: eine orange Pixelkatze liegt auf einem Monitor"></p>

<h1 align="center">Desktop Companions</h1>

<p align="center"><b>Kleine Pixeltiere für Windows, die auf deiner Taskleiste und auf den Oberkanten deiner Fenster leben.</b><br>
In Rust geschrieben. Zwei kleine exe-Dateien, keine Runtime, kein Konto, nichts einzurichten.</p>

<p align="center">
  <img src="https://img.shields.io/badge/platform-Windows%2011%20x64-e8833a" alt="Windows 11 x64">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Desktop%20Companions%20License%201.0-e8833a" alt="Lizenz: Desktop Companions License 1.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a></p>

<p align="center"><img src="docs/screenshots/hero.png" alt="Acht Pixeltiere mit Accessoires auf schlichtem Hintergrund: eine Ente mit Zylinder, ein Pinguin mit Partyhut und Brille, ein Frosch mit Krone, eine Katze mit Sonnenbrille, Claude und eine Krabbe mit Kappe laufen auf der Taskleiste, ein Alien mit Heiligenschein und ein Schleim mit Zauberhut stehen auf einem dunklen Fenster"></p>

<div align="center">

### Download

**[DesktopCompanions-Setup.exe aus dem neuesten Release](https://github.com/MinecollYT/desktop-companions/releases/latest)** · Windows 11 x64 · installiert pro Benutzer, keine Adminrechte

</div>

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>2,5 MB</h3>privater Speicher<br><sub>ein Begleiter läuft herum</sub></td>
    <td align="center" width="25%"><h3>~0,5 %</h3>eines CPU-Kerns<br><sub>ein Begleiter läuft, 3,7 % bei 50</sub></td>
    <td align="center" width="25%"><h3>1</h3>Thread<br><sub>keine GPU, kein UI-Framework im Tierprozess</sub></td>
    <td align="center" width="25%"><h3>0</h3>Konten oder Tracking<br><sub>Config und Spielstand bleiben auf deinem PC</sub></td>
  </tr>
</table>

## Warum Desktop Companions

- **Sie nutzen den Desktop, den du schon hast.** Die Tiere laufen auf der Taskleiste und auf den
  Oberkanten offener Fenster, klettern die Seiten hoch, hängen an der Decke und fallen runter, wenn
  du ein Fenster wegschiebst.
- **Sie bleiben klein.** Ein Begleiter braucht rund 2,5 MB privaten Speicher und einen halben
  Prozent eines Kerns, während er läuft. Bewegt sich nichts, wird nichts gezeichnet. Zahlen unter
  [Leistung](#leistung).
- **Sie schauen nicht mit, was du tippst.** Für die Reaktion aufs Tippen fragt das Programm nur den
  Zeitpunkt der letzten Eingabe bei Windows ab. Es gibt keinen Tastatur-Hook. Siehe
  [Datenschutz](#datenschutz).
- **Du kannst alles abschalten.** Jedes Verhalten hat einen eigenen Schalter in den Einstellungen,
  von Fußspuren bis Cursor-Klauen.

## Funktionen

<p align="center"><img src="docs/animations/walk.gif" alt="Animation: Ente, Katze, Krabbe, Frosch, Pinguin, Schleim, Alien und Claude laufen von links nach rechts über einen dunklen Balken"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/window-edge.png" alt="Ein Alien mit Heiligenschein und ein Schleim mit Zauberhut stehen auf der Oberkante eines dunklen Fensters, dahinter Fußspuren und eine Schleimspur"><br><b>Fensterkanten</b><br>Jede sichtbare Fensteroberkante ist Boden. Verdeckte Teile eines Fensters fallen weg.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/accessories.png" alt="Eine Katze mit Sonnenbrille und Schal, eine Krabbe mit blauer Kappe und Claude mit Pixelbrille auf der Taskleiste, kleine Herzen über Krabbe und Claude"><br><b>Accessoires</b><br>16 Hüte, Brillen und mehr. Jedes passt auf jedes Tier und hat eine eigene Vorder-, Seiten- und Rückansicht.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/footprints.png" alt="Eine Ente läuft auf der Taskleiste nach links, ein Pinguin mit Partyhut steht neben einem roten Ball, dahinter graue Fußspuren entlang der Kante"><br><b>Fußspuren</b><br>Jedes Tier hinterlässt eigene Abdrücke und Partikel. Sie verblassen nach ein paar Sekunden.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/de/context-menu.png" alt="Rechtsklick-Menü eines Begleiters: Streicheln, Füttern, Accessoires, Fokusmodus starten, Ton an, Diesen Begleiter entfernen, Einstellungen, Beenden"><br><b>Rechtsklick-Menü</b><br>Einen einzelnen Begleiter streicheln, füttern, anziehen oder entfernen.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/de/settings-pets.png" alt="Einstellungsfenster im Retro-8-Bit-Stil, Reiter Tiere: acht Tierkarten und eine Anzahl von 1 bis 5 pro Tier"><br><b>Stell deine Truppe zusammen</b><br>Tiere auswählen und festlegen, wie viele von jedem.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/de/settings-wardrobe.png" alt="Einstellungen, Reiter Garderobe für die Ente: 16 Accessoires mit Rahmenfarbe nach Seltenheit, Zylinder und Fliege als angelegt markiert, Monokel, Rucksack und Regenbogen-Aura gesperrt"><br><b>Garderobe</b><br>Jeden Begleiter einzeln anziehen. Die Rahmenfarbe zeigt die Seltenheit, gesperrte Items gibt es aus Geschenken.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><img src="docs/screenshots/de/settings-behavior.png" alt="Einstellungen, Reiter Verhalten: An- und Aus-Schalter für Bewegung, Laune, Maus und Chaos"><br><b>Verhalten</b><br>Ein Schalter pro Verhalten: Bewegung, Laune, Maus und Chaos.</td>
    <td width="50%" valign="top"><img src="docs/screenshots/animals.png" alt="Die acht Tiere nebeneinander von vorn, einmal ohne und einmal mit Zylinder und Brille"><br><b>Neun Tiere</b><br>Alien, Ente, Krabbe, Claude, Katze, Garfield, Frosch, Pinguin und Schleim, 32x32-Pixel-Art, eigens für dieses Projekt gezeichnet.</td>
  </tr>
</table>

## Alle Funktionen

**Tiere**

- Neun Tiere: Alien, Ente, Krabbe, Claude, Katze, Garfield (ein rundlicher rotgetigerter Kater nach
  echtem Vorbild), Frosch, Pinguin und Schleim. Eigene 32x32-Pixel-Art, in ganzen Stufen skaliert,
  damit die Pixel scharf bleiben. Je 17 Animationen, Ansicht von vorn, von der Seite und von hinten.
- Farbvarianten: sechs pro Tier (sieben bei der Katze, Garfield hat nur einen festen Look), jeder neue Begleiter bekommt eine
  zufällige, in der Garderobe pro Begleiter umstellbar. Dazu ist jeder Begleiter leicht anders
  getönt (abschaltbar).
- Bis zu 100 Begleiter gleichzeitig, beliebig gemischt. Sie bemerken sich gegenseitig und treffen
  sich.
- Größe in den Einstellungen änderbar.

**Bewegung** (alles einzeln abschaltbar)

- Auf der Taskleiste und auf Fensteroberkanten laufen, dort sitzen und schlafen.
- An Fenster- und Bildschirmkanten klettern, an der Decke entlanglaufen.
- Schwerkraft: Ein Begleiter fällt, wenn sein Fenster verschoben, minimiert oder geschlossen wird,
  und nachdem du ihn geworfen hast.
- Mehrere Monitore, auch mit gemischter DPI, negativen Koordinaten und an- oder abgesteckten
  Monitoren.
- Blendet sich aus, solange ein Spiel oder Video im Vollbild läuft.
- Auf erreichbare Fensterkanten springen. Katze, Frosch und Alien springen am besten, Garfield
  selten, Ente und Pinguin flattern nur auf niedrige Kanten. Der Schleim kriecht an jedem
  Bildschirmrand hoch und kopfüber über die Decke, Katze und Krabbe klettern an Fensterseiten,
  Ente und Pinguin klettern nie.

**Verhalten** (alles einzeln abschaltbar)

- Reagiert, wenn du tippst, und schläft ein, wenn du weg bist.
- Beschäftigt sich selbst: spielt, spielt mit Spielzeug oder setzt sich mit dem Rücken zu dir auf
  eine Kante und schaut auf den Bildschirm.
- Jagt den Mauszeiger.
- Ist beleidigt, wenn du ihm das Spielzeug wegnimmst.
- Persönlichkeiten: Jedes Tier hat sein eigenes Temperament. Katzen klauen gern den Cursor und
  schlafen viel, Garfield schläft und frisst am meisten, die Ente läuft anderen hinterher, der
  Pinguin kuschelt, Claude liest viel und klaut nie den Cursor, der Schleim klebt an Wänden.
  Ausgeschaltet verhalten sich alle gleich.
- Nickerchen zwischendurch, nicht nur wenn du weg bist. Katzen am häufigsten, Garfield am
  allermeisten. Ein Klick weckt sie.
- Eigene Aktionen pro Tier: Katzen putzen sich, machen den Milchtritt und schubsen Deko von
  Fensterkanten, Garfield legt sich in einen Karton und rollt sich auf den Rücken, die Ente läuft im
  Gänsemarsch und plantscht in einer Pfütze, der Pinguin rutscht auf dem Bauch, der Frosch hüpft und
  fängt Fliegen, die Krabbe gräbt sich ein und trägt eine Muschel, das Alien beamt sich herum und
  zieht Notizzettel mit dem Traktorstrahl weg, Claude denkt nach, der Schleim tropft von der Decke
  und frisst Notizzettel.

**Maus** (alles einzeln abschaltbar)

- Klick auf einen Begleiter streichelt ihn. Nur mit der Maus drüberfahren macht nichts.
- Füttern über das Rechtsklick-Menü (Futter gibt es im Shop).
- Hochheben und werfen.
- Klickst du zu oft, wird er genervt (3 Klicks in 2 s), dann beißt er (5 Klicks in 2 s,
  einstellbar). Er kann dir auch kurz den Cursor klauen.
- Rechtsklick-Menü an jedem Begleiter.

**Chaos** (alles einzeln abschaltbar)

- Fußspuren und Partikel, die verblassen, für jedes Tier anders.
- Bringt Bilder aus einem Ordner deiner Wahl auf den Desktop.
- Bringt Notizzettel mit Sprüchen; eigene Texte sind möglich.
- Zieht andere Fenster ein Stück herum. Standardmäßig aus.
- Claude bringt harmlose, erfundene Fehlermeldungen im eigenen Pixel-Stil. Ein Klick schließt sie.

**Sammeln**

- Ein Geschenk nach Timer (standardmäßig alle 60 Minuten) mit sechs Seltenheiten von Gewöhnlich
  bis Exotisch.
- Doppelte werden zu Münzen. Mit Münzen kaufst du Futter, Spielzeug und Deko im Shop. Alles bleibt
  lokal und ist nicht handelbar.
- 16 Accessoires, Futter, Spielzeug und Deko wie eine Schneekugel, eine Pflanze und eine
  Lavalampe, mit denen die Begleiter spielen.
- 15 lokale Erfolge.

**Sound und Fokus**

- Tiergeräusche pro Tier, Lautstärke und Stumm.
- Fokusmodus mit Timer: Die Begleiter sitzen ruhig, keine Streiche, keine Sounds, kein
  Cursor-Jagen.
- Wecker und wiederkehrende Erinnerungen.

**Steuerung**

- Tray-Icon mit Menü, Start mit Windows (optional), Esc halten zum Beenden.
- Deutsch und Englisch, umschaltbar, alle Texte in Dateien.
- Mods: eigene Tiere, Accessoires, Items, Erfolge und Texte. Siehe [Mods](#mods).
- Signiertes Auto-Update (abschaltbar). Siehe [Datenschutz](#datenschutz).

## Bedienung

| Aktion | Was passiert |
|---|---|
| Linksklick auf einen Begleiter | Streicheln. Mehrere schnelle Klicks nerven ihn. |
| Begleiter ziehen | Hochheben. In der Bewegung loslassen wirft ihn. |
| Rechtsklick auf einen Begleiter | Menü: Streicheln, Füttern, Accessoires, Fokusmodus, Stumm, Diesen Begleiter entfernen, Einstellungen, Beenden |
| Rechtsklick aufs Tray-Icon | Menü: Begleiter hinzufügen, Begleiter entfernen, Pausieren, Fokusmodus, Stumm, Einstellungen, Beenden |
| Doppelklick aufs Tray-Icon | Einstellungen öffnen |
| Esc halten (standardmäßig 2 s) | Beenden. Die Zeit ist einstellbar, 0 schaltet es ab. |

## Einstellungen

`companions-settings.exe` öffnet sich über das Tray-Menü. Es ist ein eigener Prozess und belegt
nur Speicher, solange das Fenster offen ist. Jede Änderung wird sofort gespeichert, die Begleiter
übernehmen sie ohne Neustart.

| Reiter | Inhalt |
|---|---|
| Tiere | Tiere und Anzahl pro Tier, Größe, leichte Farbabweichung pro Begleiter |
| Garderobe | Farbe und Accessoires pro Begleiter, Shop für Futter, Spielzeug und Deko |
| Verhalten | Schalter für Bewegung, Laune, Maus und Chaos, Bilderordner, eigene Notizzettel-Texte |
| Fokus | Fokus-Timer, Wecker, Erinnerungen |
| Sound | Tiergeräusche, Lautstärke |
| System | Mit Windows starten, bei Vollbild ausblenden, alle Monitore, Esc-Zeit, Mod-Ordner |
| Erfolge | Fortschritt |

Alle Dateien liegen in `%APPDATA%\DesktopCompanions`:

| Datei | Inhalt |
|---|---|
| `config.toml` | Einstellungen |
| `save.toml` | Münzen, Items, Erfolge, Statistik |
| `mods\` | Mods |
| `memes\` | Standard-Bilderordner |

Mit der Umgebungsvariable `DESKTOP_COMPANIONS_DIR` nutzt das Programm einen anderen Ordner, zum
Beispiel für eine portable Installation.

## Mods

Mods sind erlaubt. Sie werden aus dem Mod-Ordner geladen und verändern das Programm selbst nicht.

Ein Mod ist ein Ordner in `%APPDATA%\DesktopCompanions\mods\` mit einer `mod.toml`. Das Format ist
dasselbe wie bei den eingebauten Definitionen in
[crates/core/builtin/builtin.toml](crates/core/builtin/builtin.toml):

- `[[animal]]`: ein Sprite-Sheet (PNG, 32x32-Frames, eine Zeile pro Animation), Ankerpunkte für
  Accessoires, Sounds und Fußspuren.
- `[[animal.variant]]`: Farbvarianten eines Tiers, eine Tabelle Quellfarbe zu Zielfarbe für
  Sprite-Sheet, Fußspuren und Partikel. Namen kommen als `variant.<tier>.<id>` in `lang/*.toml`.
- `[[item]]`: Accessoires (Platz Kopf, Augen, Hals oder Körper), Futter, Spielzeug und Deko, mit
  Seltenheit und Preis.
- `[[achievement]]`: eine Statistik und ein Schwellenwert.
- `[animal.traits]`: Temperament und Fähigkeiten eines Tiers (Gewichte, Nickerchen-Dauer,
  Sprunghöhe, Klettern, eigene Aktionen). Werte außerhalb des Bereichs werden begrenzt.
- `lang/en.toml` und `lang/de.toml`: Namen und Texte. Eine Liste `notes = [ ... ]` ergänzt eigene
  Notizzettel. Der Knopf "Texte" im Reiter Verhalten legt diese Datei für dich an.

Ein Eintrag mit derselben ID wie ein eingebauter ersetzt diesen. Pfade in einem Mod sind relativ
zum Mod-Ordner. Kaputte Mod-Dateien werden übersprungen, der Rest lädt trotzdem.

## Datenschutz

Desktop Companions hat keine Konten, keine Telemetrie und keine Werbung. Config, Spielstand und
Mods bleiben im App-Ordner auf deinem PC.

**Update-Prüfung:** Die App fragt bei GitHub nach, ob es eine neuere Version gibt. Das ist die
einzige Netzwerkverbindung, die sie aufbaut.

- **Wann:** 60 s nach dem Start, danach alle 24 h.
- **Wohin:** `api.github.com` für die Prüfung. Wenn du ein Update installierst, kommt der Download
  zusätzlich von `github.com` und GitHubs Download-Server (`*.githubusercontent.com`).
- **Was gesendet wird:** nur der User-Agent `desktop-companions/<version>`. Keine Nutzerdaten, keine
  IDs, keine Einstellungen, keine Telemetrie. GitHub sieht deine IP-Adresse wie bei jedem
  Webaufruf, siehe [GitHub-Datenschutzerklärung](https://docs.github.com/site-policy/privacy-policies/github-general-privacy-statement).
- **Signiert:** Jedes Update ist mit ed25519 signiert und wird vor der Installation geprüft:
  Signatur, SHA-256 und eine höhere Version als die installierte.
- **Abschalten:** Einstellungen > System > Updates > "Nach Updates suchen" aus. Dann baut die App
  von sich aus keine Netzwerkverbindung mehr auf; nur der Knopf "Jetzt prüfen" fragt noch bei
  GitHub nach, wenn du ihn drückst.
- **Log:** Das letzte Ergebnis liegt lokal in `%LOCALAPPDATA%\DesktopCompanions\update.log`.

Was das Programm liest und tut, am Code geprüft:

- **Tippen:** nur `GetLastInputInfo`. Das liefert den Zeitpunkt der letzten Tastatur- oder
  Mauseingabe, nicht welche Taste. Es gibt keinen Tastatur-Hook, nichts wird mitgeschrieben.
- **Esc zum Beenden:** `GetAsyncKeyState` fragt nur die Esc-Taste ab.
- **Maus:** Die Cursorposition wird fürs Streicheln, Ziehen und Jagen gelesen. Cursor-Klauen
  bewegt den Cursor mit `SetCursorPos`.
- **Fenster:** Position und Größe sichtbarer Fenster, damit die Begleiter wissen, wo sie stehen
  können. Fenstertitel werden nicht gelesen. Nur "Fenster herumziehen" bewegt fremde Fenster, und
  das ist standardmäßig aus.
- **Bilder:** nur aus dem Ordner, den du auswählst (oder dem Ordner `memes`).
- **Mit Windows starten:** schreibt einen Wert unter
  `HKCU\Software\Microsoft\Windows\CurrentVersion\Run` nur, wenn du es einschaltest, und entfernt
  ihn beim Ausschalten.

## Leistung

Release-Build, Windows 11, 2560x1440, je 60 s, Sound stumm:

| | |
|---|---|
| 1 Begleiter läuft | **2,5 MB** privater Speicher, **0,49 %** eines Kerns, 1 Thread |
| 1 Begleiter steht still | **2,4 MB**, **0,26 %** |
| 10 Begleiter | **6,7 MB**, **2,66 %** |
| 50 Begleiter | **8,8 MB**, **3,70 %** |
| 100 Begleiter | **10,8 MB**, **8,65 %** |
| Einstellungsfenster | ~54 MB solange offen, **0** nach dem Schließen (eigener Prozess) |
| `companions.exe` | **2,2 MB**, Sprites und Sounds eingebettet |

Wie: Die Tiere sind Win32-Layered-Windows, auf der CPU gezeichnet, ohne GPU-Kontext und ohne
UI-Framework. Solange sich nichts ändert, wird nichts neu gezeichnet. Fensteränderungen kommen
über Event-Hooks statt Polling, alle Fensterbewegungen eines Frames gehen gesammelt raus, und
ruhende Begleiter werden erst zu ihrem nächsten Animationsframe neu berechnet.

Alle Zahlen und wie sie gemessen wurden: [docs/benchmarks.md](docs/benchmarks.md) (Englisch).

## Installation

Voraussetzung: Windows 11 x64. Windows 10 x64 sollte laufen, ist aber nicht getestet.

`DesktopCompanions-Setup-<version>.exe` von der [Releases](https://github.com/MinecollYT/desktop-companions/releases)-Seite herunterladen und starten. Es
installiert pro Benutzer nach `%LOCALAPPDATA%\Programs\Desktop Companions`, ohne Adminrechte (der
Ordner lässt sich ändern). Optionen: mit Windows starten, Desktop-Verknüpfung. Updates installieren
sich selbst (siehe [Datenschutz](#datenschutz)).

Entfernen: Windows-Einstellungen > Apps > Installierte Apps > Desktop Companions > Deinstallieren.
Einstellungen und Spielstand bleiben, außer du bestätigst das Entfernen.

Der Installer hat noch keine Authenticode-Signatur, SmartScreen warnt deshalb beim ersten Download.
Prüf stattdessen die Release-Signatur wie in [docs/releasing.md](docs/releasing.md#verifying-a-download-yourself) beschrieben.

## Stand und bekannte Einschränkungen

- Nur Windows.
- Werte wie die Verblassdauer der Fußspuren, die Laufgeschwindigkeit oder die
  Geschenk-Wahrscheinlichkeiten stehen nur in der `config.toml`, nicht im Einstellungsfenster.

## Aus dem Quellcode bauen

Du brauchst Windows, die stabile Rust-Toolchain und die MSVC Build Tools mit Windows SDK. Für den
eigenen Gebrauch bauen ist in Ordnung. Builds oder veränderte Versionen weitergeben ist nicht
erlaubt (siehe [Lizenz](#lizenz)).

```
cargo build --release
cargo test
```

Die exe-Dateien landen in `target\release\`. Mit `DESKTOP_COMPANIONS_PROF=1` schreibt das Programm
Zeitmessungen pro Phase nach `prof.log` im App-Ordner.

## Credits

Gebaut mit [GPUI](https://www.gpui.rs/) (Einstellungsfenster), [windows-rs](https://github.com/microsoft/windows-rs),
[png](https://github.com/image-rs/image-png), [image](https://github.com/image-rs/image),
[serde](https://serde.rs/) und [toml](https://github.com/toml-rs/toml).

- Schriften: [Pixelify Sans](https://github.com/eifetx/Pixelify-Sans) und
  [Silkscreen](https://github.com/googlefonts/silkscreen), SIL Open Font License 1.1
  ([crates/settings/assets/fonts](crates/settings/assets/fonts)).
- Sounds: CC0-Samples von [Kenney](https://kenney.nl/) und [Freesound](https://freesound.org/),
  jede Quelle steht in [assets/sounds/CREDITS.md](assets/sounds/CREDITS.md).
- Tiere, Accessoires und Items: eigens für dieses Projekt gezeichnet.

## Lizenz

[Desktop Companions License 1.0](LICENSE), aufgebaut auf der PolyForm Strict License 1.0.0, aber
keine PolyForm-Lizenz. Maßgeblich ist der englische Text in [LICENSE](LICENSE); hier nur die
Kurzfassung:

- **Erlaubt:** Nutzung für jeden Zweck, auch auf der Arbeit und in Firmen. Eigene Mods laden.
- **Nicht erlaubt:** verkaufen oder irgendeine Gegenleistung dafür verlangen, auch in Bundles oder
  hinter einer Paywall. Verändern oder darauf aufbauende Werke. Weitergeben in jeder Form, auch
  kostenlos oder innerhalb einer Firma. Jeder lädt es von dieser GitHub-Seite; den Link teilen ist
  in Ordnung.

Die Schriften behalten ihre SIL Open Font License 1.1, die Sounds ihre CC0-Lizenz.

## KI-Hinweis

Desktop Companions ist mit Claude gebaut, aber von einem ganz normalen Menschen getestet :)
