# Entscheidungsprotokoll

Hier stehen alle Entscheidungen, die bei der Umsetzung ohne Rückfrage getroffen wurden, jeweils mit Begründung. Was sich als falsch herausstellt, kann geändert werden – bitte dann hier nachtragen.

Stand: 05.12.2026, Version 0.1.0 (Ergänzungen aus dem Vergleich mit dem alten Visual PDF Splitter: A14–A19, E8–E11, G1–G4; Stapel anfügen, einklappen und ziehen: A20–A23)

## Technik

| # | Entscheidung | Begründung |
| --- | --- | --- |
| T1 | Oberfläche in **QML (Qt Quick Controls)** über **cxx-qt 0.10**, nicht Qt Widgets | cxx-qt ist die gepflegte Rust-Anbindung an Qt 6 und unterstützt QML direkt. QML erlaubt die geforderte gestaltete Oberfläche mit Hell- und Dunkelmodus deutlich einfacher als Widgets. |
| T2 | **Desktop-Stil** des Systems: auf KDE Breeze (`org.kde.desktop`, von der KDE-Plattformintegration gewählt), sonst Qt-Fusion mit der Systempalette; dazu `QApplication`, damit Qt Widgets und die nativen KDE-Dialoge zur Verfügung stehen | Sortex fügt sich ins System ein: Menüs, Dialoge und Tastenkürzel sehen aus wie in anderen KDE-Programmen. Hell/Dunkel lässt sich weiter erzwingen (überschreibt nur die Palette, `qml/SxTheme.qml`, und dieselben Farben für die Dialoge). Vorher Material mit eigener Palette: sah fremd aus, und ohne `QApplication` fiel Qt auf den QML-Dateidialog zurück. |
| T3 | „Wie KDE Plasma“ erkennt Dunkel über `Qt.styleHints.colorScheme` (ab Qt 6.5), sonst über die Helligkeit der Systempalette | Kubuntu 26.04 bringt ein neueres Qt mit, gebaut und getestet wurde zusätzlich gegen Qt 6.4. |
| T4 | Farben als normales Objekt `sx` in `Main.qml`, nicht als QML-Singleton | Ein QML-Singleton wurde mit cxx-qt unter Qt 6.4 nicht erzeugt. Die anderen Dateien erreichen `sx` über die Kontextkette. |
| T5 | PDF-Darstellung und Texterkennung mit **MuPDF** (Crate `mupdf`, im Build mitkompiliert) | Liefert Rendering, OCR-Textlage mit Zeichenpositionen und Metadaten in einem, ohne Laufzeitabhängigkeit. |
| T6 | Lizenz **AGPL-3.0-or-later** | MuPDF steht unter AGPL; ein Programm, das es einbindet, muss ebenfalls AGPL sein. Für die private Nutzung ohne Einschränkung. |
| T7 | Export mit **lopdf**: Seiten werden objektweise kopiert, nicht neu gerendert | Die Scanqualität und die OCR-Textlage bleiben unverändert, die Dateien bleiben klein. |
| T8 | Drehung beim Export über `/Rotate` der Seite | Verlustfrei; Paperless und alle Betrachter beachten es. |
| T9 | Ein Programm (`sortex`) mit Kern-Bibliothek `sortex-core` ohne Qt | Logik ist ohne Oberfläche testbar (`cargo test -p sortex-core`). |
| T10 | HTTP mit `ureq`, für Paperless **ohne Proxy** | Paperless ist nur im Heimnetz erreichbar; ein gesetzter System-Proxy würde die Verbindung sonst stören. Die Update-Prüfung nutzt den System-Proxy. |
| T11 | Token im Schlüsselbund über das Crate `keyring` (Secret Service → KWallet; Keychain/Credential Manager auf anderen Systemen) | Plasma 6 stellt KWallet als Secret Service bereit. Ist kein Schlüsselbund erreichbar, gilt der Token nur bis zum Beenden – er wird nie in eine Datei geschrieben. |
| T12 | Einstellungen in `~/.config/sortex/settings.json`, Sicherung und Keyword-Zwischenspeicher in `~/.local/share/sortex/`, Vorschaubilder in `~/.cache/sortex/` | XDG-Standard. Zum Testen per `SORTEX_CONFIG_DIR`, `SORTEX_DATA_DIR`, `SORTEX_CACHE_DIR` und `SORTEX_TOKEN` überschreibbar. |
| T13 | Tastenkürzel als `Shortcut`-Elemente, Einzeltasten (F, S, X, R, D, N) direkt in der Tabelle | `Action.shortcut` löste unter Qt 6.4 nicht zuverlässig aus; Einzeltasten dürfen beim Tippen in Zellen nicht greifen. |
| T14 | Seitenwechsel in der Hauptansicht ≤ 100 ms: Hintergrund-Worker rendern die großen Bilder der Nachbarseiten vorab (jeder Seitenwechsel ersetzt die Warteschlange), `PageViewer` hält die decodierten Bilder der Nachbarn in einem Pool aus 7 `Image`-Elementen und zeigt bis zum scharfen Bild sofort das Vorschaubild. PNGs werden mit dem Crate `png` und schneller Kompression geschrieben | Rendern (~130 ms) und MuPDFs PNG-Kompression (~130 ms) lagen vorher bei jedem Wechsel im Weg. Mit Vorabrendern und -decodieren dauert ↓/↑ wenige Millisekunden; nur bei einem Sprung zu einer nie angezeigten Seite kommt das scharfe Bild nach dem Vorschaubild. Die großen Bilder im Cache werden dafür etwa 45 % größer. |
| T15 | **Alle Dialoge sind Qt-Widgets-Fenster** (`cpp/nativedialogs.cpp`, in QML das Singleton `NativeDialogs`): `QFileDialog` für Dateien und Verzeichnisse, `QMessageBox` für Rückfragen, Keywords, Wiederherstellen und „Export prüfen“, sonst `QDialog` mit `QFormLayout`/`QGroupBox`, `QTreeWidget`, `QDateEdit` und `QDialogButtonBox`. Sie öffnen nicht blockierend und rufen eine JavaScript-Funktion zurück | Vorgabe von Torsten (06.12.2026): Dialoge sollen nativ nach Qt aussehen. QML-Popups wurden in das Hauptfenster gezeichnet (ohne Fensterrahmen, abgedunkelter Hintergrund). Ohne verschachtelte Ereignisschleife kann das Rust-Backend nicht während eines offenen Dialogs erneut betreten werden. Das Scan-Datum nimmt ein `QDateEdit`; ohne Vorschlag steht dort das heutige Datum. |

## Aufteilen und Taggen

| # | Entscheidung | Begründung |
| --- | --- | --- |
| A1 | Stapel werden standardmäßig nach **Dateiname** sortiert, im Abschnittskopf oder mit Strg+Alt+↑/↓ umsortierbar | Scanner benennen Dateien meist mit Zeitstempel; so stimmt die Reihenfolge fast immer. |
| A2 | Nicht eingeordnete Seiten zeigen „Folge?“ in Grau | Sie werden beim Export Folgeseiten, sind aber noch nicht bewusst bestätigt. |
| A3 | **Leerseiten**: Papierfarbe = Median aller Pixel, „Tinte“ = Pixel mit mehr als 60 Farbstufen Abstand, 4 % Rand ignoriert; leer, wenn der Tintenanteil unter der Schwelle liegt **und** die Textlage weniger als 8 Buchstaben hat | Funktioniert auch auf farbigem Papier. Schwellen je Stufe 1–10: 0,02 % … 1,2 %, Standard 5 = 0,15 %. Eine Seite mit nur einer Unterschrift (≈ 0,2 %) bleibt damit erhalten. |
| A4 | Erkannte Leerseiten werden nur vorbelegt, wenn die Seite noch nicht eingeordnet ist | Beim Laden einer gespeicherten Beschreibung wird nichts überschrieben. |
| A5 | **Drehungserkennung** über die Schreibrichtung der OCR-Zeilen; Vorschlag nur bei mindestens 20 Buchstaben und 70 % Übereinstimmung | Vermeidet Fehlalarme auf Seiten mit wenig Text. Der Vorschlag wird nie automatisch übernommen (D bzw. Strg+D). |
| A6 | **Datumsvorschläge** aus dem Text der ersten Seite: `TT.MM.JJJJ`, `T.M.JJ`, `TT/MM/JJJJ`, `JJJJ-MM-TT`, `1. Dezember 2025` (auch Abkürzungen); nur Jahre 1950 bis heute + 2; Reihenfolge wie im Text | Deckt deutsche Briefe und Rechnungen ab, filtert Versions- und Kundennummern aus. |
| A7 | Datumseingabe akzeptiert `05.12.2026`, `5.12.26`, `5.12.` (aktuelles Jahr), `2026-12-05`, `20261205`, `05122026` | Schnelle Eingabe ohne Formatzwang. Zweistellige Jahre bis zum nächsten Jahr gelten als 20xx, sonst 19xx. |
| A8 | Keyword-Vervollständigung: Tab übernimmt den ersten Vorschlag, Enter übernimmt nur einen mit ↓/↑ gewählten | Sonst würde ein neues Keyword, das mit einem vorhandenen beginnt, beim Enter ungewollt ersetzt. |
| A9 | „Neu“ heißt: weder in Paperless (bzw. dem Zwischenspeicher) noch schon in dieser Sitzung verwendet oder bestätigt; Vergleich in der Form, die in Paperless ankommt, ohne Groß-/Kleinschreibung | Einmal bestätigt, fragt Sortex für dasselbe Keyword nicht erneut. |
| A10 | Nach Enter im Datum endet die Bearbeitung; **Tab** übernimmt und springt in die Keywords | Enter wie in Excel, Tab für den schnellen Weg Datum → Keywords. |
| A11 | Strg+C/Strg+V: in der Datums- oder Keyword-Spalte die Zelle, in der Seiten-Spalte Datum und Keywords zusammen (tabgetrennt); Einfügen wirkt auf alle ausgewählten ersten Seiten | Entspricht dem Kopieren ganzer Zeilen in Excel. |
| A12 | Rückgängig ohne Grenze, gespeichert werden nur die geänderten Seiten je Schritt | Bei 1000 Seiten bleibt der Speicherbedarf klein. |
| A13 | Automatische Sicherung alle 4 Sekunden, wenn sich etwas geändert hat; gelöscht nach Speichern oder Extrahieren; beim Beenden mit ungesicherten Änderungen bleibt sie erhalten und wird beim nächsten Start angeboten | Nach einem Absturz fehlt höchstens der letzte Tastendruck. |
| A14 | Einzelne Seiten verschieben mit **Alt+↑/↓** und per Ziehen an der Seitennummer; Umschalt+↑/↓ bleibt „Auswahl erweitern“ | Im alten Visual PDF Splitter war es Umschalt+↑/↓, das ist in Sortex schon die Auswahl. Ziehen nur an der Nummer, damit Klicks in Datum und Keywords nicht zum Verschieben werden. |
| A15 | Der Stempel nennt nach dem Verschieben weiter die Nummer im Papierstapel (Stapel-Offset + Seite), nicht die neue Position | Die Nummer soll die Seite im Papierstapel wiederfinden lassen. |
| A16 | „Stapel nach oben/unten“ sortiert stabil nur nach Stapel; von Hand verschobene Seiten behalten ihre Reihenfolge, wandern aber mit ihrem Stapel | Einfach und vorhersagbar. Seiten über eine Stapelgrenze zu schieben ist trotzdem möglich, man sollte die Stapel vorher ordnen. |
| A17 | Filter (alle / Ausgabe / gelöscht / erste Seiten) blendet Zeilen nur aus; Befehle wirken nur auf sichtbare ausgewählte Zeilen, Verschieben auf den ganzen markierten Bereich | Versteckte Seiten sollen nicht versehentlich umkategorisiert werden; beim Verschieben darf der Block nicht auseinanderfallen. |
| A18 | **Entf** in der Seiten-Spalte setzt „Löschen“ (wie X), in Datum und Keywords leert es die Zelle | Altes Verhalten des Visual PDF Splitter, ohne das Leeren von Zellen zu verlieren. |
| A19 | Eine Ziffer in der Datumsspalte öffnet die Datumseingabe mit dieser Ziffer | Wie im alten Programm, spart Enter vor jedem Datum. |
| A20 | Ins Fenster gezogene PDFs werden **unten angefügt**, wenn schon Stapel geladen sind (sonst wie „Stapel laden“); mehrere auf einmal untereinander nach Dateiname. Ein schon geladener Stapel (gleicher Pfad) wird übersprungen. „Stapel laden“ (Strg+O) ersetzt weiterhin alles, „Stapel unten anfügen“ (Strg+Alt+O) fügt an | Vorgabe von Torsten (05.12.2026). Anfügen lässt sich rückgängig machen, nichts geht verloren, daher ohne Rückfrage. Doppelt geladene Stapel würden jede Seite zweimal exportieren. |
| A21 | Die Tabelle ist nach Stapeln **einklappbar**: Klick auf den Stapelkopf, Strg+Alt+←/→ für den Stapel der aktuellen Seite, „Alle einklappen/ausklappen“ über der Tabelle. Der Zustand gilt je Datei und wird nicht gespeichert | Bei 4–5 Stapeln mit je mehreren hundert Seiten hilft der Überblick; als Ansichtssache gehört der Zustand nicht in die Beschreibung. |
| A22 | Liegt die aktuelle Seite in einem eingeklappten Stapel, bleibt sie aktuell; der Stapelkopf bekommt den Fokusrahmen. ↓/↑ gehen zur nächsten sichtbaren Seite, Seitenbefehle und Bearbeiten wirken auf eingeklappte Seiten nicht | So klappt Strg+Alt+→ denselben Stapel wieder auf, und unsichtbare Seiten werden nicht versehentlich geändert (wie beim Filter, A17). |
| A23 | Stapel **per Ziehen am Kopf** umsortieren. Während des Ziehens sind alle Stapel kurz eingeklappt, danach gilt wieder der vorige Zustand; eine Linie zeigt die Zielposition. Die aktuelle Seite bleibt beim Umsortieren ausgewählt | Bei aufgeklappten Stapeln mit hunderten Seiten wäre das Ziel sonst nicht im Bild. Die Seitennummern (Stempel) folgen wie bisher der Stapelreihenfolge (A15, E4). |
| A24 | **Verschobene Seiten** sind in der Tabelle dezent markiert: kleines `⇅` neben der Nummer und kursiv „verschoben“ statt „S. n“; der Tooltip der Nummernspalte und die Kopfzeile der Vorschau nennen Originalposition und aktuelle Position. Als verschoben gilt jede Seite außerhalb der längsten Folge, die noch in Stapelreihenfolge steht; bei Gleichstand die von Hand gezogenen Seiten (`Page::moved`, in `run.json` gespeichert) | Vorgabe von Torsten (06.12.2026). Wird eine Seite über drei andere gezogen, ist nur sie markiert, nicht die übersprungenen. Die große Nummer bleibt die Nummer im Papierstapel (A15), also die Originalposition. |
| A25 | **Datei → Schließen** (Strg+W, auch in der Kopfleiste) schließt das Projekt und führt zum Zustand wie nach dem Programmstart: keine Stapel, kein Speicherpfad, leere Rückgängig-Liste, keine automatische Sicherung, Ansicht „Aufteilen“ mit allen Seiten und ganzer Seite. Bei ungesicherten Änderungen kommt die Rückfrage; während des Extrahierens ist Schließen gesperrt. Die Upload-Ansicht und „Zuletzt geöffnet“ bleiben | Wunsch von Torsten (06.12.2026). Der Upload hängt an einem Verzeichnis, nicht am Projekt. |

## Export

| # | Entscheidung | Begründung |
| --- | --- | --- |
| E1 | Run-ID `JJJJMMTT-HHMM-xxxx` (4 Hex-Zeichen Zufall) | Sortiert nach Zeit, eindeutig auch bei zwei Läufen in derselben Minute. |
| E2 | `run.json` verweist auf die **Kopien** in `quellen/`, relativ zur JSON-Datei | Ein Run-Verzeichnis bleibt verschiebbar und lädt vollständig. |
| E3 | Seitenstempel `Scan 05.12.2025 · Seite 123`, Helvetica 7 pt, grau auf weißem Feld, 6 pt über dem sichtbaren unteren Rand, mittig – auch auf gedrehten Seiten | Gut lesbar, verdeckt kaum etwas. |
| E4 | Seitennummer = laufende Nummer über alle Stapel eines Durchlaufs, gelöschte Seiten zählen mit | Lücken zeigen, wo im Papierstapel eine Seite aussortiert wurde. |
| E5 | Erlaubte Zeichen in Keywords: Buchstaben (mit Umlauten), Ziffern, `-`; alles andere wird `+`, mehrere `+` hintereinander werden eines, `+` am Anfang/Ende entfällt | Lesbare Dateinamen, auch bei „Müller & Söhne“ → `Müller+Söhne`. |
| E6 | Gleicher Dateiname → `_v2`, `_v3`; ein Keyword, das selbst wie `v2` aussieht, bekommt ein `+` angehängt | Zähler und Keyword sind beim Upload eindeutig unterscheidbar. |
| E7 | Dateinamen beginnen mit dem Datum `JJJJ-MM-TT` (z. B. `2025-11-03_Stadtwerke_Strom.pdf`); der Upload erkennt nur dieses Format | Vorgabe von Torsten (05.12.2026). Bindestriche trennen das Datum eindeutig von den durch `_` getrennten Keywords. |
| E8 | Vor dem Extrahieren eine Vorschau mit Dateinamen, Seitenzahl und Seitennummern; Doppelklick springt zur ersten Seite | Fehler fallen auf, bevor Dateien entstehen (wie die Export-Vorschau im alten Programm). |
| E9 | Statt `export_manifest.json` stehen die Dokumente mit Seitennummern in `run.json` (Feld `documents`), dazu `bericht.csv` mit Semikolon und UTF-8-BOM | Eine Beschreibung pro Run genügt; die BOM lässt LibreOffice und Excel Umlaute richtig lesen. |
| E10 | „Export prüfen“ vergleicht Anzahl und Seitenzahl der PDFs in `export/` mit `run.json` und meldet fehlende und fremde PDFs; läuft automatisch nach jedem Extrahieren | Wie im alten Programm. Ältere `run.json` ohne `documents` werden nur auf vorhandene Dateien geprüft. |
| E11 | Gelöschte Seiten landen mit Stempel in `geloeschte-seiten.pdf` im Run-Verzeichnis, nicht in `export/` | Nichts geht ungesehen verloren, und der Upload nimmt die Datei nicht mit. |

## Upload

| # | Entscheidung | Begründung |
| --- | --- | --- |
| U1 | Titel in Paperless = Dateiname ohne `.pdf`; Speicherpfad-Format in Paperless `{{ created_year }}/{{ title }}` | Paperless sortiert Tags alphabetisch; über den Titel bleiben Keyword-Reihenfolge und `+` exakt erhalten. |
| U2 | Neue Tags werden mit **Zuordnung „Keine“** (`matching_algorithm: 0`) angelegt | Sonst würde Paperless die Keywords selbstständig anderen Dokumenten zuweisen. |
| U3 | Upload-Tag `sortex-upload-<Run-ID>`; für Verzeichnisse ohne `run.json` eine neue ID je Upload. Ein erneuter Upload desselben Runs nutzt dasselbe Tag | Ein Run lässt sich als Ganzes zurücknehmen. Upload-Tags erscheinen nie in den Keyword-Vorschlägen. |
| U4 | Erst alle Dateien übertragen, dann den Verarbeitungsstatus in Paperless abfragen (alle 1,5 s, höchstens 60 min) | Paperless verarbeitet im Hintergrund; so blockiert die OCR in Paperless das Übertragen nicht. |
| U5 | Duplikat = Paperless-Aufgabe mit „duplicate“ in der Meldung | So meldet Paperless-ngx doppelte Dateien. |
| U6 | Der Vermerk „hochgeladen“ in `run.json` wird nur geschrieben, wenn mindestens ein Dokument neu in Paperless ist | Ein Upload, der nur Duplikate fand, soll keine falsche Warnung erzeugen. |
| U7 | Hochladen ist nur bei bestehender Verbindung möglich; die Verbindung wird alle 30 s geprüft | Zeigt den Zustand dauerhaft in der Statusleiste. |

## Allgemein

| # | Entscheidung | Begründung |
| --- | --- | --- |
| G1 | Zuletzt geöffnet: die letzten 8 geladenen, gespeicherten oder extrahierten Beschreibungen in den Einstellungen | Wie im alten Programm; extrahierte Runs sind so schnell wieder offen. |
| G2 | Protokoll über `--log-level` (err, warn, info, debug) und `--log-file`, eigene kleine Umsetzung ohne neue Abhängigkeit; alle Meldungen der Oberfläche gehen auch ins Protokoll | Wie im alten Programm, Standard `warn`. |
| G3 | „Repository im Browser öffnen“ nutzt die Update-Adresse aus den Einstellungen | Dort steht das Repository ohnehin. |
| G4 | Einstellungen stehen im Menü **Hilfe** (Strg+,), kein Zahnrad mehr in der Kopfleiste | Wunsch von Torsten (05.12.2026). Ein Klick auf den Verbindungsstatus unten öffnet sie weiterhin. |
| G5 | Projektdateien (JSON) des alten **Visual PDF Splitter** lassen sich importieren: über **Datei → Visual-PDF-Splitter-Projekt importieren …**, über „Beschreibung laden“, „Zuletzt geöffnet“ und die Kommandozeile (das Format wird erkannt). Status, Datum, Keywords, Drehung und verschobene Seiten werden übernommen; „Unbekannt“ wird „Folge?“ | Wunsch von Torsten (06.12.2026), damit alte, halb fertige Projekte weiterbearbeitet werden können. Drehung ist in beiden Programmen im Uhrzeigersinn. |
| G6 | Die PDF wird gesucht unter dem gespeicherten Pfad, dann unter ihrem Dateinamen neben der JSON-Datei, dann als PDF mit dem Namen der JSON-Datei; sonst fragt Sortex nach ihr. Die Seitenzahl muss stimmen | Alte Projekte stammen teils von Windows (`z:\…`) oder einem anderen Rechner. Eine PDF mit anderer Seitenzahl gehört nicht zum Projekt. |
| G7 | Die alte JSON-Datei wird nie überschrieben: nach dem Import gilt die Einteilung als ungespeichert, Speichern fragt nach einem Ort für die neue Sortex-Beschreibung. Das ganz alte Textformat (`SplitfileReader`) wird nicht importiert | Das alte Programm soll die Datei weiter öffnen können. Das Textformat hat schon die neuere Oberfläche des alten Programms nicht mehr benutzt. |
| G8 | Updates lassen sich im Dialog **Über Sortex** installieren: Sortex lädt das Debian-Paket des Releases (Architektur des Rechners, sonst `_all.deb`) in einen temporären Ordner und installiert es mit `pkexec apt-get install`; danach bietet der Dialog **Sortex neu starten** an. Nur wenn Sortex selbst aus dem Paket läuft (unter `/usr/`) und `pkexec` und `apt-get` vorhanden sind; sonst bleibt der Link zum Release | Wunsch von Torsten (06.12.2026). `pkexec` fragt im Systemdialog (KDE) nach dem Passwort; `apt-get` zieht neue Abhängigkeiten mit nach, was `dpkg -i` nicht täte. Eine selbst gebaute Programmdatei soll nicht durch das Paket ersetzt werden. |

## Releases

| # | Entscheidung | Begründung |
| --- | --- | --- |
| R1 | Build in einem `ubuntu:26.04`-Container | Das Debian-Paket passt dann genau zu den Qt-Paketen von Kubuntu 26.04. |
| R2 | Versionsnummer aus dem Titel des Squash-Merges (Conventional Commits) | `feat:` → Nebenversion, `feat!:`/„BREAKING CHANGE“ → Hauptversion, sonst Patch. Der erste Release übernimmt die Version aus `Cargo.toml`. |
| R3 | Die Release-Pipeline schreibt die neue Version als Commit `chore(release): vX.Y.Z` zurück nach `main` | Die Version im Programm (Über-Dialog, Update-Prüfung) stimmt dann mit dem Tag überein. Der Branch-Schutz muss GitHub Actions das Pushen erlauben (siehe README). |
| R4 | Nur ein Debian-Paket | So gewünscht; weitere Formate lassen sich in `release.yml` ergänzen. |

## Bewusst nicht enthalten

- Kontor-Verknüpfung und lokale KI-Suche: laut Konzept zurückgestellt bzw. eigene Bausteine außerhalb von Sortex.
- Barcode-Trennblätter: im Konzept als nicht bevorzugte Alternative genannt.
