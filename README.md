# Sortex

Sortex teilt große Stapel-Scans in Einzeldokumente auf, vergibt Datum und Keywords per Tastatur und lädt die Dokumente zu [Paperless-ngx](https://docs.paperless-ngx.com/) hoch.

Geschrieben in Rust mit Qt 6 (QML), Hauptziel ist KDE Plasma 6 auf Kubuntu 26.04; der Code ist portabel.

## Ablauf

1. **Stapel laden** (Strg+O): alle PDFs eines Scan-Durchgangs auf einmal, z. B. vier, fünf Duplex-Stapel mit 500–1000 Seiten. Sie werden zu einer durchgehenden Seitenfolge; ein Dokument darf über zwei Stapel gehen. Fehlt das Scan-Datum in einer PDF, fragt Sortex danach. Weitere Stapel zieht man einfach ins Fenster (oder Strg+Alt+O); sie kommen unten dazu.
2. **Einordnen**: links die Tabelle mit Seitennummer, Vorschau, Datum und Keywords, rechts die große Seite (Mausrad zoomt, linke Maustaste verschiebt).
   - **F** erste Seite (grün), **S** Folgeseite (gelb), **X** löschen (rot). Nicht eingeordnete Seiten werden Folgeseiten – es reicht, die ersten Seiten zu markieren.
   - Leerseiten (auch farbiges Papier) sind schon auf „Löschen“ gesetzt; **↓/↑** überspringt sie, **Strg+↓/↑** nicht.
   - **R**/**Umschalt+R** dreht, **D** übernimmt eine vorgeschlagene Drehung.
   - **Enter** bearbeitet Datum oder Keywords. Datumsvorschläge kommen aus der Texterkennung der ersten Seite, Keywords werden aus Paperless vervollständigt; neue Keywords muss man bestätigen.
   - Erste Seiten ohne Datum oder Keywords sind grün-grau gestreift, **N** springt zur nächsten.
   - **Alt+↑/↓** verschiebt die Seite (oder die Auswahl), mit der Maus zieht man an der Seitennummer. Der Stempel behält die Nummer im Papierstapel.
   - Die Tabelle ist nach **Stapeln** gegliedert. Ein Klick auf den Stapelkopf (oder Strg+Alt+←/→) klappt ihn ein und aus, „Alle einklappen“ steht über der Tabelle. Den Kopf zieht man mit der Maus an eine andere Stelle, um die Reihenfolge der Stapel zu ändern (oder Strg+Alt+↑/↓).
   - Der **Filter** über der Tabelle (Strg+Alt+1 … 4) zeigt alle Seiten, nur die Ausgabe, nur gelöschte oder nur erste Seiten.
   - **Rechtsklick** auf eine Seite öffnet ein Menü mit allen Seitenbefehlen. Eine Ziffer in der Datumsspalte beginnt sofort die Datumseingabe.
   - Die große Ansicht hat einen Rahmen in der Farbe der Seite, oben links steht die Legende.
3. **Extrahieren** (Strg+E), sobald alles vollständig ist. Vorher zeigt eine Vorschau alle Dateinamen mit Seitenzahl und Seitennummern. Es entsteht ein Run-Verzeichnis:

   ```text
   <Ausgabeverzeichnis>/20261205-1336-a1b2/
     export/                 2025-11-03_Stadtwerke_Strom.pdf …
     quellen/                Kopien der Stapel-PDFs
     run.json                Quellen, Zustand jeder Seite und Liste der Dokumente
                             (über „Beschreibung laden“ wieder ladbar)
     bericht.csv             Datei, Datum, Keywords, Seiten (für Tabellenkalkulation)
     geloeschte-seiten.pdf   alle gelöschten Seiten, nur wenn es welche gibt
   ```

   Direkt danach prüft Sortex, ob alle Dokumente mit der richtigen Seitenzahl geschrieben wurden. **Datei → Export prüfen …** wiederholt die Prüfung später für ein beliebiges Run-Verzeichnis. Zuletzt geöffnete Beschreibungen stehen unter **Datei → Zuletzt geöffnet**.

   Jede Seite bekommt unten den Stempel `Scan 05.12.2025 · Seite 123` (laufende Nummer im Papierstapel).
4. **Upload** (Strg+2, dann Strg+L und Strg+Enter): lädt den letzten Durchlauf oder ein beliebiges Verzeichnis (mit Unterverzeichnissen) hoch – so auch die Migration eines bestehenden Archivs. Jeder Upload bekommt das Tag `sortex-upload-<Run-ID>` und lässt sich über **Upload → Upload zurücknehmen** komplett aus Paperless löschen.

**Datei → Schließen** (Strg+W) schließt das Projekt; Sortex steht dann wieder wie nach dem Start da.

Alle Tastenkürzel: **F1** im Programm.

Protokoll: `sortex --log-level info --log-file ~/sortex.log` (Stufen `err`, `warn`, `info`, `debug`).

## Alte Projekte des Visual PDF Splitter

**Datei → Visual-PDF-Splitter-Projekt importieren …** lädt die Projekt-JSON des alten Programms (auch „Beschreibung laden“ erkennt sie). Seitenstatus, Datum, Keywords, Drehung und verschobene Seiten werden übernommen, „Unbekannt“ wird „Folge?“. Die PDF sucht Sortex unter dem gespeicherten Pfad und neben der JSON-Datei; findet es sie nicht, fragt es danach. Die alte Datei bleibt unverändert, **Speichern** legt eine neue Sortex-Beschreibung an.

## Dateinamen

`JJJJ-MM-TT_keyword1_keyword2.pdf` – Datum mit vierstelligem Jahr und Bindestrichen, Keywords durch `_` getrennt. In Keywords bleiben Buchstaben (mit Umlauten), Ziffern und `-`; alles andere (auch Leerzeichen) wird `+`. Beim Upload wird `+` wieder zum Leerzeichen. Gleiche Namen bekommen `_v2`, `_v3`.

## Paperless einrichten

- **Einstellungen** (Hilfe → Einstellungen, Strg+,): Adresse und API-Token (Paperless → Profil → API-Token). Der Token liegt im Schlüsselbund (KWallet).
- Empfohlenes Dateinamen-Format in Paperless (`PAPERLESS_FILENAME_FORMAT`): `{{ created_year }}/{{ title }}` – Sortex übergibt den Dateinamen als Titel, so sieht die Ablage auf dem Server aus wie bisher.

## Installation

Debian-Paket aus den [Releases](../../releases) installieren:

```bash
sudo apt install ./sortex_*.deb
```

## Bauen

```bash
sudo apt install build-essential pkg-config clang libclang-dev \
  qt6-base-dev qt6-declarative-dev qt6-declarative-dev-tools qt6-svg-dev \
  qml6-module-qtquick-controls qml6-module-qtquick-layouts \
  qml6-module-qtquick-window qml6-module-qtquick-templates qml6-module-qtqml-workerscript \
  qml6-module-qtcore libgl-dev libdbus-1-dev libfontconfig1-dev unzip zip
cargo build --release -p sortex
cargo test -p sortex-core
cargo install cargo-deb && cargo deb -p sortex     # Debian-Paket
```

Aufbau (ausführlich in [docs/ARCHITEKTUR.md](docs/ARCHITEKTUR.md)):

| Pfad | Inhalt |
| --- | --- |
| `crates/sortex-core` | Logik ohne Qt: Seitenmodell, Dateinamen, Datumserkennung, Leerseiten/Drehung, Export, `run.json`, Paperless-Client, Einstellungen, Update-Prüfung |
| `crates/sortex-app` | Programm: Rust-Brücke zu QML (`src/backend.rs`), die Oberfläche (`qml/`) und die Dialoge in Qt Widgets (`cpp/nativedialogs.cpp`) |
| `tools/make_testdata.py` | erzeugt realistische Test-Stapel mit OCR-Textlage |
| `tools/mock_paperless.py` | kleine Paperless-Attrappe zum Testen des Uploads (Token `secret`) |
| `docs/ARCHITEKTUR.md` | Architektur: Crates, Threads, Datenfluss, Dateiformate |
| `docs/ENTSCHEIDUNGEN.md` | Entscheidungsprotokoll |

## Entwicklung und Releases

Neue Funktionen entstehen auf einem Feature-Branch und kommen per Pull Request nach `main`:

1. `git switch -c feat/mein-feature`, entwickeln, pushen, Pull Request öffnen – **CI** baut und testet.
2. Pull Request als **Squash-Merge** übernehmen. Der Titel wird zur Commit-Nachricht: `feat: …` → neue Nebenversion, `fix: …` → Patch, `feat!: …` → Hauptversion.
3. Danach baut **Release** automatisch das Debian-Paket, setzt die Version, taggt und veröffentlicht ein GitHub-Release. Sortex findet es über „Über Sortex → Nach Updates suchen“ und installiert es dort mit „Update installieren“ (Passwortabfrage über pkexec).

Einmalig nach dem Anlegen des Repositorys:

```bash
gh repo create sortex --private --source . --push
# nur Squash-Merges erlauben
gh repo edit --enable-squash-merge --enable-merge-commit=false --enable-rebase-merge=false --delete-branch-on-merge
```

Branch-Schutz für `main` (Einstellungen → Branches): Pull Request vor dem Merge verlangen, Status-Check „CI / build-test“ verlangen. Damit die Release-Pipeline die neue Versionsnummer zurückschreiben kann, GitHub Actions vom Schutz ausnehmen (oder ein Token mit Push-Recht als Secret hinterlegen). In den Einstellungen von Sortex die Update-Adresse auf das Repository setzen, z. B. `https://github.com/<besitzer>/sortex`.

## Lizenz

AGPL-3.0-or-later (wegen der eingebundenen PDF-Bibliothek MuPDF).
