# Entscheidungsprotokoll

Hier stehen alle Entscheidungen, die bei der Umsetzung ohne Rückfrage getroffen wurden, jeweils mit Begründung. Was sich als falsch herausstellt, kann geändert werden – bitte dann hier nachtragen.

Stand: 05.12.2026, Version 0.1.0

## Technik

| # | Entscheidung | Begründung |
| --- | --- | --- |
| T1 | Oberfläche in **QML (Qt Quick Controls)** über **cxx-qt 0.10**, nicht Qt Widgets | cxx-qt ist die gepflegte Rust-Anbindung an Qt 6 und unterstützt QML direkt. QML erlaubt die geforderte gestaltete Oberfläche mit Hell- und Dunkelmodus deutlich einfacher als Widgets. |
| T2 | Stil **Material** mit eigener Farbpalette (`qml/SxTheme.qml`) | Sieht auf jedem System gleich und aufgeräumt aus, hat einen echten Dunkelmodus. Ein KDE-eigener Stil hätte auf anderen Systemen nicht funktioniert (Portabilität). |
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
