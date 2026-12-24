<p align="center">
  <img src="app/assets/icon.png" width="72" alt="">
</p>

<h1 align="center">Fenstead</h1>

<p align="center">
  Ein ruhiges Desktop-Studio zum Schreiben von Geschichten mit einem KI-Partner.<br>
  Natives Rust mit egui/eframe für Windows.<br>
  <strong>Entwürfe unter deiner Kontrolle · Lokale Bibliothek · Keine Telemetrie</strong>
</p>

<p align="center">
  <a href="https://github.com/truekry/Fenstead/releases/latest"><strong>Download für Windows x64</strong></a> ·
  <a href="#schnellstart">Schnellstart</a> ·
  <a href="#ki-partner-verbinden">KI-Partner</a> ·
  <a href="#schreiben-mit-fenstead">Schreiben</a> ·
  <a href="#export">Export</a> ·
  <a href="https://github.com/truekry/Fenstead/issues">Problem melden</a> ·
  <a href="README.md">English</a>
</p>

![Fensteads Bibliotheksseite](app/shots/rework/01-title-1440x900.png)

**Version 1.0.0** schärft die Oberfläche, festigt Speichern und Wiederherstellung und vollendet die Exportformatierung. Der geplante Funktionsumfang steht. Künftige Aktualisierungen konzentrieren sich auf bedeutende Fehler und von Nutzern gewünschte Funktionen.

## Was Fenstead ist

Fenstead ist ein ruhiges Desktop-Studio zum Schreiben von Prosa mit einem KI-Partner. Deine Bibliothek ist die Startseite; von dort füllen vier Seiten das Fenster: **Write**, **Lorebook**, **Export** und **Settings**.

- **Ein Schreibtisch für Prosa, kein Chatfenster.** Kapitel liegen in einer Bibliothek; die Seitenleiste listet Kapitel, in der Mitte steht das Manuskript, und KI-Antworten erscheinen als Entwürfe, die du annimmst oder verwirfst. **Continue**, **Generate chapter**, **Rewrite**, **Elaborate**, **Summarise**, **Proofread** und ein Assistent pro Kapitel sind eingebaut.
- **Gedächtnis und Lore für das ganze Buch.** Jedes Kapitel bekommt eine Zusammenfassung; die neuesten Zusammenfassungen und ein Recap der älteren gehen mit jeder Anfrage mit. Ein Lorebook pro Geschichte mit Kategorien, Aliasen, Trigger-Wörtern und Pinning liefert festgelegte Fakten, und erwähnte Namen werden auf der Seite unterstrichen.
- **Export unter deiner Kontrolle.** Ein PDF mit Cover, Titelseite, Inhaltsverzeichnis und Lesezeichen; Word `.docx`; EPUB; oder UTF-8-Textdateien pro Kapitel. Inline-Tags `[b]`, `[i]`, `[u]` und `[center]` werden in PDF, Word und EPUB formatiert und in der Textausgabe entfernt.
- **Einstellungen und Erscheinungsbilder.** Die Looks White, Paper und Corpo, Cover als PNG oder JPEG, gesperrte Phrasen, bearbeitbare Prompts, Sampling-Regler und Erzähl-Einstellungen pro Geschichte: Perspektive, Stil, Zeitform, Inhaltseinstufung und Hausregeln.
- **Lokal by design.** Kein Konto und keine Cloud. Fenstead spricht mit jeder OpenAI-kompatiblen API, lokal oder entfernt, und fällt ohne Endpunkt auf einen Demo-Autor zurück. Änderungen werden automatisch gespeichert, pro Bibliotheksordner läuft nur eine Instanz, der API-Key ist an diesen Rechner und dieses Konto gebunden, und es werden keine Telemetriedaten gesendet.

## Schnellstart

1. Lade **`Fenstead-1.0.0.exe`** von der [Release-Seite](https://github.com/truekry/Fenstead/releases/latest) herunter und doppelklicke die Datei. Sie ist eine einzelne portable Anwendung; eine Installation ist nicht nötig. Die Datei ist nicht signiert, Windows SmartScreen fragt beim ersten Start deshalb möglicherweise nach.
2. Optional: Öffne **Settings → AI Settings** und verbinde einen Endpunkt – oder lass **Endpoint address** leer, um den eingebauten Demo-Autor auszuprobieren.
3. Wähle auf der Bibliotheksseite **New story**, gib eine Prämisse ein und stelle die Erzählweise ein. Eine neue Geschichte beginnt ohne Kapitel.
4. Schreibe das erste Kapitel oder wähle **Generate chapter**. KI-Text erscheint als Entwurf; erst **Accept** ändert das Manuskript. Auf der Seite **Export** schreibst du PDF, Word, EPUB oder einzelne Textdateien pro Kapitel.

**Voraussetzungen:** Windows x64. Für die ausführbare Datei sind weder ein Konto noch eine separate Laufzeitumgebung nötig. Bücher und Einstellungen werden automatisch unter `%APPDATA%\Fenstead` gespeichert; mit `FENSTEAD_DATA_DIR` wählst du einen anderen Ordner. [English guide](README.md).

## KI-Partner verbinden

Fenstead spricht mit jeder OpenAI-kompatiblen API, lokal oder entfernt. In **Settings → AI Settings**:

1. Trage die **Endpoint address** ein oder nutze einen der folgenden Anbieter.
2. Füge einen **API-Key** ein, falls der Dienst einen verlangt. Er wird für dieses Windows-Konto und diesen Rechner versiegelt.
3. Klicke auf **Test connection**. Sobald der Endpunkt antwortet, wähle ein **Modell** aus der Liste.
4. Meldet der Endpunkt sein Kontextfenster, übernimmt Fenstead es automatisch. Passe Antwortlänge, Sampling und Blockgröße der Zusammenfassungen an dein Modell an.

| Anbieter | Beispieladresse | Hinweise |
| --- | --- | --- |
| **Demo-Autor** | Leer lassen | Arbeitet offline mit einem eingebauten Autor; praktisch zum Ausprobieren und für Screenshots |
| **LM Studio** | `http://localhost:1234/v1` | Lokale Modelle |
| **Ollama** | `http://localhost:11434/v1` | Lokale Modelle |
| **KoboldCpp / llama.cpp** | `http://localhost:5001/v1` | Die Adresse deines Servers mit `/v1` am Ende |
| **Entfernter Dienst** | OpenAI-kompatible URL des Dienstes | Benötigt möglicherweise einen API-Key |

## Schreiben mit Fenstead

| Aktion | Was passiert |
| --- | --- |
| **Continue** | Schreibt in einen farblich abgesetzten Entwurf unter dem Kapitel. Erst **Accept** ändert das Manuskript; **Delete**, **Retry** und **Stop** stehen direkt daneben. |
| **Generate chapter** | Baut aus Prämisse, letzten Zusammenfassungen und Lorebook ein neues Kapitel, Block für Block. Das Ende wird vor dem ersten Satz geplant. Ein Stopp behält die fertigen Blöcke. |
| **Rewrite / Elaborate** | Markiere eine Passage und ersetze nur diese Zeilen, mit je einem Absatz Kontext davor und danach. Der Standardprompt für Elaborate dehnt die Passage aus, statt die ganze Szene neu zu schreiben. |
| **Summarise** | Starte die Zusammenfassung über das Rechtsklick-Menü des Kapitels oder den Edit-Dialog. Der neue Text streamt mit Fortschritt und Stopp-Knopf im Kapitel-Dialog; fertige Blöcke überleben einen gestoppten Lauf. |
| **Proofread** | Prüft Rechtschreibung und Grammatik Absatz für Absatz. Nur exakte Korrekturen werden übernommen; Ratschläge oder eine Umschreibung lassen den Absatz unverändert. |
| **Chapter chat** | Jedes Kapitel hat eine eigene Unterhaltung. Frag nach einer Einschätzung, lass eine Zusammenfassung vorschlagen, Lore-Fakten herausziehen oder eine Figur, einen Ort oder einen Gegenstand erfinden. Jede Aktion wartet auf **Accept**, **Deny** oder **Retry**. |

- **Steering:** Sag dem Partner, wohin die nächste Passage gehen soll – ein Sturm, ein Geständnis, eine ruhigere Szene – oder lass das Feld leer und das Modell entscheiden. Das Feld ist optional und wird nach dem Annehmen eines Entwurfs geleert.
- **Gedächtnis für das ganze Buch:** Jedes Kapitel bekommt seine eigene Zusammenfassung. Die neuesten gehen vollständig mit, ältere verdichten sich zu einem „Story so far“-Recap, und jede Anfrage trägt Recap, letzte Zusammenfassungen und das offene Kapitel. Lange Kapitel werden blockweise zusammengefasst; spätere Blöcke sehen die früheren Zusammenfassungen, damit Namen erhalten bleiben.
- **Prämisse der Geschichte:** Point of View, Prose Style, Tense, Content Rating und House Rules werden beim Anlegen gewählt und lassen sich in Story details ändern. Sie gehen mit der Prämisse in jede Prosa-Anfrage ein.
- **Banned Phrases:** Wörter oder Phrasen eintragen, die die KI nie benutzen soll, und jede einzeln ein- oder ausschalten. Eingeschaltete Phrasen gehen mit Continue, Rewrite, Elaborate und generierten Kapiteln mit.
- **Lore auf der Seite:** Der Knopf **Lore** in der Typ-Leiste unterstreicht jeden Lorebook-Namen, Alias und Trigger mit einer grünen gepunkteten Linie. Klicke ein markiertes Wort mit der rechten Maustaste und wähle **Lorebook**, um den Eintrag zu öffnen.

| Schreiben | Assistenten-Chat |
| :---: | :---: |
| [![Ein Kapitel mit Formatierungsleiste und Entwurfsbereich schreiben](app/shots/rework/03-write-1440x900.png)](app/shots/rework/03-write-1440x900.png) | [![Ein Kapitel mit dem Assistenten besprechen](app/shots/rework/22-chapter-chat-1440x900.png)](app/shots/rework/22-chapter-chat-1440x900.png) |

## Lorebook

Jede Geschichte hat ihr eigenes Lorebook. Kategorien, Aliase, Trigger-Wörter und Pinning halten festgelegte Fakten für die KI verfügbar.

- **Karten auf einen Blick:** Einträge liegen in einem responsiven Raster aus 3:2-Karten. Namen umfassen bis zu zwei Zeilen, Beschreibungen zeigen eine Vorschau, Aliase und Trigger stehen am unteren Rand. Ein Klick öffnet den vollständigen Eintrag; ein Rechtsklick öffnet Anheften, Bearbeiten und Löschen.
- **Für längere Listen gemacht:** Die Reihen bleiben auch mit 10 oder mehr Einträgen und zwischen 1040×680 und 1920×1080 sauber ausgerichtet. Lange Beschreibungen lassen sich im Editor scrollen, während Save und Cancel sichtbar bleiben.
- **Was mit einer Anfrage mitreist:** Erwähnte oder angeheftete Einträge gehen mit jeder Anfrage mit, damit die KI den aufgestellten Fakten folgen kann.
- **Sichere Aktualisierungen:** Fenstead prüft vorgeschlagene Namen und Aliase vor dem Speichern gegen vorhandene Einträge. Bestehende Fakten, Aliase, Trigger, Kategorie und Pinning bleiben erhalten; wiederholte Fakten werden übersprungen. Erfundene Einträge tragen im Lorebook die Kennzeichnung **invented**. Mehrdeutige oder widersprüchliche Treffer müssen geprüft werden.

| Lorebook | Story details |
| :---: | :---: |
| [![Lorebook-Einträge als 3:2-Karten](app/shots/rework/05-lorebook-1440x900.png)](app/shots/rework/05-lorebook-1440x900.png) | [![Prämisse und Erzählweise einer Geschichte bearbeiten](app/shots/rework/17-story-editor-1440x900.png)](app/shots/rework/17-story-editor-1440x900.png) |

## Export

Auf der Seite **Export** wählst du ein Format für das ganze Buch oder eine Textdatei pro Kapitel:

| Format | Was du erhältst |
| --- | --- |
| **PDF** | Eine Datei mit Titelseite, Inhaltsverzeichnis und einem Lesezeichen pro Kapitel. Ein gesetztes Cover wird vorangestellt. Zeichen außerhalb von WinAnsi (etwa Emojis) erscheinen als `?`; nimm dafür DOCX oder EPUB. |
| **Word (`.docx`)** | Titelseite, Inhaltsverzeichnis und jedes Kapitel als Heading 1, mit echtem Fett, Kursiv, Unterstreichung und zentrierten Absätzen. |
| **EPUB (`.epub`)** | Ein E-Book mit Cover-Seite, Titelseite, Inhaltsverzeichnis und einem Kapitel pro Abschnitt. |
| **Text pro Kapitel** | UTF-8-Dateien wie `Buch_01_Ankunft.txt`. Ab 100 Kapiteln wechselt die Nummerierung auf `001`, `002` usw.; nutze einen neuen Ordner, damit alte und neue Dateien sich nicht vermischen. |

PDF, Word und EPUB setzen `[center]`, `[b]`, `[i]` und `[u]` um, auch verschachtelt und mitten im Satz. Aus `[i]dinokm[/i], [i]drem[/i] and [i]lok[/i]` werden drei kursiv gesetzte Wörter mit normaler Interpunktion. `[center]` zentriert den Absatz. Der Text-Export entfernt erkannte Tags; unbekannte Klammern wie `[Notiz]` bleiben wörtlich erhalten. Das Manuskript selbst wird durch einen Export nie verändert.

Existiert eine Zieldatei bereits, fragt Fenstead vor dem Ersetzen nach und prüft vor dem Schreiben die aktive Geschichte und die Zieldateien erneut. Eine inzwischen geänderte oder neu hinzugekommene Datei wird erneut zur Bestätigung aufgelistet; eine gesperrte Datei meldet den Fehler und behält ihren alten Inhalt.

| Export | Settings: AI Settings |
| :---: | :---: |
| [![Exportformat wählen und die Dateien in der Vorschau prüfen](app/shots/rework/13-export-1440x900.png)](app/shots/rework/13-export-1440x900.png) | [![KI-Endpunkt, Modell und Sampling einstellen](app/shots/rework/09-settings-connection-1440x900.png)](app/shots/rework/09-settings-connection-1440x900.png) |

## Aktualisieren, Backup und Rollback

Fenstead ist portabel, die Bibliothek liegt aber im Windows-Profil. Schließe Fenstead und sichere deine Daten vor einer Aktualisierung. Bewahre `Fenstead-1.0.0.exe` neben älteren Fassungen auf, wenn du einfach zurückrollen möchtest; jede Version bleibt auf der [Release-Seite](https://github.com/truekry/Fenstead/releases).

| Aufbewahren | Enthält |
| --- | --- |
| `%APPDATA%\Fenstead\config.json` | Einstellungen, Endpunkt, Modell, Prompts und Sampling |
| `%APPDATA%\Fenstead\secrets.pepper` | Rechner- und Kontobindung des versiegelten API-Keys. Zusammen mit `config.json` aufbewahren; ohne diese Datei muss der Key neu eingegeben werden |
| `%APPDATA%\Fenstead\stories\` | Eine JSON-Datei pro Buch sowie Cover und Cover-Vorschaubilder |
| `%APPDATA%\Fenstead\trash.json` | Zuletzt gelöschte Bücher, Kapitel und Lore-Einträge |

Für eine Neuinstallation kopierst du diesen Ordner oder richtest `FENSTEAD_DATA_DIR` auf einen Bibliotheksordner. Eine kopierte `config.json` öffnet auf einem anderen PC, nicht aber ihr versiegelter API-Key; gib den Key dort neu ein. Eine ältere **Folio**-Bibliothek wird beim ersten Start übernommen, und eine alte `library.json` bleibt als `library.json.migrated-*` erhalten.

## Problembehandlung

<details>
<summary><strong>Der KI-Partner antwortet nicht</strong></summary>

- Prüfe, ob der lokale Server läuft und ob die Endpunktadresse mit `/v1` endet, sofern dein Backend das erwartet.
- Klicke in **Settings → AI Settings** auf **Test connection**. Sobald eine Antwort kommt, wähle in der Liste ein **Modell**.
- Verlangt der Endpunkt einen Key, füge ihn unter **API key** ein. Bei einem lokalen Server im Heimnetz ist das oft nicht nötig.
- Wird der Platz knapp, verringere die Antwortlänge, kürze den Prompt oder trage das Kontextfenster des Modells ein. Die Kapitelgenerierung reserviert bei bekanntem Kontextfenster genug Antworttokens für jeden Block.

</details>

<details>
<summary><strong>Ein Entwurf, eine Zusammenfassung oder eine Korrektur wurde nicht fertig</strong></summary>

- **Stop** behält empfangenen Text oder fertige Blöcke zur Prüfung. Ein gestoppter Prosa-Entwurf bleibt mit Retry und Delete unter dem Kapitel.
- Eine verspätete Antwort ändert das Kapitel nach Stop nicht mehr. Proofreading übernimmt nur exakte Korrekturen; eine Umschreibung oder ein Ratschlag lässt den Absatz unverändert.
- KI-Ausgaben sind nicht deterministisch. Prüfe erfundene Details, Korrekturen, Namen und Zusammenfassungen, bevor du sie annimmst.
- Kapitelzusammenfassungen und Lore-Vorschläge werden nie ohne Bestätigung übernommen.

</details>

<details>
<summary><strong>Speichern, fehlende Dateien oder der Papierkorb</strong></summary>

- Änderungen werden nach einer kurzen Pause automatisch gespeichert. Scheitert das Speichern beim Schließen des Fensters, bietet Fenstead **Keep editing** oder **Close anyway** an.
- Eine Datei, die nicht gelesen werden kann, wird als `*.broken-*` beiseitegelegt; die anderen Bücher laden weiter. Lässt sich ein Buch nicht speichern, prüfe Ordnerrechte und ob ein anderes Programm die Datei geöffnet hält.
- Ein gelöschtes Buch wird nach „Recently deleted“ kopiert, bevor seine Datei entfernt wird. Beim Wiederherstellen wird zuerst das Buch gespeichert und dann die Kopie im Papierkorb entfernt. Eine gesperrte `trash.json` verhindert das Löschen, statt das Backup zu riskieren.
- Nur eine Fenstead-Instanz kann einen Bibliotheksordner verwenden. Ein zweiter Start holt das laufende Fenster nach vorn.

</details>

<details>
<summary><strong>Exporte: fehlende Dateien, Formatierung oder Überschreibfragen</strong></summary>

- Schließe die Zieldatei in deinem PDF-Betrachter oder Editor, bevor du sie überschreibst; eine gesperrte Datei meldet den Fehler und bleibt unverändert.
- Hat sich der Ordner geändert, nachdem du die Überschreibfrage geöffnet hast, listet Fenstead die aktuellen Dateien erneut auf. Prüfe die Liste und wähle noch einmal **Replace files**.
- Inline-`[b]`, `[i]`, `[u]` und `[center]` werden in PDF, DOCX und EPUB formatiert und in TXT entfernt. Unbekannte Klammern bleiben erhalten. Für Zeichen außerhalb von WinAnsi nutzt du DOCX oder EPUB; im PDF erscheinen sie als `?`.
- Text-Exporte sortieren Kapitelnummern auch bei 100 oder mehr Kapiteln richtig. Exportiere beim Umstieg von einer älteren zweistelligen Nummerierung in einen neuen Ordner.
- Exporte aus älteren Versionen sollten erneut erstellt werden, um die Formatierungskorrekturen zu übernehmen.

</details>

<details>
<summary><strong>Aus dem Quelltext bauen, Tests und Projektstruktur</strong></summary>

Voraussetzungen: aktuelles stabiles Rust (Edition 2021). Gebaut und getestet mit Rust 1.99.

```bash
cd app
cargo build --release
```

Die ausführbare Datei liegt danach unter `app/target/release/fenstead.exe`. Unter Windows findet `build.rs` den Ressourcencompiler (`rc.exe` für MSVC, `windres` für GNU) und bettet Icon und Versionsdaten ein. Ohne SDK baut das Projekt trotzdem; die EXE trägt dann das Standard-Icon, das Fenster zeigt aber weiterhin das Fenstead-Logo.

Die Offline-Suite startest du mit:

```bash
cd app
cargo test
```

Die reguläre Windows-Suite umfasst 543 Offline-Tests. Weitere 19 Tests sind optional. Zwei deutsche Live-Tests decken Kapitelgedächtnis und Lorebook-Aktualisierungen mit erfundenen Kapiteln gegen einen lokalen OpenAI-kompatiblen Endpunkt ab, der mindestens 32.768 Kontexttokens meldet:

```bash
FOLIO_LAN_URL=http://localhost:1234/v1 cargo test ai::tests::lan::german_lan_ -- --ignored --test-threads=1
```

`FOLIO_LAN_MODEL` und `FOLIO_LAN_API_KEY` sind optional; ohne Modellname antwortet das geladene Modell des Endpunkts. Unter Windows-PowerShell setzt du die Variable vorher mit `$env:FOLIO_LAN_URL="http://localhost:1234/v1"`. Die Ergebnisse hängen von Modell und Einstellungen ab. Für die manuelle Prompt-Auswertung gibt es `FOLIO_LAN_URL=... cargo test ai::tests::prompt_eval -- --ignored --nocapture --test-threads=1`.

```text
app/
├── src/
│   ├── app/        Fenster: obere Leiste, Tabs, Titelmenü, Kapitel, Editor,
│   │               ganze Seiten, Dialoge und zustandsbezogene Aktionen;
│   │               ui/ enthält Seiten und Fenster
│   ├── ai/         Prompts, Endpunkt, Streaming, Lore-Vorschläge, Korrektur,
│   │               Budgets und Demo-Autor
│   ├── model/      Bibliothek, Story/Kapitel/Entwurf, Einstellungen, Cover, Keys,
│   │               Store (config.json, eine Datei pro Buch), Instanzschutz, Export
│   ├── pdf/        kleiner PDF-Writer ohne externe Abhängigkeiten
│   ├── theme.rs    die drei Looks: White, Paper und Corpo
│   ├── fonts.rs    Systemschriften
│   ├── folder.rs   Ordner im Explorer öffnen
│   └── main.rs     Start, Fenster, Icon, Screenshot-CLI
├── assets/         Icons und die Windows-Ressourcendatei
├── tools/          make_icon.py
├── shots/          Screenshots, darunter shots/rework/
├── build.rs        Icon und Versionsdaten in der EXE
├── Cargo.toml
└── Cargo.lock
```

Die Screenshots sind ein Debug-Build-Werkzeug: Release-Builds ignorieren die Screenshot-Variablen. Wähle eine Ansicht mit `FENSTEAD_VIEW`, mehrere Schritte mit `FENSTEAD_STEPS`, die Fenstergröße für einen Shot mit `FENSTEAD_WINDOW` und erzwinge mit `FENSTEAD_THEME` `white`, `paper` oder `corpo`. Die früheren `FOLIO_*`-Namen funktionieren weiterhin als Alias.

```powershell
cd app
$env:FENSTEAD_STEPS = "title@1440x900,write@1440x900,lorebook@1440x900,settings@1440x900,export@1440x900"
.\target\debug\fenstead.exe --shots .\shots\rework
Remove-Item Env:FENSTEAD_STEPS
```

Weitere Screenshots liegen in `app/shots/rework/`, darunter die 1040×680-Fassungen. Die Offline-Suite deckt unter anderem den SSE-Stream samt Abbruch und Fortsetzung, den Entwurfs-Lebenszyklus, die Prompt-Zusammensetzung, das Lorebook-Matching, blockweise Zusammenfassungen samt Merge, das Laden älterer Bibliotheken, die Migration auf eine Datei pro Buch, Story-/Kapitel-/Lore-Keys, die Screenshot-Zuordnung sowie PDF, DOCX und EPUB ab.

</details>

## Lizenz und Mitwirkende

Die eigenen Beiträge zu Fenstead stehen unter der [MIT-Lizenz](LICENSE). Fenstead wurde von **truekry** mit KI-Unterstützung erstellt und nutzt Rust, egui/eframe und weitere Open-Source-Crates; Fremdbibliotheken behalten ihre eigenen Lizenzen in `Cargo.lock`. Fenstead enthält keine KI-Modelle oder Stimmen. Modelle und Dienste, die du verbindest, unterliegen deren eigenen Bedingungen.

- **truekry** – Idee, Design, Anforderungen, Auswahl der Funktionen, Tests und Abnahme. Jede Entscheidung darüber, was die App können soll und was gut genug ist, kam von hier.
- **DeepSeek V4.1 Flash** – Code, Tests und Dokumentation, geschrieben mit dem Autor in OpenCode: Modulaufteilung, GUI-Umbau, Fehlersuche mit Regressionstests, blockweise Zusammenfassungen und geteilte Ablage mit Story-Keys.
- **OpenAI Codex** – KI-Unterstützung für 0.5.1 bei der Fehlerprüfung, den Kapitelzusammenfassungen und der Kontextplanung, der Feldübernahme und Duplikatprüfung im Lorebook sowie den Regressionstests.

Fenstead hieß früher **Folio**. Die Umbenennung umfasst die ausführbare Datei, den Datenordner und die Exporte; eine vorhandene Folio-Bibliothek wird beim ersten Start übernommen. Der Quelltext wird bewusst nicht als „von einer KI erzeugt“ versteckt: Die Module sind kommentiert, die Tests sind lesbar, und wer daran arbeitet, soll das mit vollem Bild tun können.
