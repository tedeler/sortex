# Architektur von Sortex

Dieses Dokument beschreibt, wie Sortex aufgebaut ist: welche Teile es gibt, wie die Daten fließen, welche Threads laufen und welche Dateien entstehen. Was Sortex aus Sicht der Nutzer tut, steht im [README](../README.md); warum einzelne Dinge so gelöst sind, steht im [Entscheidungsprotokoll](ENTSCHEIDUNGEN.md) (Verweise wie „T14“ zeigen dorthin).

Stand: 06.12.2026, Version 0.1.x

## Überblick

Sortex ist ein Cargo-Workspace mit zwei Crates:

| Crate | Paketname | Aufgabe |
| --- | --- | --- |
| `crates/sortex-core` | `sortex-core` | die gesamte Logik ohne Qt: Seitenmodell, Analyse, Export, `run.json`, Paperless-Client, Einstellungen, Import alter Projekte. Wird mit `cargo test -p sortex-core` getestet (T9). |
| `crates/sortex-app` | `sortex` | das Programm: Rust-Brücke zu QML (`src/backend.rs`), die Oberfläche in QML (`qml/`), Dialoge in Qt Widgets (`cpp/nativedialogs.cpp`) und das Debian-Paket. |

```mermaid
flowchart TB
    subgraph app["sortex (crates/sortex-app)"]
        main["main.rs<br/>Start, Kommandozeile"]
        platform["cpp/platform.cpp<br/>QApplication, Icon, Übersetzung"]
        qml["qml/*.qml<br/>Oberfläche (Qt Quick)"]
        dialogs["cpp/nativedialogs.cpp<br/>Singleton NativeDialogs (Qt Widgets)"]
        backend["src/backend.rs<br/>QObject Backend (cxx-qt)"]
    end
    subgraph core["sortex-core"]
        model["model"]
        analysis["analysis"]
        export["export"]
        runfile["runfile"]
        paperless["paperless"]
        rest["dates · filename · legacy · settings<br/>uploadsrc · update · log"]
    end
    main --> platform
    main --> qml
    qml <--> backend
    qml <--> dialogs
    backend --> model & analysis & runfile & paperless & rest
    runfile --> export
    analysis -. MuPDF .-> pdf[(Stapel-PDFs)]
    export -. lopdf .-> pdf
    paperless -. HTTP/ureq .-> pl[(Paperless-ngx)]
```

Die Abhängigkeit geht nur in eine Richtung: `sortex-app` benutzt `sortex-core`, der Kern weiß nichts von Qt. Neue Logik gehört deshalb, wo immer möglich, in den Kern, wo sie ohne Oberfläche testbar ist.

## Wichtige Bibliotheken

| Bibliothek | Wofür | Wo |
| --- | --- | --- |
| [cxx-qt](https://github.com/KDAB/cxx-qt) 0.10 | Rust-Objekte als QObject in QML, Build der QML-Module | `sortex-app` (T1) |
| Qt 6 (Quick, Widgets) | Oberfläche, Dateidialoge, Meldungsfenster | `sortex-app` |
| `mupdf` | Rendern, OCR-Textlage, Metadaten der Stapel-PDFs | `analysis`, Render-Worker in `backend.rs` (T5) |
| `lopdf` | Schreiben der Einzel-PDFs durch Kopieren der Seitenobjekte | `export` (T7) |
| `ureq` | HTTP zu Paperless (ohne Proxy) und zur Update-Prüfung | `paperless`, `update` (T10) |
| `keyring` | API-Token im Schlüsselbund (KWallet über Secret Service) | `settings` (T11) |
| `png` | schnelles Schreiben der Vorschaubilder | `analysis` (T14) |
| `serde`, `serde_json`, `chrono`, `regex` | JSON-Formate, Datum, Datumserkennung | überall im Kern |

MuPDF steht unter AGPL, deshalb ist Sortex AGPL-3.0-or-later (T6).

## Der Kern: `sortex-core`

| Modul | Inhalt |
| --- | --- |
| `model` | Seitenmodell: `Source` (eine Stapel-PDF), `Page` (eine gescannte Seite), `Project` (alle Stapel als eine Seitenfolge), abgeleitete `DocumentPlan`s, Prüfung (`issues`, `can_export`), Rückgängig/Wiederholen, Verschieben von Seiten und Stapeln |
| `filename` | Schema `JJJJ-MM-TT_keyword1_keyword2.pdf`, Bereinigen der Keywords, `_v2`/`_v3`, Rückweg beim Upload |
| `dates` | Datumsvorschläge aus dem OCR-Text und Parsen der Datumseingabe (A6, A7) |
| `analysis` | MuPDF: Seitenzahl und Scan-Datum einer Quelle, Rendern als PNG, Leerseiten- und Drehungserkennung, Cache der Ergebnisse |
| `export` | Planen (`plan`) und Schreiben der Einzel-PDFs mit Seitenstempel, `geloeschte-seiten.pdf`, `bericht.csv`, Kopieren der Quellen |
| `runfile` | Format `run.json` (`RunFile`), Extrahieren eines kompletten Run-Verzeichnisses, „Export prüfen“, Upload-Vermerk |
| `legacy` | Import der Projekt-JSON des alten Visual PDF Splitter (G5–G7) |
| `paperless` | REST-Client für Paperless-ngx: Tags, Upload, Aufgabenstatus, Zurücknehmen; dazu eine Attrappe für Tests |
| `uploadsrc` | Verzeichnis (rekursiv) nach benannten PDFs für den Upload durchsuchen |
| `settings` | `Settings` als JSON, XDG-Verzeichnisse, Token im Schlüsselbund, Keyword-Zwischenspeicher, Sicherung |
| `update` | Update-Prüfung gegen GitHub- oder Gitea-Releases |
| `log` | kleines Protokoll mit Stufe und optionaler Datei (G2) |

### Seitenmodell

```mermaid
classDiagram
    class Project {
        sources: Vec~Source~
        pages: Vec~Page~
        undo / redo: Vec~Change~
        documents() Vec~DocumentPlan~
        issues() Vec~Issue~
        normalize()
    }
    class Source {
        path: PathBuf
        page_count: u32
        scan_date: Option~NaiveDate~
    }
    class Page {
        source: usize
        page: u32
        category: Category
        rotation: u16
        date / keywords
        blank_detected
        suggested_rotation
    }
    class Category {
        <<enum>>
        Undefined
        First
        Follow
        Delete
    }
    Project "1" *-- "n" Source
    Project "1" *-- "n" Page
    Page --> Source : source (Index)
    Page --> Category
```

- Alle geladenen Stapel bilden **eine** Seitenfolge `Project::pages`; die Position in diesem Vektor ist die „Zeile“, mit der Oberfläche und Backend arbeiten. Eine Seite verweist über `source` und `page` auf ihre Herkunft.
- **Dokumente werden nicht gespeichert, sondern abgeleitet**: Eine `First`-Seite beginnt ein Dokument und trägt Datum und Keywords; `Follow` und `Undefined` gehören zur vorangehenden ersten Seite; `Delete` fällt beim Export weg. Ein Dokument darf so über eine Stapelgrenze gehen.
- `normalize()` sorgt nach jeder Änderung dafür, dass die erste nicht gelöschte Seite eine erste Seite ist.
- Die Nummer im Seitenstempel (`original_number`) ist die Position im Papierstapel (Stapel-Offset + Seite) und ändert sich beim Verschieben einzelner Seiten nicht (A15, E4).
- **Rückgängig**: Jede Bearbeitung läuft über `record()`. Es speichert nur die geänderten Seiten (`Change::Pages`), oder das ganze Projekt (`Change::Whole`), wenn sich die Reihenfolge oder die Quellen geändert haben (A12).

### Analyse und Bild-Cache

Für jede Quelle gibt es ein Cache-Verzeichnis unter `~/.cache/sortex/<hash>/`; der Hash entsteht aus Pfad, Größe und Änderungszeit der PDF. Darin liegen je Seite:

| Datei | Inhalt |
| --- | --- |
| `pNNNN_a.json` | Ergebnis der Analyse (`PageAnalysis`): Tintenanteil, Buchstabenzahl, OCR-Text, vorgeschlagene Drehung |
| `pNNNN_t.png` | Vorschaubild für die Tabelle (lange Seite 240 px) |
| `pNNNN_l.png` | großes Bild für die Hauptansicht (lange Seite 2200 px) |

Ist eine Seite schon analysiert, wird nur der Cache gelesen. Leerseiten erkennt `analysis` am Tintenanteil gegenüber der Papierfarbe zusammen mit der Textmenge (A3), die Drehung an der Schreibrichtung der OCR-Zeilen (A5). Das Ergebnis wird mit `Project::apply_detection` nur auf noch nicht eingeordnete Seiten übertragen (A4).

### Export

`runfile::extract` erzeugt ein komplettes Run-Verzeichnis:

1. `export::plan` legt Dateinamen und Seiten aller Dokumente fest.
2. `export::export_documents` schreibt die Einzel-PDFs nach `export/`. Die Seiten werden mit `lopdf` objektweise aus den Quellen kopiert (keine Neuberechnung der Bilder, die OCR-Textlage bleibt erhalten). Die Drehung kommt in `/Rotate`, der Stempel als kleiner zusätzlicher Inhaltsstrom unten auf die sichtbare Seite (T7, T8, E3).
3. `export::export_deleted` schreibt alle gelöschten Seiten nach `geloeschte-seiten.pdf` (E11).
4. `export::copy_sources` kopiert die Stapel nach `quellen/`.
5. `run.json` verweist auf diese Kopien (relativ), dazu kommen `documents` und `bericht.csv` (E2, E9).

Danach prüft `runfile::verify` das Ergebnis; dieselbe Funktion steckt hinter „Export prüfen“ (E10).

### Paperless

`paperless::Client` kapselt die REST-API von Paperless-ngx (Token-Authentifizierung, `ureq` ohne Proxy). Ein Upload läuft so:

1. Alle Tags lesen; fehlende Keywords und das Upload-Tag `sortex-upload-<Run-ID>` mit Zuordnung „Keine“ anlegen (U2, U3).
2. Jede Datei mit Titel (Dateiname ohne `.pdf`), Datum und Tag-IDs hochladen; Paperless antwortet mit einer Aufgaben-ID.
3. Erst wenn alle Dateien übertragen sind, den Status der Aufgaben abfragen (`task_state`, alle 1,5 s), bis jede erledigt, doppelt oder fehlgeschlagen ist (U4, U5).
4. Bei mindestens einem neuen Dokument den Vermerk in `run.json` schreiben (`runfile::record_upload`, U6).

„Upload zurücknehmen“ sucht alle Dokumente mit einem Upload-Tag, löscht sie und dann das Tag. Für Tests startet `paperless::mock` einen kleinen Server im Prozess; `tools/mock_paperless.py` ist dieselbe Idee zum Ausprobieren mit dem echten Programm.

## Das Programm: `sortex-app`

### Start

```mermaid
sequenceDiagram
    participant M as main.rs
    participant P as platform.cpp
    participant E as QQmlApplicationEngine
    participant Q as Main.qml
    participant B as Backend
    M->>M: --log-level / --log-file auswerten
    M->>P: sortex_app_new() – QApplication, Name, Qt-Übersetzung
    M->>P: sortex_platform_setup() – Desktop-Datei, Fenster-Icon
    M->>E: load(qrc:/qt/qml/de/sortex/app/qml/Main.qml)
    E->>Q: Oberfläche aufbauen
    Q->>B: Backend.start() – Schlüsselbund, Verbindung prüfen
    Q->>B: Dateien von der Kommandozeile laden, sonst Sicherung anbieten
    M->>P: sortex_app_exec() – Ereignisschleife
```

Sortex benutzt bewusst eine `QApplication` (nicht nur `QGuiApplication`), damit Qt Widgets, der KDE-Dateidialog und der Breeze-Stil zur Verfügung stehen (T2). Weil `cxx-qt-lib` das nicht anbietet, steckt dieser Teil in `cpp/platform.cpp` und wird über `extern "C"` aufgerufen.

`build.rs` baut mit `cxx-qt-build` das QML-Modul `de.sortex.app` aus allen QML-Dateien, der Brücke `src/backend.rs`, den C++-Dateien und dem Icon als Qt-Ressource. Alles landet in der einen Programmdatei; zur Laufzeit braucht Sortex nur die Qt-Bibliotheken und QML-Module des Systems (siehe `depends` im Debian-Paket).

### Die Brücke: `Backend`

QML spricht mit genau einem Rust-Objekt, `Backend` (`#[qobject]`, `#[qml_element]` in `src/backend.rs`). Die Schnittstelle hat drei Teile:

- **Eigenschaften** (`#[qproperty]`): Zustand, an den die Oberfläche bindet, z. B. `busy`, `progress`, `pageCount`, `canExport`, `exportHint`, `canUndo`, `dirty`, `connectionState`, `theme`, `uploading`.
- **Aufrufbare Funktionen** (`#[qinvokable]`): alle Befehle, etwa `loadStacks`, `setCategory`, `setDate`, `moveRows`, `requestLarge`, `extract`, `startUpload`, `saveSettings`. Zeilenlisten und Ergebnisse gehen als JSON-Text hin und zurück; eine leere Antwort heißt meist „in Ordnung“, sonst steht dort die Fehlermeldung.
- **Signale** (`#[qsignal]`): Rückmeldungen, z. B. `pagesReset`, `rowsChanged`, `largeImageReady`, `message`, `scanDatesNeeded`, `extractFinished`, `uploadItemChanged`.

Der Zustand liegt in `BackendRust`: die Eigenschaften und eine `State`-Struktur mit dem `Project`, den Einstellungen, dem Token, den bekannten Keywords, den Pfaden der Bilder im Cache, dem OCR-Text je Seite und dem Zustand des Uploads.

**Tabellenzeilen als JSON mit Abgleich**: Nach jeder Änderung baut `refresh()` für jede Zeile ein kleines JSON-Objekt (Seite, Kategorie, Dokumentnummer, Datum, Keywords, Vorschaubild, Vollständigkeit …) und vergleicht es mit dem letzten Stand. Hat sich die Zeilenzahl geändert, sendet es `pagesReset` und QML lädt alles neu über `pagesJson()`; sonst sendet es mit `rowsChanged` nur die geänderten Zeilen. So bleibt die Tabelle auch bei 1000 Seiten flüssig, und die ganze Logik, welche Zeilen sich wie ändern, bleibt im Kern.

### Threads

Die Oberfläche läuft im Qt-Hauptthread, ebenso jeder Zugriff auf `Backend`. Alles, was dauert, läuft in eigenen Threads und meldet sich über `qt_thread().queue(...)` zurück; der übergebene Abschluss läuft dann wieder im Hauptthread und darf den Zustand ändern und Signale senden.

| Arbeit | Threads | Rückmeldung |
| --- | --- | --- |
| Analyse nach dem Laden (`start_analysis`) | 1–4, Seiten reihum verteilt | gesammelt alle 250 ms: Analyse übernehmen, `analysedCount`, `refresh()` |
| große Bilder (`LargeRenderer`) | 2–3 dauerhafte Worker mit gemeinsamer Warteschlange | `largeImageReady(row, url)` |
| Extrahieren | 1 | `progress`, dann `extractFinished` oder Fehlermeldung |
| Upload | 1 | `uploadItemChanged` je Datei, Zusammenfassung |
| Verbindung prüfen, Tags lesen, Zurücknehmen, Update-Prüfung, Update installieren | je 1 kurzlebiger Thread | Eigenschaft oder Signal |

Zwei Regeln halten das zusammen:

- **MuPDF-Dokumente sind nicht `Send`.** Jeder Worker öffnet die PDFs selbst und behält sie in einer eigenen Tabelle.
- **Generationszähler.** `State::generation` steigt mit jedem neu geladenen Projekt, `upload_generation` mit jedem neuen Upload-Verzeichnis. Eine Rückmeldung, deren Generation nicht mehr passt, wird verworfen; so kann ein langsamer Thread nie ein inzwischen geladenes anderes Projekt verändern.

Der `LargeRenderer` sorgt für Seitenwechsel unter 100 ms (T14): Bei jedem Wechsel ersetzt `largeNeighbors()` die Warteschlange durch die aktuelle Seite und ihre Nachbarn, veraltete Vorab-Aufträge fallen weg. `PageViewer.qml` zeigt sofort das Vorschaubild und hält die decodierten großen Bilder der Nachbarn in einem Pool aus sieben `Image`-Elementen.

Zwei Zeitgeber in `Main.qml` treiben wiederkehrende Arbeit an: alle 4 s `Backend.autosave()` (schreibt nur bei Änderungen, A13) und alle 30 s `Backend.checkConnection()` (U7).

### Oberfläche (QML)

| Datei | Inhalt |
| --- | --- |
| `Main.qml` | Hauptfenster: Menüs, Tastenkürzel, Umschaltung zwischen Einordnen und Upload, Hinweise („Toasts“), Verbindung der Backend-Signale mit Tabelle, Ansicht und Dialogen, Zeitgeber, Ablegen von Dateien |
| `PageTable.qml` | Seitentabelle mit Tastatursteuerung wie in einer Tabellenkalkulation, Auswahl, Bearbeiten von Datum und Keywords, Filter, Stapelköpfe zum Einklappen und Ziehen, Kontextmenü |
| `PageRow.qml` | eine Zeile der Tabelle |
| `PageViewer.qml` | große Seitenansicht mit Zoom, Verschieben und Bild-Pool |
| `UploadPage.qml` | Upload-Ansicht: Dateiliste mit Status, Zusammenfassung, Start und Wiederholen |
| `SxTheme.qml` | Farben und Größen für hell, dunkel und Systemfarben; als Objekt `sx` in `Main.qml` angelegt und über die Kontextkette erreichbar (T3, T4) |

Die Tabelle hält ihre Zeilen in einem `ListModel`, das sie aus dem JSON des Backends befüllt. Ansichtszustand wie Filter oder eingeklappte Stapel lebt nur in QML und wird nicht gespeichert (A21).

### Dialoge (Qt Widgets)

Alle Dialoge sind echte Fenster aus Qt Widgets (T15). `cpp/nativedialogs.h/.cpp` stellt sie als QML-Singleton `NativeDialogs` bereit: Dateiauswahl (`QFileDialog`, auf Plasma der KDE-Dialog), Rückfragen (`QMessageBox`) und eigene `QDialog`s für Einstellungen, Scan-Datum, Export-Vorschau, Über-Dialog, Tastenkürzel und Upload zurücknehmen.

Jeder Dialog öffnet **nicht blockierend** und ruft eine übergebene JavaScript-Funktion auf, wenn der Nutzer fertig ist:

```qml
NativeDialogs.openFiles("Stapel-Scans laden", pdfFilter, (urls) => {
    const err = Backend.loadStacks(urls.join("\n"))
    if (err !== "") win.toast("error", err)
})
```

So läuft nie eine verschachtelte Ereignisschleife, während das Rust-Backend auf dem Stapel liegt; Zeitgeber und Worker-Rückmeldungen können das Backend nicht doppelt betreten. Erzwingt der Nutzer hell oder dunkel, übernimmt `NativeDialogs.setPalette` dieselben Farben wie `SxTheme`.

## Datenfluss eines Durchlaufs

```mermaid
flowchart LR
    A["Stapel laden<br/>loadStacks / addStacks"] --> B["Project::new<br/>+ fehlende Scan-Daten erfragen"]
    B --> C["Analyse-Threads<br/>Vorschaubild, OCR, Leerseite, Drehung"]
    C --> D["Einordnen in der Tabelle<br/>setCategory, setDate, setKeywords …"]
    D -->|"alle 4 s"| S[("Sicherung<br/>autosave.json")]
    D --> E["Export-Vorschau<br/>exportPlan"]
    E --> F["Extrahieren<br/>runfile::extract"]
    F --> G["Export prüfen<br/>runfile::verify"]
    G --> H["Upload<br/>paperless::Client"]
    H --> I[("Paperless-ngx")]
```

Gespeicherte Beschreibungen (`run.json`), Sicherungen und alte Visual-PDF-Splitter-Projekte steigen bei „Einordnen“ wieder ein: `load_project` erkennt das Format, baut daraus ein `Project` und startet die Analyse erneut (meist aus dem Cache), ohne die gespeicherte Einteilung durch die Erkennung zu überschreiben.

## Dateien und Formate

| Was | Wo | Format |
| --- | --- | --- |
| Einstellungen | `~/.config/sortex/settings.json` | `Settings` als JSON |
| API-Token | Schlüsselbund, Dienst `de.sortex.app` | nie in einer Datei (T11) |
| Sicherung | `~/.local/share/sortex/autosave.json` | `run.json`-Format ohne Run-ID |
| Keyword-Zwischenspeicher | `~/.local/share/sortex/keywords.json` | Liste der Paperless-Tags, damit die Vervollständigung auch ohne Verbindung geht |
| Bilder und Analyse | `~/.cache/sortex/<hash>/` | siehe [Analyse und Bild-Cache](#analyse-und-bild-cache) |
| Beschreibung / Run | `<Ausgabeverzeichnis>/<Run-ID>/run.json` | `RunFile` (`format: "sortex-run"`, `version: 1`) |

Die drei Verzeichnisse und der Token lassen sich zum Testen mit `SORTEX_CONFIG_DIR`, `SORTEX_DATA_DIR`, `SORTEX_CACHE_DIR` und `SORTEX_TOKEN` umlenken (T12).

`run.json` ist das zentrale Format für „Beschreibung speichern“, die Sicherung und das Run-Verzeichnis. Es enthält die Quellen (Pfad, relativ zur JSON-Datei, wenn sie darunter liegen), den Zustand jeder Seite, nach dem Extrahieren die Liste der Dokumente mit Seitennummern und nach dem Upload die Upload-Vermerke. Neue Felder bekommen `#[serde(default)]`, damit ältere Dateien weiter laden.

## Tests

- `cargo test -p sortex-core` – Unit-Tests in den Modulen (Modell, Dateinamen, Datum, Analyse, Import, Update, Paperless gegen die Attrappe) und `tests/extract.rs`, das einen kleinen Run mit erzeugten PDFs komplett extrahiert und prüft.
- `cargo run -p sortex-core --example pipeline -- <ausgabe> <stapel.pdf>…` – analysiert echte Stapel, füllt die Vorschläge ein und extrahiert, ohne Oberfläche.
- `tools/make_testdata.py` erzeugt realistische Test-Stapel mit OCR-Textlage, `tools/mock_paperless.py` eine Paperless-Attrappe (Token `secret`).

Die Oberfläche hat keine automatischen Tests; deshalb steckt so wenig Logik wie möglich in QML und `backend.rs`.

## Build und Auslieferung

- **CI** (`.github/workflows/ci.yml`): bei jedem Pull Request in einem `ubuntu:26.04`-Container `cargo test -p sortex-core` und `cargo build -p sortex`. Das ist der Pflicht-Check vor dem Merge.
- **Release** (`.github/workflows/release.yml`): nach jedem Push auf `main` bestimmt `tools/next_version.py` aus den Commit-Titeln (Conventional Commits) die neue Version, `tools/set_version.py` trägt sie in `Cargo.toml` ein, `cargo deb -p sortex` baut das Debian-Paket. Danach schreibt die Pipeline `chore(release): vX.Y.Z` zurück, setzt den Tag und veröffentlicht das GitHub-Release (R1–R4).
- **Debian-Paket**: Metadaten in `[package.metadata.deb]` von `crates/sortex-app/Cargo.toml`; es installiert die Programmdatei, `packaging/de.sortex.app.desktop`, das Icon und die Dokumentation.
- **Updates**: `update::check` fragt die Releases des in den Einstellungen hinterlegten Repositorys ab (GitHub oder Gitea), vergleicht die Version und sucht das passende Debian-Paket. `Backend::install_update` lädt es mit `update::download` herunter und installiert es mit `update::install` (`pkexec apt-get install`); `Backend::relaunch` startet nach dem Schließen die neue Version (G8).

## Wo kommt was hin?

| Vorhaben | Ort |
| --- | --- |
| neue Regel für Seiten, Dokumente oder Prüfungen | `sortex-core/src/model.rs`, mit Test |
| neues Feld, das gespeichert wird | `Page`/`Source` und `RunPage`/`RunSource` in `runfile.rs`, mit `#[serde(default)]` |
| neuer Befehl in der Oberfläche | Logik im Kern, eine `#[qinvokable]`-Funktion in `backend.rs`, die über `edit()` läuft (dann gibt es Rückgängig und `refresh()` umsonst), Menüeintrag und Kürzel in `Main.qml` bzw. `PageTable.qml` |
| neuer Dialog | Funktion in `NativeDialogs` (Header und `.cpp`), nicht blockierend mit Rückruf |
| lange laufende Arbeit | eigener Thread in `backend.rs`, Rückmeldung über `qt_thread().queue`, Generation prüfen |
| neue Paperless-Funktion | `sortex-core/src/paperless.rs`, Attrappe im selben Modul erweitern |
| neue Entscheidung ohne Rückfrage | Eintrag in [ENTSCHEIDUNGEN.md](ENTSCHEIDUNGEN.md) |
