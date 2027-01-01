<!-- =============================================================================
EH3D-STENCILCAM
Copyright (C) 2026 JuanenRac (Electro Hobby 3D) <electrohobby3d@gmail.com>
GPL-3.0-or-later - see LICENSE
============================================================================= -->

<p align="center">
  <img src="images/EH3D_BANNER.svg" alt="EH3D-STENCILCAM banner" width="100%">
</p>

# <img src="images/brand/icon-64.png" alt="" width="40" height="40" align="absmiddle"> EH3D-STENCILCAM
<p align="center"><a href="README.md">🇺🇸 English</a> | <a href="README_spa.md">🇪🇸 Español</a> | <a href="README_fra.md">🇫🇷 Français</a> | <a href="README_ita.md">🇮🇹 Italiano</a> | 🇩🇪 <b>Deutsch</b> | <a href="README_zho.md">🇨🇳 中文</a> | <a href="README_jpn.md">🇯🇵 日本語</a> | <a href="README_por.md">🇵🇹 Português</a></p>

### Lotpasten-Schablonen aus der Pastenlage: Öffnungen, Verhältnisprüfung und Schneidpfade

<p align="center">
  <img src="https://img.shields.io/badge/License-GPL%203.0--or--later-blue.svg" alt="GPL 3.0 or later">
  <img src="https://img.shields.io/badge/Stack-Rust-DEA584.svg" alt="Rust">
  <img src="https://img.shields.io/badge/Languages-8-00E5FF.svg" alt="Languages">
  <img src="https://img.shields.io/badge/Version-0.2.7-0f6cbd.svg" alt="Version">
  <img src="https://img.shields.io/badge/Maturity-functional-4CAF50.svg" alt="Maturity">
</p>

---

**Ehrlichkeitscheck - was heute wirklich läuft:** eine Rust-Bibliothek und ein Kommandozeilenprogramm (`eh3d-stencilcam`) mit 403 Tests, die auf einem Computer laufen: wandelt die Pads einer Pastenlage in Schablonenöffnungen um (verkleinert, gerundet, um die Laserschnittbreite kompensiert und auf Pastenablösung geprüft) und schreibt sie als G-Code oder HP-GL. Es hat ein Fenster (Build mit `--features gui`), das eine Pastenebene öffnet und die Pads und die Schneidbahnen zeichnet, und das Fenster wurde auf einem Bildschirm angesehen; es wurde an keiner Maschine ausprobiert und nicht an einer Sammlung echter Dateien geprüft.

---

> **Sicherheitsstatus:** Dieses Programm steuert keine Maschine und ist kein Sicherheitssystem. Was es erzeugt, muss ein Mensch prüfen, bevor etwas an einer Maschine läuft; nichts davon lief auf echter Hardware.


## 📋 Auf einen Blick

| | |
|---|---|
| Version | `0.2.7` |
| Reifegrad | Funktionsfähig |
| Tests | 403 |
| Technologie-Stack | Rust |
| Auf echter Hardware | Nicht erprobt: nichts davon lief an einer Maschine |

**Springe zu:** [Überblick](#-überblick) · [Architektur](#-architektur) · [Schnellstart](#-schnellstart) · [Tests](#-tests) · [Struktur](#-struktur-des-repositorys) · [Verwandte](#-verwandte-projekte)

## 🚦 Projektstatus

Jede Zeile ist ein Teil dieses Repositorys, und die Ampel sagt, wie weit er heute ist. Sie beruht auf dem, was das Repository zeigen kann (Tests, Builds, Läufe), nicht auf dem, was geplant ist.

🟢 Fertig und überprüft · 🟡 Funktioniert, mit bekannten Grenzen · 🟠 Teilweise fertig oder noch nicht überprüft · 🔴 Nicht gemacht oder funktioniert nicht

| Bereich | Stand | Was das hier bedeutet |
|---|---|---|
| Kern | 🟡 | wandelt die Pads einer Pastenlage in Schablonenöffnungen um (verkleinert, gerundet, um die Laserschnittbreite kompensiert und auf Pastenablösung geprüft) und schreibt sie als G-Code oder HP-GL; am Computer mit normalen und beschädigten Eingaben getestet, nicht mit einer Sammlung echter Dateien. |
| Kommandozeile | 🟡 | `eh3d-stencilcam` führt dieselben Funktionen wie die Bibliothek aus und gibt das Ergebnis aus; jeder Fehler kommt als Meldung mit einem Exit-Code ungleich null zurück. |
| Tests | 🟡 | 403 Tests bestehen (`cargo test`), mit Normalfällen, Grenzfällen und beschädigten Eingaben sowie einem simulierten Laser mit einer Verbindung, die Zeilen zufällig (mit Startwert) verliert und beschädigt, Wiederholung, sicherem Halt und Fortsetzung. |
| Sicherheit | 🟡 | Reines sicheres Rust (`forbid(unsafe_code)`): nichts gerät bei den übergebenen Dateien in Panik und ein schlechter Wert ist ein Fehler mit Begründung; keine unabhängige Prüfung. |
| Fenster | 🟠 | Geschrieben (egui, `--features gui`): Pastenebene öffnen oder hineinziehen, Material wählen, Parameter ändern, die Pads und die Schneidbahnen sehen (die Öffnungen, bei denen die Paste hängen bleibt, in Rot), Zoom und Verschieben, exportieren; die Logik ist getestet, aber noch nicht auf einem Bildschirm angesehen. |
| Echte Hardware | 🔴 | Nicht erprobt: nichts davon wurde an einer Maschine ausgeführt. |
| Dokumentation | 🟡 | README in acht Sprachen, das Changelog und die zwei aus `docs/` gezeichneten Bilder. |

## 🎯 Überblick

* **Die Öffnungen** (`src/openings.rs`): Jedes in der Pastenlage geflashte Pad (rechteckig, rund oder oval, in Millimetern, egal in welchen Einheiten die Datei steht) ist eine Öffnung; sie wird um den Prozentsatz des Materials verkleinert, und die Schnittlinie wird um die Schnittbreite des Lasers kleiner, damit das Loch die gewünschte Größe hat. Eine Schablone für die Unterseite kann gespiegelt werden.
* **Die Verhältnisse** (`src/openings.rs`): Das Seitenverhältnis (die kleine Seite durch die Blechdicke, mindestens 1,5) und das Flächenverhältnis (Öffnungsfläche durch Wandfläche, mindestens 0,66) sagen, ob die Paste die Öffnung verlässt; eine durchfallende Öffnung wird mit ihrer Position gemeldet, und `convert` schreibt nichts, bis man sie angesehen hat (oder `--force`).
* **Die Pfade** (`src/output.rs`, `src/profile.rs`): abgerundete Rechtecke, Kreise und Ovale als geschlossene Pfade in der Reihenfolge eines Nächster-zuerst-Wegs; G-Code für einen Laser mit konstanter Leistung, beim Verfahren aus, oder HP-GL mit 40 Einheiten je Millimeter; Profile für Mylar, Kapton und Stahl mit Dicke, Verkleinerung, Eckenradius und Schnittbreite als Startwerten.
* **Eine unvollständige Schablone wird nicht geschrieben:** `convert` verweigert das Schreiben, wenn die Ebene Pads, Leiterbahnen oder Regionen enthält, die keine Öffnungen werden können (eine Region mit Loch oder eine zu lange Kontur und, mit `polygon_openings = no`, ein Polygon, eine Region, die kein Rechteck ist, oder eine Bahn im Winkel), außer mit `--force`. Ohne jede Öffnung schreibt `convert` keine Datei und endet mit 1, auch mit `--force`.
* **Eine womöglich abgeschnittene Ebene wird nicht geschrieben:** `convert` verweigert das Schreiben auch, wenn der Leser bezweifelt, dass die Formen die ganze Ebene sind oder ihre Größe haben (kein Endbefehl, angenommene oder vielleicht Zoll-Einheiten), außer mit `--force`; das Fenster weigert sich ebenso und schreibt nur, wenn das Kästchen zum trotzdem Schreiben angehakt ist.
* **Die Ebene wird aus ihren Bytes gelesen:** `--max-bytes N` verweigert eine Datei über dem Limit (standardmäßig 256 MiB); Text, der nicht UTF-8 ist, wird mit einer Warnung als Latin-1 gelesen. Warnungen und Fehler des Lesers werden mit ihrem stabilen Code ausgegeben, und `--hide CODE[,CODE]` lässt die Meldungen dieser Codes weg; ein Fehler des Lesers zählt als verlorener Teil der Ebene, daher verweigert `convert` ihn außer mit `--force`. Die Öffnungen stammen aus der Lage, wie EH3D-GERBERVIEWER sie zusammensetzt: jede Kopie eines Step-and-Repeat, abgezogene Clear-Polarität, Block-Blenden bei jedem Blitz und Blenden mit ihren Löchern und Ecken. Ein Pad, das ein Loch behält oder eine Form hat, die weder Rechteck noch Kreis noch Langloch ist, ist keine Öffnung, und was nicht zusammengesetzt werden konnte, ist ein Hinweis, daher verweigert `convert` das Schreiben außer mit `--force`. `--arc-tolerance MM` legt fest, wie genau Bögen nachgezeichnet werden, und die Ablehnung einer zu großen Datei erscheint in der Sprache der Einstellung `language` (Standard: die des Systems). Eine Lage mit zwei verschiedenen Einheiten, einem zweiten abweichenden Format oder einem doppelt geschriebenen Wort in einem Block (`units-conflict`, `format-redefined`, `word-repeated`) wird auf dieselbe Weise verweigert, und auch das Fenster zeigt diese Zeilen.
* **Das Fenster warnt vor einer Ebene, der es nicht traut:** Sagt der Leser, dass die Ebene abgeschnitten sein oder andere Einheiten haben kann (kein Endbefehl, angenommene Einheiten, vielleicht Zoll), oder sagt die Datei mit `.FileFunction`, dass sie keine Pastenebene ist, bleibt eine Warnung in der Statusleiste des Fensters; die Schablone wird trotzdem berechnet. `check` beendet eine solche Ebene bereits als nicht schlüssig.
* **Ein Pad, eine Öffnung:** ein Pad, das ein einziger Flash eines Makros aus mehreren Formen zeichnet (etwa das abgerundete Rechteck aus einem Polygon, vier Kreisen und vier Linien), wird zu einer Öffnung vereint, bevor Schrumpfung, Reduktion und Schnittfuge abgezogen werden; die Ecken des Pads folgen mit. Formen eines Flashs, die sich nicht berühren, bleiben getrennte Öffnungen, und zwei Flashs werden nie vereint; eine Vereinigung, die ein Loch lässt, die kein Rechteck, abgerundetes Rechteck, Langloch oder Kreis mit achsparallelen Seiten ist oder die sich nicht sicher bilden lässt, wird gemeldet und nicht geöffnet. `unite_flash_shapes = no` in `stencil.cfg` macht aus jeder Form eine eigene, einzeln verkleinerte Öffnung. Nur mit künstlichen Lagen erprobt.

## 🧩 Rolle in EH3D

EH3D-STENCILCAM ist ein Programm der EH3D Fabrication Suite. Es arbeitet als Bibliothek und Kommandozeile und, mit `--features gui` gebaut, als Fenster im gemeinsamen Aussehen der Suite. Es liest und schreibt einfache Dateien und lässt sich allein oder zwischen den anderen Programmen nutzen.

## 🏛️ Architektur

<p align="center">
  <img src="images/architecture.svg" alt="Architektur von EH3D-STENCILCAM: wer es nutzt, was es enthält und wovon es abhängt" width="100%">
</p>


Wie die Teile dieses Repositorys zusammenpassen: wer es nutzt, was es enthält und wovon es abhängt. Das Bild wird aus `docs/architecture.json` gezeichnet und gegen den Code geprüft.

## 🖼️ Screenshots

<p align="center">
  <img src="images/screens/stencilcam-01-window.png" alt="Das Fenster mit der Beispiel-Pastenlage" width="100%">
</p>

<p align="center"><em>Das Fenster mit der Beispiel-Pastenlage: die Pads, der Schneidpfad jeder Öffnung und die Öffnung, die die Paste nicht löst, mit ihrem Hinweis unten.</em></p>

## ✨ Funktionen

* **Bibliothek und Kommandozeile:** Jeder Befehl von `eh3d-stencilcam` ist eine Funktion der Bibliothek, sodass ein anderes Programm der Suite ihn ohne Prozessstart aufrufen kann.
* **Strenge Kommandozeile:** Eine falsch geschriebene Option (`--powr`) oder ein überzähliges Wort ist ein Fehler, der sie nennt, und wird nicht ignoriert; sonst würde das Programm seine Ausgabe mit den Standardwerten erzeugen.
* **Tests mit beschädigten Eingaben:** Die Tests füttern auch leere Dateien, Datenmüll, riesige Zahlen und abgeschnittene Dateien; keiner darf in Panik geraten.
* **Kein Raten:** Ein unsinniger Wert ist ein Fehler, der sagt welcher und warum, nie ein Ergebnis, das nur richtig aussieht.
* **Das Programm für den Laser wird nie halb geschrieben:** Die G-Code- oder HP-GL-Datei wird in der Kommandozeile und im Fenster in eine temporäre Datei neben der echten geschrieben und darüber umbenannt, sodass ein Abbruch oder eine volle Platte die alte Datei heil lassen und kein Programm, das mitten im Schnitt endet. Bei einem Fehler wird die temporäre Datei entfernt und der Fehler beginnt mit dem Code `file_unwritable` und dem Dateinamen.
* **Kein unsafe-Code:** `#![forbid(unsafe_code)]` in Bibliothek und Programm.
* **Der G-Code trägt den Standardkopf und eine schnellere Reihenfolge:** die Datei beginnt mit Kommentarzeilen für den Erzeuger, die Einheiten und die Ebene mit ihrem SHA-256, ein Rechteck mit scharfen Ecken hat keine wiederholten Punkte, und die Reihenfolge der Schnitte wird mit einem Raster gefunden, sodass hunderttausend Öffnungen in Augenblicken geordnet sind.
* **Eine Wartezeit nach dem Einschalten des Lasers:** `--laser-wait SEKUNDEN` schreibt nach jedem `M3` eine `G4`-Wartezeit, damit der Laser seine Leistung hat, bevor sich der Kopf bewegt (standardmäßig 0: keine Wartezeit); die Tests lesen den G-Code mit dem Leser der Suite wieder ein und finden keine Warnung und keinen Schnitt bei ausgeschaltetem Laser. `--rapid MM_MIN` (oder `rapid_mm_min` in `stencil.cfg`, von 100 bis 100000, standardmäßig 0: keine Schätzung) ist die Geschwindigkeit der Bewegungen bei ausgeschaltetem Laser: `convert` gibt dann die geschätzte Dauer des G-Code-Auftrags aus (Schneiden, Warten auf den Laser und Verfahren; die Beschleunigung der Maschine wird nicht gezählt).
* **Das Material und seine Werte:** `--material mylar|kapton|steel` wählt das Profil, und `--thickness MM`, `--shrink PERCENT`, `--radius MM` und `--kerf MM` ersetzen einen seiner Werte; `--mirror` macht die Schablone der Unterseite.
* **Die Schablone auf dem Blech platzieren:** `--origin X,Y` setzt die linke untere Ecke der Öffnungen auf X,Y und `--bed BREITE,HÖHE` verweigert das Schreiben, wenn der Kopf den Tisch verlassen würde, mit einem Punkt einer Kontur oder, in G-code, mit dem Beginn eines Anlaufs oder dem Ende eines Auslaufs; ohne sie gelten die Koordinaten der Platine unverändert. Das Fenster schreibt das Programm, das `convert` mit denselben Werten schreibt: unter seinen Parametern sind die An- und Ausläufe (auch je Form), die Wartezeit für den Laser, die Durchgänge, der Ursprung und der Tisch, und eine an derselben Stelle wiederholte Öffnung lässt es weg.
* **Ein gerader Ein- und Auslauf bei jedem Schnitt:** Der G-Code beginnt und beendet jede Kontur mit einer Geraden, die innerhalb der Öffnung liegt, auf dem herausfallenden Teil, sodass der Einbrand von Anfang und Ende nie auf der Kante oder dem verbleibenden Blech liegt (standardmäßig je 0,3 mm, `--lead-in MM`, `--lead-out MM` oder `lead_in_mm` und `lead_out_mm` in `stencil.cfg`; 0 schreibt keinen, und das Programm ist das ohne Ein- und Auslauf geschriebene). Die Gerade verlässt den ersten Punkt der Kontur auf der Winkelhalbierenden seiner Ecke und geht nie über die Mitte der Öffnung hinaus. Der Laser bleibt aus, während der Kopf zum Anfang des Einlaufs fährt, wird dort eingeschaltet (und wartet, wenn verlangt) und am Ende des Auslaufs ausgeschaltet. In HP-GL wird kein Ein- oder Auslauf geschrieben.
* **Ein- und Auslauf je nach Form:** Eine runde und eine rechteckige Öffnung können ihren eigenen Ein- und Auslauf haben (`--lead-in-round MM`, `--lead-out-round MM`, `--lead-in-rect MM`, `--lead-out-rect MM` oder `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm` in `stencil.cfg`, von 0 bis 5 mm); ein nicht angegebener ist der allgemeine `--lead-in` bzw. `--lead-out`, und eine Langlochöffnung (Obround) verwendet immer die allgemeinen. Die Zeitschätzung zählt die Längen jeder Form. Siehe `docs/leads-by-form.md`.
* **Was ohne ausdrückliche Anforderung abgelehnt wird:** Eine Ebene, die laut Datei keine Pastenebene ist, eine Zeichnung, die abgeschnitten sein kann oder ihre Einheit nicht nennt, und eine Öffnung innerhalb einer anderen werden ohne `--force` (Kästchen „trotzdem schreiben“ im Fenster) nicht geschrieben, und `check` lässt sie nicht durch; eine untere Pastenebene ohne `--mirror` oder eine obere damit wird gemeldet. Eine Datei, die kein Programm dieses Werkzeugs ist, wird nur mit `--overwrite` ersetzt, eine Lage oder Bohrdatei einer Platine nie. Kästchen und Spiegeln des Fensters gelten nicht für die nächste Ebene weiter.
* **Eine Zeichnung als Eingabe sowie Geschwindigkeit, Laserskala und Durchgänge in `stencil.cfg`:** Eine Datei mit der Endung `.dxf` wird als Zeichnung gelesen (Kreise werden zu runden Öffnungen, geschlossene Rechtecke mit Seiten entlang der Achsen zu rechteckigen; die Einheit der Zeichnung wird gelesen, und jedes andere Element ist ein Hinweis, sodass `convert` nur mit `--force` schreibt); `--feed`, `--smax` und `--passes` (`feed_mm_min`, `smax` und `passes` in der Datei; Standard 600 mm/min, 1000 und ein Durchgang) legen die Schnittgeschwindigkeit, das Ende der Laserleistungsskala und die Zahl der Durchgänge über jede Kontur fest. Nur am Rechner getestet: auf einem Laser wurde nichts geschnitten.
* **Schmale Stege, doppelte Öffnungen und die Paste in `check`:** `--min-web MM` (oder `min_web_mm` in `stencil.cfg`, von 0 bis 5 mm, standardmäßig 0,1, 0 für keine Warnung) warnt in `check` und in `convert` vor zwei Öffnungen, deren Steg (die Folie, die zwischen ihnen bleibt) schmaler ist oder die sich berühren oder überlappen, und hält `convert` nie an; zwei Öffnungen gleicher Form, Größe und Lage sind ein einziges Loch, die zweite wird deshalb mit einem Hinweis weggelassen, statt zweimal geschnitten zu werden; `check` gibt aus, wie viele Öffnungen es je Form gibt und wie viel Paste sie fassen (in Mikrolitern), und `check --json` gibt dies und den Rest des Ergebnisses als ein einziges JSON-Objekt für andere Programme aus. Nur auf einem Computer getestet.
* **Die Folie aus dem Werkzeuglager:** `--sheet-file FOLIEN.csv --sheet NAME` (oder `sheet_file` und `sheet_name` in `stencil.cfg`) nimmt eine Folie aus der Folientabelle, die das Werkzeuglager exportiert (`export-sheets-csv`): ihre Dicke, ihre Verkleinerung jeder Öffnung je Seite, ihre Schnittfuge (eine Schnittfuge von 0 nimmt die Strahlbreite des Lasers von `--crib`) und ihre Verhältnisgrenzen ersetzen die des Materials. Die Spalten werden an ihren Namen gefunden, die Datei wird mit einer Größen- (1 MiB) und einer Zeilengrenze gelesen, jeder Fehler nennt seine Zeile, und die Kommandozeile geht vor der Folie, die Folie vor der Einstellungsdatei. Keine Zahl ist ein Standardwert dieses Programms: eine Grenze von 0 gibt keine. Das Fenster zeigt die gewählte Folie.
* **Eine Zeichnung als Ausgabe:** `convert EBENE AUS.dxf` schreibt die Öffnungen, wie die Schablone sie hat, Kreise und Rechtecke in Millimetern, sodass dasselbe Programm sie wieder einliest; ein Langloch wird abgelehnt, außer `--force` lässt es weg, und eine vorhandene Datei wird nie ersetzt, außer mit `--overwrite` (`--create`, der Standard, lehnt sie ab). Ein Pad mit runden Ecken lässt sich ebenfalls nicht zeichnen und wird wie ein Langloch behandelt. Die Polygone (`polygon_openings`) werden danach als geschlossene Polylinien ihrer Ecken geschrieben, und eine Zeichnung mit einer solchen Polylinie wird wieder als Polygon gelesen.
* **Das Fenster liest `stencil.cfg`, warnt vor schmalen Stegen und zeichnet:** es liest die Einstellungsdatei wie `--config` (die Schaltfläche *Einstellungsdatei...*, eine darauf gezogene `.cfg`-Datei oder `gui --config DATEI`), mit denselben Bereichen und Ablehnungen, der darin genannten Folie und der geschätzten Zeit; es zeigt die Öffnungspaare, deren Steg schmaler als `min_web_mm` ist; und ein Name auf `.dxf` erhält die Zeichnung, die `convert` schreibt, nie über eine vorhandene Datei.
* **Reduktionen, Felder, Nutzen und Vergleich:** `extra_reduction_round_mm`, `extra_reduction_rect_mm`, `extra_reduction_obround_mm` (`--extra-reduction-round`, `-rect`, `-obround`) nehmen an jeder Seite der Öffnungen einer Form mehr oder weniger weg; `windowpane_min_mm`, `windowpane_pane_mm`, `windowpane_web_mm` (`--windowpane-min`, `--windowpane-pane`, `--windowpane-web`) teilen ein großes Rechteck in Felder, damit ein Wärmepad kein einziges Loch ist; `panel_columns`, `panel_rows`, `panel_pitch_x_mm`, `panel_pitch_y_mm` (`--panel CxR`, `--panel-pitch X,Y`) wiederholen die Platine. Alles ist ab Werk aus, steht in `stencil.cfg` und gilt auch für das Fenster. `compare LAYER.gtp STENCIL.dxf` sagt, welche Pads keine Öffnung haben, welche Öffnungen auf keinem Pad liegen oder darüber hinausragen (`compare_tolerance_mm`, `--tolerance`) und wie viel der Padfläche offen ist. Nur auf einem Rechner getestet: es wurde keine Paste gedruckt. Die Platinen eines Nutzens lassen sich drehen: `panel_turn_deg` (`--panel-turn`), `panel_turn_every` (`--panel-turn-every`: all, columns, rows, checker) und `panel_turn_center_x_mm`, `panel_turn_center_y_mm` (`--panel-turn-center X,Y`). Das Fenster hat für jeden dieser Werte ein Feld, und die Prüfung schmaler Stege umfasst auch Polygone. `compare` endet auch mit 1, wenn ein Pad weniger geöffnet ist als `compare_min_open_percent` (Vorgabe 40, 0 ohne Minimum). Die Ausgabe von `convert` richtet sich nach der Endung: `.nc`, `.ngc`, `.gcode`, `.gc`, `.tap`, `.cnc`, `.txt` oder keine für G-Code, `.plt`, `.hpgl`, `.hp` oder `.hgl` für einen Plot und `.dxf` für eine Zeichnung; jede andere wird abgelehnt.

## 🔒 Sicherheit und Schutz

| Bedrohung | Schutz |
|---|---|
| Eine beschädigte, abgeschnittene oder leere Datei | keine Panik: die Tests schneiden gültige Eingaben an jeder Stelle ab und füttern Datenmüll |
| Eine unsinnige Zahl (negativ, nicht endlich, absurd groß) | wird mit einem Fehler abgelehnt, der den Wert nennt; nichts wird zu etwas Plausiblem gerundet |
| Unsichere Speichernutzung | reines sicheres Rust mit `forbid(unsafe_code)` |

**Was nicht abgesichert ist:** Ein fehlerfrei erzeugtes Ergebnis ist kein geprüftes Ergebnis. Nichts hier kennt die Grenzen einer Maschine, und das Programm hatte keine unabhängige Prüfung. Eine Schwachstelle bitte privat melden (siehe [SECURITY.md](SECURITY.md)).

## 🔌 Schnittstellen

Die Bibliothek ist `eh3d_stencilcam` (`use eh3d_stencilcam::...`); die Kommandozeile ist `eh3d-stencilcam`. Die Befehle sind diese; jeder gibt sein Ergebnis auf der Standardausgabe aus und meldet einen Fehler auf der Fehlerausgabe mit einem Exit-Code ungleich null. Nichts geht über das Netzwerk, außer der Servermodus wird verlangt (siehe Konfiguration).

Die einzige weitere Verbindung ist der Hinweis des Fensters auf neue Versionen (**Über neue Versionen informieren**, aus, bis Sie ihn einschalten): höchstens einmal am Tag fragt er bei GitHub nach der neuesten Veröffentlichung und prüft deren signierten Datensatz; er lädt und installiert nichts und sendet nichts über Sie oder Ihre Dateien.

```text
eh3d-stencilcam convert LAYER.gtp|DRAWING.dxf OUT.nc|OUT.plt|OUT.dxf [--material mylar|kapton|steel] [--thickness MM] [--shrink PERCENT] [--radius MM]
                [--kerf MM | --crib FILE.csv --crib-laser NAME] [--sheet-file SHEETS.csv --sheet NAME] [--feed 600] [--smax 1000] [--passes 1] [--laser-wait SECONDS] [--lead-in MM] [--lead-out MM]
                [--lead-in-round MM] [--lead-out-round MM] [--lead-in-rect MM] [--lead-out-rect MM] [--rapid MM_MIN] [--origin X,Y] [--bed WIDTH,HEIGHT] [--config FILE] [--mirror] [--force] [--create | --overwrite] [--to-server]
eh3d-stencilcam check LAYER.gtp|DRAWING.dxf [--material ...] [--thickness MM] [--shrink PERCENT] [--min-web MM] [--sheet-file SHEETS.csv --sheet NAME] [--min-aspect N] [--min-area N] [--region-fit PERCENT] [--json [--to-server]]
eh3d-stencilcam project info FILE.eh3d
eh3d-stencilcam project convert FILE.eh3d [--layer NAME] [--plt] [options of convert]
eh3d-stencilcam config
eh3d-stencilcam server [status] [--config FILE]
eh3d-stencilcam [gui] [LAYER.gtp]
eh3d-stencilcam gui [FILE...] --shot OUT.png [--size WxH] [--theme forge|dark|light] [--wait N] [--lang CODE] [--replace]
convert and check also take [--max-bytes N] [--hide CODE[,CODE]] [--arc-tolerance MM] [--polygons | --no-polygons]
eh3d-stencilcam compare LAYER.gtp STENCIL.dxf [--tolerance MM] [--panel CxR --panel-pitch X,Y] [--mirror] [--json]
convert and check also take [--extra-reduction-round|rect|obround MM] [--windowpane-min MM] [--windowpane-pane MM] [--windowpane-web MM] [--panel CxR] [--panel-pitch X,Y] [--panel-turn DEG] [--panel-turn-every WHICH] [--panel-turn-center X,Y]
```

**Das Projekt der Suite.** Eine `.eh3d`-Datei hat einen Zweig je Programm. `project info DATEI.eh3d` zeigt die Ebenen des Auftrags (Zweig `manufacturing/`, ein `.eh3dproj`-Paket) und die im Projekt gespeicherten Schablonen; `project convert DATEI.eh3d [--layer NAME] [--plt]` macht aus jeder Pastenebene des Auftrags (oder der genannten) eine Schablone, mit denselben Optionen und Ablehnungen wie `convert`, und speichert sie nur im Zweig `stencilcam/`, mit einer Kopie der Ebene und dem Inhalt des Zweigs, aus dem sie stammt. Ändert sich der Auftrag danach, meldet `project info`, dass die Schablonen veraltet sind, und endet mit 1. Im Fenster öffnet eine hineingezogene `.eh3d`-Datei die Pastenebenen ihres Auftrags (Ober- und Unterseite werden aus einer Liste gewählt), die Schablone wird ins Projekt gespeichert, und eine Folientabelle (`.csv`, hineingezogen oder über ihre Schaltfläche geöffnet) bietet ihre Folien in einer Liste an. Würde das Speichern eine Signatur des Projekts oder seines Zweigs entfernen, fragt das Fenster vorher und schreibt ohne Zustimmung nichts. Das Fenster überschreibt kein Projekt, das ein anderes Programm gespeichert hat, seit es dort geöffnet oder gespeichert wurde, auch nicht, wenn es während einer offenen Frage gespeichert wurde: Es sagt es und bietet an, das Projekt neu zu lesen (mit derselben Ebene, wenn der Auftrag sie noch hat), eine Kopie unter anderem Namen mit der Schablone darin zu speichern oder zu schließen. Auch der Befehl `project convert` prüft das: Speichert ein anderes Programm das Projekt, während die Schablonen entstehen, wird nichts darüber geschrieben.

## ⚙️ Konfiguration

Eine kleine Einstellungsdatei, `stencil.cfg` (`Schlüssel = Wert`, eine pro Zeile, `#` beginnt einen Kommentar), enthält, was sich einzustellen lohnt: `lead_in_mm` und `lead_out_mm`, die Länge des geraden Einlaufs vor jeder Kontur und des Auslaufs danach (standardmäßig 0,3 mm, von 0 bis 5; 0 schreibt keinen), und `laser_wait_s`, die Wartezeit nach dem Einschalten des Lasers (standardmäßig 0, bis 60). `eh3d-stencilcam config` gibt die Datei mit allen Standardwerten aus (`examples/stencil.cfg` ist diese Datei), und `--config DATEI` liest eine; `--lead-in MM`, `--lead-out MM` und `--laser-wait SEKUNDEN` geben dieselben Einstellungen auf der Kommandozeile an und gehen der Datei vor. Ein unbekannter, doppelter oder außerhalb seines Bereichs liegender Schlüssel ist ein Fehler, der seine Zeile nennt. Der Rest wird als Argumente der Kommandozeile angegeben (siehe Schnittstellen), und jeder Standardwert steht in der Hilfe des Befehls (`eh3d-stencilcam help`). Die festen Grenzen stehen als benannte Konstanten im Code und sind durch Tests abgedeckt. `lead_in_round_mm`, `lead_out_round_mm`, `lead_in_rect_mm`, `lead_out_rect_mm` (mit den Optionen `--lead-in-round`, `--lead-out-round`, `--lead-in-rect` und `--lead-out-rect`) geben Ein- und Auslauf der runden und der rechteckigen Öffnungen an; in der Datei stehen sie als Kommentare, und wenn sie nicht angegeben sind, gelten die allgemeinen `lead_in_mm` und `lead_out_mm`. `min_web_mm` (mit `--min-web`) ist der schmalste Steg zwischen zwei Öffnungen, vor dem nicht gewarnt wird (standardmäßig 0,1 mm, von 0 bis 5; 0 gibt keine Warnung). `min_aspect` und `min_area` (mit `--min-aspect` und `--min-area`) sind die Verhältnisgrenzen, unter denen eine Öffnung die Paste nicht freigibt (standardmäßig 1,5 und 0,66), und `region_fit_percent` (mit `--region-fit`, standardmäßig 0, bis 20) öffnet eine Region, die ihr Rechteck fast ausfüllt, etwa ein Pad mit abgeschnittenen Ecken, als dieses Rechteck. `--crib DATEI.csv --crib-laser NAME` nimmt die Schnittfuge von einem Laserwerkzeug aus dem CSV, das die Werkzeugverwaltung exportiert. Eine Prüfung, die nicht besteht, endet mit dem Code 1, und ein Fehler in dem, was verlangt wurde (ein unbekannter Befehl, eine unbekannte Option oder Einstellung, ein unsinniger Wert oder etwas, das fehlt), mit dem Code 2. `compose_layers` (yes), `step_repeat_max_commands` (1000000), `compose_max_items` (1000000) und `compose_max_cuts` (100000) legen fest, wie eine Lage vor dem Erzeugen der Öffnungen zusammengesetzt wird; mit `compose_layers = no` oder jenseits einer Grenze ist das Nichtgezeichnete ein Hinweis. `unite_flash_shapes` (yes) vereint die Formen eines Flashs eines Makros zu einer Öffnung, bevor diese verkleinert wird. `polygon_openings` (yes, mit `--polygons` und `--no-polygons`) öffnet eine Region, die kein Rechteck ist, und eine schräge Leiterbahn entlang ihrer Kontur, mit scharfen Ecken; `check` misst ihre Pastenverhältnisse mit schmalster Breite, Fläche und Rand, das Fenster zeigt und schneidet sie, und `convert` schreibt sie als G-Code, HP-GL oder als Zeichnung (eine geschlossene Polylinie ihrer Ecken). `polygon_openings = no` lässt sie weg und sagt es. `check` ist auch dann nicht schlüssig und endet mit 1, wenn es nichts findet, aber einen Teil der Ebene nicht prüfen konnte (eine Form, die keine Öffnung werden kann, Fehler des Lesers, eine möglicherweise abgeschnittene Datei oder andere Einheiten, gar keine Öffnung): Das ist nicht bestanden. `inconclusive_exit_zero = yes` beendet eine solche Prüfung mit 0, und die Ausgabe sagt es weiterhin.

**Servermodus.** `convert --to-server` legt den soeben geschriebenen G-Code (oder den HP-GL-Plot) als Artefakt auf dem EH3D-Server ab, mit den Werten, mit denen geschnitten wurde, und `check --json --to-server` legt das Ergebnis der Prüfung ab, damit die anderen Programme der Suite sie dort finden. Die Verbindung ist der eine Client der Suite (`eh3d-serverclient` aus EH3D-COMMON); ihre Schlüssel stehen in der Einstellungsdatei: `server_address` (`host:port`; leer bedeutet aus), `server_token` (nur schreibbar, wird nie angezeigt), `server_machine`, `server_timeout_s` (1 bis 120, Standard 15), `server_retries` (0 bis 5, Standard 2), `server_mdns` (Standard `off`) und `server_max_answer_mib` (1 bis 256, Standard 8). Die Ablehnungen des Servers werden anhand ihres Codes in der Sprache der Einstellung `language` erklärt (Standard `auto`, die des Systems, oder `en`, `es`, `de`, `fr`, `it`, `ja`, `zh`, `pt`); sie bestimmt auch die Sprache der übersetzten Ablehnungen des Befehls und die des Fensters, wenn die Datei gelesen wird. Unter Windows sollte sie gewählt werden, weil das System meist keine angibt. `eh3d-stencilcam server status --config FILE` zeigt die Einstellungen (das Token als `***`) und die Antwort des Servers. Ohne Adresse wird nichts gesendet, und die lokale Arbeit hängt nie vom Server ab.

## 🚀 Schnellstart

Sie brauchen eine stabile Rust-Toolchain (1.89 oder neuer).

```bash
cargo build --release
cargo test
cargo run --release -- check examples/paste.gtp
cargo run --release --features gui   # the window
cargo run --release --features gui -- --shot screen.png examples/paste.gtp   # a picture of the window
```

Um ein Bild des Fensters aufzunehmen, ohne es von Hand zu öffnen, starten Sie es mit `--shot DATEI.png` (auch `--size WxH`, `--theme forge|dark|light`, `--wait N`, `--lang CODE`, `--open FILE`, `--replace`): Es öffnet sich in dieser Größe, speichert das PNG, behält keine Einstellungen und schließt sich selbst (Exit-Code 0, wenn die Datei geschrieben wurde, 1, wenn nicht, 2 bei falschen Argumenten).

## 🧪 Tests

Die Suite hat 403 Tests (`cargo test`, in der CI unter Windows und Linux). Sie prüfen Normalfälle, Grenzfälle und beschädigte Eingaben: leere Dateien, Datenmüll und abgeschnittene Dateien lösen nie eine Panik aus. Die CI führt außerdem `cargo fmt --check`, `cargo clippy` mit Warnungen als Fehlern und `python -I tools/ci_validate.py` aus.

## 🏗️ Build und Veröffentlichung

Die Version steht in `Cargo.toml` und in `eh3d.project.json`; jede Version hat ihren Eintrag in [CHANGELOG.md](CHANGELOG.md). `build.bat` / `build.sh` bauen das Programm, `test.bat` / `test.sh` führen die Tests aus und `run.bat` / `run.sh` starten es mit einem Beispiel. Releases erscheinen auf GitHub.

### Downloads

Jede Version enthält das Programm mit seinem Fenster für Windows (64 und 32 Bit) und Linux (64 Bit) als `<Name>-<Version>-<System>.zip` (Windows) oder `.tar.gz` mit dem Programm, der Lizenz, der Readme, dem Symbol und den Beispielen. Die Dateien werden von GitHub Actions gebaut, stehen mit ihrem SHA-256 in `eh3d-release.json` und sind mit dem EH3D-Schlüssel signiert. Um einen Download zu prüfen, vergleiche seinen Hash mit der danebenliegenden `.sha256`-Datei (`sha256sum -c`) und prüfe die Signatur mit der danebenliegenden `.sig`-Datei (`ssh-keygen -Y verify`). Jede Version hat außerdem eine Datei `SHA256SUMS` mit dem SHA-256 aller ihrer Dateien (`sha256sum -c --ignore-missing SHA256SUMS`); Versionen, die vor der Einführung dieser Datei veröffentlicht wurden, haben sie nicht.

## 📂 Struktur des Repositorys

<p align="center">
  <img src="images/repository-structure.svg" alt="Struktur des Repositorys EH3D-STENCILCAM" width="100%">
</p>

<details>
<summary>Textversion des Baums</summary>

```text
EH3D-STENCILCAM/
├── src/
│   ├── cli_args.rs                              die Argumente der Kommandozeile, dieselbe Datei in jedem kleinen Werkzeug
│   ├── compare.rs                               eine Öffnungszeichnung gegen die Pastenlage
│   ├── config.rs                                die Einstellungsdatei: Ein- und Auslauf der Schnitte und die Laser-Wartezeit
│   ├── crib.rs                                  die Schnittfuge des Lasers und die Folien aus den CSV-Tabellen
│   ├── dxf_in.rs                                liest eine Zeichnung (DXF): Kreise und Rechtecke werden zu Öffnungen, der Rest ist ein Hinweis
│   ├── dxf_out.rs                               schreibt die Öffnungen als Zeichnung (DXF) aus Kreisen und Rechtecken
│   ├── eh3dfile.rs                              das .eh3d-Projekt: Pastenebenen des Auftrags hinein, Schablonen in den eigenen Zweig
│   ├── gui.rs                                   das Fenster (egui, mit dem Feature gui): zeichnet den Zustand und gibt weiter, was die Person tut
│   ├── lang.rs                                  die Wörter des Fensters in den acht Sprachen
│   ├── layer.rs                                 liest eine Ebene aus Bytes und zeigt die Meldungen des Lesers nach ihrem Code
│   ├── layout.rs                                Reduktion je Form, Felder und Nutzen
│   ├── lib.rs                                   die Bibliothek: was jeder Befehl nutzt
│   ├── main.rs                                  die Kommandozeile
│   ├── openings.rs                              ein Teil der Logik
│   ├── output.rs                                ein Teil der Logik
│   ├── polygon.rs                               Öffnungen, die einem Polygon oder einer schrägen Leiterbahn folgen
│   ├── profile.rs                               ein Teil der Logik
│   ├── reasons.rs                               die Gründe einer Ablehnung in der Sprache des Fensters
│   ├── server.rs                                der Servermodus: das Ergebnis des Programms wird als Artefakt auf dem EH3D-Server abgelegt
│   ├── sim.rs                                   ein simulierter Laser samt Verbindung: Zeilenverlust, Wiederholung, sicherer Halt, Fortsetzung
│   ├── unite.rs                                 vereint die Formen eines Makro-Flashs zu einem Pad
│   └── window.rs                                der Zustand des Fensters ohne Bildschirm: Ebene, Material, Parameter, Schnitte, Export und Status
├── tests/
│   ├── fuzz.rs                                  Tests mit festem Startwert: beschädigte Dateien, Abschnitte und seltsame Zahlen
│   ├── dxf.rs                                   Tests der DXF-Zeichnung, der Geschwindigkeit, der Laserskala und der Durchgänge des Schnitts
│   ├── estimate.rs                              Tests der geschätzten Dauer eines Auftrags und der Eilgangsgeschwindigkeit der Einstellungen
│   ├── lead_forms.rs                            Tests von Ein- und Auslauf je nach Form der Öffnung und ihrer Einstellungen
│   ├── layout.rs                                Reduktion je Form, Felder, Nutzen, Vergleich und Hilfe
│   ├── panel_turn.rs                            gedrehte Platinen eines Nutzens, Stege der Polygone und die Aufteilung im Fenster
│   ├── leads.rs                                 Tests des geraden Ein- und Auslaufs der Schnitte und der Einstellungsdatei
│   ├── reading.rs                               Tests zum Lesen von Dateien: Größenlimit, Text ohne UTF-8, Meldungen nach Code
│   ├── readme.rs                                Tests, die ausführen, was README und run-Skripte versprechen
│   ├── stencil.rs                               Tests von Bibliothek und Kommandozeile
│   ├── strict.rs                                Tests der Kommandozeile: Optionen und Wörter, die sie nicht kennt
│   ├── atomic_write.rs                          Tests des Schreibens über eine temporäre Datei, die umbenannt wird
│   ├── window_cli.rs                            Tests, dass ein Build ohne das Feature gui eine reine Kommandozeile bleibt
│   ├── window_config.rs                         Tests, die Fenster und Befehl vergleichen: Einstellungen, Stege, Zeichnung
│   ├── reqs.rs                                  Tests des Anforderungsregisters
│   ├── shape_open.rs                            Tests der Öffnungen aus Makro-Pads, Regionen und Bahnen entlang einer Achse
│   ├── ratio_limits.rs                          Tests der Verhältnisgrenzen, ihrer Begründungen und des Exit-Codes 1
│   ├── crib_kerf.rs                             Tests der Schnittfuge aus dem Werkzeug-CSV, seiner Grenzen und beschädigter Tabellen
│   ├── sheets.rs                                Tests der Folien aus der Werkzeugverwaltung: Leser, Optionen, Einstellungen, Fenster
│   ├── dxf_out.rs                               Tests der Zeichnung der Öffnungen: Rücklesen, nie über eine Datei
│   ├── project.rs                               Tests des Projekts: Zweige, Veraltetes, Befehlszeile, Fenster und Folien
│   ├── unite.rs                                 Tests der Pads aus mehreren Formen als eine Öffnung
│   ├── cli.rs                                   Tests der Kommandozeile: was abgelehnt wird, was geschrieben wird und die Exit-Codes
│   ├── generated_gcode.rs                       Tests, die den geschriebenen G-Code zurücklesen und streng durchlaufen
│   ├── more.rs                                  weitere Tests: die Materialien, das Lesen einer Lage und die Schnitte
│   ├── placement.rs                             Tests von `--origin` und `--bed`: wo die Schablone auf dem Blech liegt
│   ├── polygon.rs                               Tests der Öffnungen, die einem Polygon oder einer schrägen Bahn folgen
│   ├── private_corpus.rs                        Tests der Leser mit einer privaten Sammlung von Beispieldateien, die EH3D_CORPUS nennt
│   ├── open_items.rs                            Tests abgelehnter Ausgaben und Werte, gezählter Hinweise, ovaler Paste und kaum offener Pads
│   ├── webs.rs                                  Tests der Stege zwischen Öffnungen, wiederholter Öffnungen, der Pastenmenge und von `check --json`
│   └── window_program.rs                        Tests, dass das Fenster mit denselben Werten dasselbe Programm schreibt wie `convert`
├── examples/
│   ├── paste.gtp                                ein Beispiel zum Ausprobieren
│   ├── paste.dxf                                dieselben Pads als Zeichnung (DXF)
│   └── stencil.cfg                              die Einstellungsdatei mit allen Standardwerten, wie `eh3d-stencilcam config` sie ausgibt
├── docs/
│   ├── NOT_YET.md                               gute Ideen außerhalb dieser Version, mit Grund und Zeitpunkt
│   ├── REQUIREMENTS.md                          das Register der Anforderungen: Stand, Nachweis und Test jeder einzelnen
│   ├── SCOPE.md                                 wofür es da ist, was es nicht tut und was es nie entscheidet
│   ├── STATUS.md                                was es gibt, was fehlt und was offen ist
│   ├── THREAT_MODEL.md                          das Bedrohungsmodell: was geschützt wird, wem nicht getraut wird
│   ├── leads-by-form.md                         Ein- und Auslauf je nach Form, mit berechneten Werten
│   ├── architecture.json                        Daten des Architektur-Bildes
│   ├── structure.json                           Daten des Struktur-Bildes
│   └── THIRD_PARTY_NOTICES                      die Hinweise zu Drittanbietern: die Crates, mit denen das Programm gebaut wird, und ihre Lizenzen
├── tools/                                       CI-Prüfung, README-Prüfung und die Bildwerkzeuge
├── images/                                      Banner und die Bilder von Architektur und Repository-Struktur
├── .github/                                     CI- und Release-Workflows, Vorlagen für Issues und Pull Requests
├── eh3d.project.json                            Manifest: Version, Rolle, Reifegrad und Build-Befehl
├── Cargo.toml Cargo.lock                        der Workspace und seine festgelegten Abhängigkeiten
├── rust-toolchain.toml                          die festgelegte Rust-Toolchain
├── CHANGELOG.md                                 was sich in jeder Version geändert hat
├── AGENTS.md                                    die Regeln für alle, die das Repository ändern
├── SECURITY.md SUPPORT.md                       Schwachstellen melden und Fragen stellen
└── CONTRIBUTING.md CODE_OF_CONDUCT.md LICENSE   Mitwirken, Verhaltenskodex und Lizenz
```

</details>

## 🗺️ Roadmap und bekannte Grenzen

**Bekannte Grenzen heute**

* Das Fenster wurde noch auf keinem Bildschirm angesehen und zeigt die Verhältnisse jeder Öffnung nicht an: das tut `check`.
* Es wurde weder an einer Maschine noch mit einer Sammlung echter Dateien erprobt und hatte keine unabhängige Prüfung.
* Ein Pad mit Loch wird keine Öffnung (ein Hinweis sagt warum), ein Polygon wird mit scharfen Ecken geschnitten (sein Steg zu anderen Öffnungen wird gemessen), die Materialprofile sind Startwerte, und ein mehrfaches Schneiden in Durchgängen für ein Stahlblech gibt es nicht.

**Als Nächstes**

* Mit einer echten Pastenlage und einem Laser ausprobieren.
* Das Fenster auf einem Bildschirm ansehen und vervollständigen: eine Ansicht der Pastenverhältnisse jeder Öffnung.
* Mit echten Dateien und den anderen Programmen der Suite ausprobieren.

## 🌍 Sprachen

README und Texte gibt es auf Englisch, Spanisch, Französisch, Italienisch, Deutsch, Chinesisch, Japanisch und europäischem Portugiesisch.

## 🔗 Verwandte Projekte

* [EH3D-CORE-LIBS](https://github.com/JuanenRac/EH3D-CORE-LIBS): die Leser für Gerber, Excellon und G-Code
* [EH3D-PHOENIX-LASER](https://github.com/JuanenRac/EH3D-PHOENIX-LASER): Lasergravur und Laserschneiden
* [EH3D-GERBERVIEWER](https://github.com/JuanenRac/EH3D-GERBERVIEWER): der Betrachter für Gerber-Lagen
* [EH3D-TOOL-MANAGER](https://github.com/JuanenRac/EH3D-TOOL-MANAGER): das Werkzeuglager der CAM-Programme
* [EH3D-CAM-DEBUGGER](https://github.com/JuanenRac/EH3D-CAM-DEBUGGER): die Prüfung von G-Code, bevor er eine Maschine erreicht

## 📚 Dokumentation

* [Changelog](CHANGELOG.md)
* [Umfang](docs/SCOPE.md): wofür das Programm da ist, was es nicht tut und was es nie entscheidet.
* [Anforderungen](docs/REQUIREMENTS.md): das Register der Fähigkeiten, der Stand jeder einzelnen und der Test, der sie zeigt.
* [Stand](docs/STATUS.md): was es gibt, was fehlt und was noch offen ist.
* [Bedrohungsmodell](docs/THREAT_MODEL.md): was das Programm schützt, wem es nicht traut und was offen bleibt.
* [Noch nicht](docs/NOT_YET.md): gute Ideen, die in dieser Version fehlen.
* [Regeln für Änderungen am Repository](AGENTS.md): die Regeln für alle, die das Repository ändern.
* [Architektur- und Strukturdaten](docs/architecture.json): die Daten, aus denen die beiden Bilder gezeichnet werden.
* [Hinweise zu Drittanbietern](docs/THIRD_PARTY_NOTICES): die Crates, mit denen das Programm gebaut wird, ihre Lizenzen und Urheberrechtshinweise.

## 🤝 Mitwirken und Community

* Vor einem Pull Request `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` und `python -I tools/ci_validate.py` ausführen: alles muss bestehen. Siehe [CONTRIBUTING.md](CONTRIBUTING.md) und den [Verhaltenskodex](CODE_OF_CONDUCT.md).
* Die README gibt es in acht Sprachen: Eine Textänderung erfolgt in allen acht Dateien, und die zwei Bilder werden aus `docs/architecture.json` und `docs/structure.json` mit `tools/make_architecture.py` und `tools/make_structure.py` gezeichnet.
* Eine Schwachstelle privat melden: [SECURITY.md](SECURITY.md). Fragen, Ideen und Berichte: electrohobby3d@gmail.com ([SUPPORT.md](SUPPORT.md)).

## 👤 AUTOR

**JuanenRac (Electro Hobby 3D)** · electrohobby3d@gmail.com

## 📜 LIZENZ

Software: GPL-3.0-or-later. Siehe [LICENSE](LICENSE). Die Hardware-Entwürfe der Suite verwenden die CERN OHL-S.
