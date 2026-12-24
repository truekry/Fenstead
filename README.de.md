# Fenstead – Story Studio

[English documentation](README.md)

![Version](https://img.shields.io/badge/version-1.0.0-blue)
![Plattform](https://img.shields.io/badge/platform-Windows-lightgrey)
![Lizenz](https://img.shields.io/badge/license-MIT-green)
![Rust](https://img.shields.io/badge/Rust-2021-orange)

**Ein ruhiges Desktop-Studio zum Schreiben von Geschichten mit einem KI-Partner.**
Bibliothek, Kapitel-Schreibtisch, Lorebook und ein Assistenten-Chat - als natives
Rust-Programm (egui/eframe) für Windows.

![Fenstead – Titelseite](app/shots/rework/01-title-1440x900.png)

> **Transparenz** – **truekry** leitet das Projekt und verantwortet Idee,
> Design, Anforderungen und Abnahme. **DeepSeek V4.1 Flash** schrieb den
> ursprünglichen Code, die Tests und die Dokumentation in OpenCode.
> **OpenAI Codex** unterstützte bei der Fehlerprüfung, den Kapitelzusammenfassungen,
> dem Lorebook und den Tests für 0.5.1.

## Was Fenstead ist

In der Bibliothek wählst du eine Geschichte. Auf der Schreibseite liegen links
die Kapitel, in der Mitte der Text und rechts der KI-Chat. Die KI liefert einen
**Entwurf**, den du annehmen oder verwerfen kannst. Das Lorebook hat eine
eigene Seite mit Karten im Format 3:2. Ein Klick öffnet den vollständigen
Eintrag, ein Rechtsklick das Menü zum Anheften, Bearbeiten oder Löschen.

Die App läuft ohne Konto und ohne Cloud. Sie spricht mit jeder
OpenAI-kompatiblen API – einem lokalen Modell im Heimnetz genauso wie einem
entfernten Dienst. Ohne eingerichteten Endpunkt schreibt ein Demo-Autor, damit
sich alles ausprobieren lässt.

**Version 1.0.0** speichert Änderungen automatisch.

### Warum der neue Name

Die App hieß früher **Folio**. Dieser Name war bereits von anderen Programmen
und Websites belegt, deshalb wurde sie in **Fenstead** umbenannt, um nicht unter
einem bereits vergebenen Namen zu erscheinen. Die Umbenennung umfasst auch die
EXE, den Datenordner und die Exporte; eine vorhandene Folio-Bibliothek wird beim
ersten Start übernommen.

## Neu in 1.0.0

- **Lorebook.** Die Karten behalten beim Vergrößern und Verkleinern das Format
  3:2. Lange Beschreibungen lassen sich im Editor scrollen, während Speichern
  und Abbrechen sichtbar bleiben.
- **KI-Texte.** Bei bekanntem Kontextfenster bekommen generierte Kapitelblöcke
  ein eigenes Antwortbudget passend zum Wortziel. Für normale Schreibaufträge
  bleibt das eingestellte Limit erhalten. Die Standardprompts geben genauer vor,
  wie die KI Passagen erweitert, Verneinungen in Zusammenfassungen erhält und
  bestehende Lorebook-Einträge um neue Fakten ergänzt.
- **Speichern und Wiederherstellen.** Scheitert das Speichern beim Schließen,
  kannst du weiterarbeiten oder ungesicherte Änderungen ausdrücklich verwerfen.
  Vor dem Löschen eines Buchs sichert Fenstead eine Kopie im Papierkorb.
  Beschädigte Papierkorbdateien bleiben als Sicherung erhalten.
- **Schreiben.** Beim Rückgängigmachen einer Ersetzung oder Korrektur bleiben
  nachträglich bearbeitete Kapitel erhalten. Nach einem Stopp kannst du den
  empfangenen Entwurf prüfen. Fortschritt und Fehler gehören zum jeweiligen Kapitel.
- **Export.** Lange Wörter bleiben innerhalb der PDF-Seitenränder. DOCX und EPUB
  filtern ungültige XML-Zeichen. Textdateien lassen sich auch bei 100 oder mehr
  Kapiteln in der richtigen Reihenfolge sortieren. PDF, Word und EPUB setzen
  `[b]`, `[i]`, `[u]` und `[center]` im Satz und über ganze Zeilen um; TXT
  entfernt die Tags. Vor dem Überschreiben prüft Fenstead die aktive Geschichte
  und die Zieldateien erneut.

## Neu in 0.5.1

- **Lorebook.** Fenstead prüft Namen und Aliasse beim Einlesen und beim
  Übernehmen. Eindeutige Treffer können eine falsche Neuanlage der KI
  korrigieren. Mehrdeutige Zuordnungen erfordern eine Prüfung. Bereits
  gespeicherte Dubletten bleiben unverändert. Fenstead erkennt bekannte
  Kategoriezusätze wie `[Character]` in den Namen aus KI-Antworten.
- **Felder.** Chat und Textauswahl ergänzen Fakten, Aliasse und Auslöser.
  Vorhandene Werte bleiben erhalten. Häufige deutsche Feldnamen werden
  erkannt. Der Auswahldialog übermittelt die vollständige Markierung.
  Der Chat kennzeichnet gekürzte Kapitelauszüge.
- **Kapitelgedächtnis.** Die neuen Standardwerte sind 200 Wörter je Block
  und bis zu 10 % der Kapitelwortzahl für die Zusammenführung. Bei kurzen
  Kapiteln hat das Minimum von 150 Wörtern Vorrang. Eigene Einstellungen
  bleiben erhalten. Größere Kontextfenster bieten mehr Raum für frühere Kapitel.
  Der Standardprompt verlangt die Sprache des Ausgangstextes. Beim Zusammenführen
  hebt Fenstead Sätze zu Rufnamen, Bedingungen und offenen Fragen hervor.
- **Kontext und Planung.** Systemtext, Verlauf und Antwort fließen in die
  Budgetrechnung ein. Sehr lange Passagen ohne Satzzeichen werden aufgeteilt.
  Abgeschnittene Zusammenfassungen werden erneut angefordert. Scheitert die
  Zusammenführung, bleiben die fertigen Blocktexte erhalten. Die Kapitelnummer
  im Planungsprompt ist korrigiert.

## Neu in 0.5.0

0.5.0 ist der GUI-Umbau und der neue Name. Aus Folio wird **Fenstead**; die
vorhandene Bibliothek, die Einstellungen und die Bücher ziehen beim ersten Start
mit um.

- **Vier Seiten statt Panels.** Write, Lorebook, Export und Settings füllen
  jeweils das Fenster. Das Titel-Menü ist die Startseite; **Home** und der
  Storytitel führen dorthin zurück, und dort verschwinden die Tabs.
- **Stories leben im Titel-Menü.** Die Write-Seitenleiste listet nur Kapitel;
  **Löschen** liegt am Mülleimer-Symbol unten links und öffnet ein Fenster.
- **Lorebook und Export sind ganze Seiten**, mit Suche, Filtern und responsive
  Kartenraster bzw. Exportformular mit Vorschau.
- **Settings hat drei Kategorien** – General, AI Settings und Prompts –, wobei
  der Prompt-Editor direkt in der Seite steht.
- **Eine Zusammenfassung gehört zum Kapitel.** Sie entsteht über das
  Rechtsklick-Menü des Kapitels oder den Edit-Dialog; eine vorhandene fragt vor
  dem Überschreiben nach.
- **Titelbilder.** PNG oder JPEG im Story-Editor wählen; PDF und EPUB beginnen
  mit dem Cover.
- **Der Name ist überall.** Fenstertitel, EXE, DOCX-/PDF-Metadaten, Datenordner
  (`%APPDATA%\Fenstead`, migriert von `%APPDATA%\Folio`) und Standard-Exportordner
  folgen Fenstead.
- **Klick auf die Versionsnummer** unten in der Write-Seitenleiste öffnet
  **Settings → About** mit dem GitHub-Link des Projekts.
- **Banned Phrases** in den Settings: Wörter oder Phrasen eintragen, die die KI
  nie benutzen soll, jede per Klick an- oder abschalten; nur die eingeschalteten
  gehen mit Continue, Rewrite, Elaborate und generierten Kapiteln mit.
- **Volle Sampling-Regler** in den AI Settings: Temperature, Top P, Top K, Min P,
  Top A, Repetition Penalty, Frequency Penalty und Presence Penalty, jeweils mit
  kurzem Tooltip.
- **Erzähl-Einstellungen für jede Story.** Point of View, Prose Style, Tense,
  Content Rating und House Rules werden beim Anlegen gewählt, lassen sich später
  in den Story-Details ändern und gehen mit der Prämisse in jede Prosa-Anfrage.
  Der Prompt-Block, der früher „Story bible“ hieß, heißt jetzt **Premise**.
  Eine Story anzulegen öffnet sich als ganze Seite, nicht als kleiner Dialog.
- **Neue Stories starten leer.** Eine neue Story hat keine Kapitel; das erste
  kann getippt oder über „Generate chapter“ erzeugt werden.
- **Summary-Korrekturen.** Ein Start öffnet den Kapitel-Dialog und streamt den
  Text dort; die Überschreiben-Frage schließt sich nach der Antwort; jeder Block
  eines langen Kapitels wird gelesen und keine Zusammenfassung am Ende
  abgeschnitten; Zusammenfassungen nutzen eine sachliche Stimme statt der
  Prosa-Stimme. Die Länge ist ein Bereich — standardmäßig mindestens 150 Wörter,
  höchstens 5 % des Kapitels — und beide Grenzen sind in den Settings änderbar.
  Spätere Blöcke sehen außerdem die früheren Block-Zusammenfassungen, damit
  Namen erhalten bleiben statt zu „die Frau“ oder „der Mann“ zu werden.

## Neu in 0.4.0

0.4.0 ergänzt die Kapitel-Generierung. Fenstead plant das Kapitel mit der KI und
schreibt es dann Block für Block bis zum geplanten Ende.

- **Ein Kapitel auf Knopfdruck.** Titel (oder ein Vorschlag der KI), eine
  ungefähre Länge von 2.000 bis 12.000 Wörtern und optional Steering; Prämisse,
  die letzten Zusammenfassungen und das Lorebook kommen automatisch mit.
- **Erst planen, dann schreiben.** Der Plan nennt den Titel, das Ende, auf das
  das Kapitel zuläuft, und einen Beat pro Block. Danach schreibt Fenstead: Öffnung,
  Zuspitzung und einen kurzen Nachklang, der das Ende setzt.
- **Fehlende Zusammenfassungen** im letzten Fenster werden vor dem Start
  angeboten und können zuerst geschrieben werden.
- **Kontrolle während des Laufs.** Stop behält die fertigen Blöcke, Retry setzt
  am nächsten Block an, Delete entfernt das leere Kapitel und öffnet das Fenster
  wieder. Blöcke enden auf vollständigen Sätzen; ein Kapitel hat mindestens
  2.000 Wörter, ein Block mindestens 1.000.

## Neu in 0.3.0

0.3.0 ist die erste öffentliche Fassung seit 0.2.4 und fasst die Runden
0.2.5–0.2.9 zusammen. Sie bringt zwei Exportformate und die Bearbeitung, die
dem Kapitel gefehlt hat.

- **Word- und EPUB-Export.** Neben dem PDF schreibt Fenstead eine `.docx` mit
  Titelseite, Inhaltsverzeichnis und jedem Kapitel als Überschrift 1 oder ein
  `.epub` mit Titelblatt, Verzeichnis und einem Kapitel pro XHTML-Datei. Das
  Verzeichnis entsteht beim Export und ist beim Öffnen schon gefüllt;
  Seitenzahlen bleiben bei Word, OpenOffice oder dem Reader.
- **Suchen und Ersetzen im Buch.** Im Kapitel oder im ganzen Buch suchen,
  einzeln oder überall ersetzen, mit Wortstatistik und Rechtsklick-Menü.
- **Formatierung im Kapitel.** Fett, kursiv, unterstrichen und Listen bleiben
  beim Bearbeiten erhalten und gehen in den PDF- und Word-Export.
- **Eine Schriftwahl, die fürs Buch gilt** – in jedem Look.

## Neu in 0.2.9

Beim Klicken auf **B**, **I**, **U**, die Listenknöpfe oder die Schrift-/Größen-
Auswahl bleibt die Cursor- bzw. Auswahlposition im Kapitel erhalten. Die
Typ-Leiste gibt den Fokus an das Schreibfeld zurück, sodass direkt an derselben
Stelle weitergeschrieben werden kann.

## Neu in 0.2.8

**B**, **I** und **U** funktionieren jetzt auch ohne Markierung. Ein Klick bei
bloßem Cursor setzt den Stil für den nächsten getippten Text; der Knopf bleibt
aktiv, bis der Stil wieder ausgeschaltet, der Cursor bewegt oder Text markiert
wird. So lässt sich direkt in fett, kursiv oder unterstrichen weiterschreiben.

## Neu in 0.2.7

Die Schriftwahl gilt jetzt in jedem Look. Der Type-Dropdown ist immer aktiv; er
ändert Kapiteltext, Kapiteltitel und Entwurf, nicht die Oberfläche. White und
Corpo behalten ihre Sans-Schrift für die UI.

## Neu in 0.2.6

0.2.6 bringt Formatierung in die Kapitel: In der Typ-Leiste des Kapitels
sitzt eine sichtbare Formatierungsleiste mit **B**, **I**, **U** für den
markierten Text sowie Aufzählung (`•`) und Nummerierung (`1.`) für den
aktuellen oder markierten Absatz. Fett, kursiv und fett-kursiv nutzen echte
Systemschriftschnitte; Unterstreichung wird gezeichnet. Die Formatierung
überlebt normales Tippen, Einfügen, Rücktaste und die normalen
Kapitel-Aktualisierungen des Editors. Listen sind reine Textpräfixe
(`• ` / `1. `, `2. `), keine Rich-List-Metadaten – sie bleiben im Text sichtbar
und werden beim Export mitgeführt. Der PDF-Export übernimmt fett, kursiv,
fett-kursiv und Unterstreichung; Listen werden als Textpräfixe exportiert.

**Noch offen:** Eine Ausrichtung der Absätze (links/zentriert/rechts) gibt es
in 0.2.6 noch nicht. Der einzelne egui-Texteditor kann Absätze nicht
unabhängig ausrichten; dafür ist ein eigener Absatz-Editor nötig und der
nächste Schritt. Die lokale Reasoning-Endpoint-Korrektur aus 0.2.5 bleibt
enthalten.

Die Offline-Suite zählt jetzt 375 Tests: 361 bestanden, 14 ignoriert, 0 Fehler.

## Neu in 0.2.5

0.2.5 bringt dem Schreibfeld die Textbearbeitung aus WordPad: Suchen und
Ersetzen vollständig, eine Wortstatistik und ein Rechtsklick-Menü. 0.2.4 war
die vorherige Wartungsrunde.

- **Suchen und Ersetzen.** Suche nach ganzen Wörtern („Mira“ findet nicht
  „miracle“), einzelnes Ersetzen mit Sprung zum nächsten Treffer, Ersetzen im
  ganzen Kapitel und im ganzen Buch, `F3`/`Shift+F3` für nächsten/vorherigen
  Treffer und `Ctrl+H` für Find & Replace.
- **Statistik.** Die Wortzahl im Kopf des Kapitels zeigt beim Überfahren Wörter,
  Zeichen, Zeichen ohne Leerzeichen und Absätze.
- **Rechtsklick-Menü.** Kopieren (bei Markierung), Alles auswählen, Suchen und
  Ersetzen sind immer im Menü; bei Markierung zusätzlich Rewrite, Elaborate und
  Lore-Eintrag anlegen. Tastenübersicht beim Überfahren von „Type“.
- **Lokale Reasoning-Modelle.** `chat_template_kwargs` mit `enable_thinking:
  false` wird an den Endpunkt geschickt, damit Reasoning-Modelle (z. B. Qwen3)
  nicht mit leerer Antwort zurückkommen.

## Funktionen

- **Entwürfe unter deiner Kontrolle.** „Continue“ schreibt in einen farblich
  abgesetzten Entwurf unter dem Kapitel; erst **Accept** ändert das Manuskript.
  **Delete**, **Retry** und **Stop** stehen direkt daneben.
- **Ein ganzes Kapitel, geplant und geschrieben.** „Generate chapter“ baut aus
  Story-Bibel, den letzten Zusammenfassungen und dem Lorebook ein neues Kapitel,
  Block für Block. Das Ende wird geplant, bevor der erste Satz entsteht.
- **Steering und gezielte Rewrites.** Sag dem Partner, wohin die nächste Passage
  gehen soll – ein Sturm, ein Geständnis, eine ruhigere Szene – oder lass das
  Feld leer und das Modell entscheiden. Text markieren, Rewrite oder Elaborate:
  nur diese Zeilen werden ersetzt, mit je einem Absatz Kontext davor und danach.
- **Ein Assistent, der dieses Kapitel liest.** Ein eigener Chat pro Kapitel
  kann über die Seite sprechen, eine neue Zusammenfassung vorschlagen,
  Lore-Fakten herausziehen oder auf Wunsch eine neue Figur, einen Ort oder ein
  Item erfinden. Jede Aktion wartet auf Accept/Deny/Retry; erfundene Einträge
  tragen im Lorebook den Chip **invented**.
- **Ein Lorebook, das die Geschichte zusammenhält.** Kategorien, Aliase,
  Trigger-Wörter und Pinning. Erwähnte oder angeheftete Einträge reisen mit
  jeder Anfrage mit, damit die KI dem Buch nicht widerspricht.
- **Gedächtnis für das ganze Buch.** Jedes Kapitel bekommt seine eigene
  Zusammenfassung. Die neuesten gehen in voller Länge mit, die älteren
  verdichten sich zu einem „Story so far“-Recap, und jede Anfrage trägt Recap,
  letzte Zusammenfassungen und das offene Kapitel. Lange Kapitel werden
  blockweise zusammengefasst; ein gestoppter Lauf behält die fertigen Blöcke.
- **Korrekturlesen, das die Seite respektiert.** Rechtschreibung und Grammatik
  werden absatzweise geprüft; nur exakte Korrekturen werden übernommen. Ein
  Modell, das Ratschläge oder eine Umschreibung liefert, lässt den Absatz
  unverändert.
- **Export.** Ein PDF für das ganze Buch mit Inhaltsverzeichnis und Lesezeichen,
  eine Word-Datei (`.docx`), ein EPUB-Buch (`.epub`) oder eine Textdatei pro
  Kapitel. Das Verzeichnis wird beim Export als eine Zeile pro Kapitel
  geschrieben; Seitenzahlen überlassen wir Word, OpenOffice oder dem Reader,
  weil dort paginiert wird. Im PDF erscheinen Zeichen außerhalb von WinAnsi
  (etwa Emojis) als `?`. Für solche Texte eignen sich DOCX und EPUB.
  PDF, Word und EPUB erkennen `[center]`, `[b]`, `[i]` und `[u]`, auch
  verschachtelt und mitten im Satz. Aus `[i]dinokm[/i], [i]drem[/i] and
  [i]lok[/i] werden drei kursiv gesetzte Wörter mit normaler Interpunktion.
  `[center]` zentriert den Absatz. TXT entfernt die erkannten Tags und behält
  nur den lesbaren Text. Unbekannte Klammern wie `[Notiz]` bleiben erhalten.
  Textdateien heißen beispielsweise `Buch_01_Ankunft.txt`. Ab 100 Kapiteln
  beginnt die Nummerierung mit `001`. Ein neuer Zielordner verhindert, dass
  sich alte und neue Exporte mit unterschiedlicher Nummerierung vermischen.
- **Jeder OpenAI-kompatible Endpunkt.** Lokal oder entfernt. Die Lampe in der
  oberen Leiste zeigt, ob er antwortet, welches Modell läuft und wie groß sein
  Kontextfenster ist. Ohne Endpunkt hält ein Demo-Autor die App nutzbar.
- **Ruhig by design.** Kein Konto, keine Cloud. Der API-Key ist an diesen
  Rechner gebunden, und ein Fenster pro Bibliothek verhindert, dass zwei Kopien
  übereinander schreiben.

## Download

`Fenstead-1.0.0.exe` ist eine portable Windows-Anwendung – doppelklicken, keine
Installation. Die Datei ist nicht signiert, Windows SmartScreen fragt beim
ersten Start deshalb möglicherweise nach.

Veröffentlichte Versionen stehen auf der [Release-Seite](https://github.com/truekry/Fenstead/releases).

## Den KI-Partner verbinden

In den **Settings** (oben rechts; sie öffnen sich in der rechten Leiste):

1. **Endpoint** eintragen, zum Beispiel
   - LM Studio: `http://localhost:1234/v1`
   - Ollama: `http://localhost:11434/v1`
   - KoboldCpp oder llama.cpp-Server: die jeweilige lokale Adresse
   - ein entfernter, OpenAI-kompatibler Dienst
2. **Modell** eintragen (oder aus der Liste wählen, die der Endpunkt meldet).
3. Optional einen **API-Key**, falls der Dienst einen verlangt. Server im
   eigenen Netz brauchen in der Regel keinen.
4. **Test connection** drückt die Lampe oben rechts auf Grün, sobald ein Modell
   antwortet. Das Kontextfenster wird, wenn der Endpunkt es meldet, automatisch
   übernommen.

Bleibt der Endpoint leer, schreibt der **Demo-Autor** weiter – nützlich zum
Ausprobieren und für Screenshots.

## Selbst bauen

Voraussetzungen: aktuelles stabiles Rust (Edition 2021). Gebaut und getestet
mit Rust 1.99.

```bash
cd app
cargo build --release
```

Die fertige Datei liegt danach unter `app/target/release/fenstead.exe`.

Unter Windows holt `build.rs` sich das Programm-Icon über `rc.exe` aus dem
Windows SDK. Fehlt das SDK, baut das Projekt trotzdem – dann trägt die EXE nur
das Standard-Icon, das Fenster zeigt weiterhin das Fenstead-Logo.

## Tests

```bash
cd app
cargo test
```

Die reguläre Windows-Suite umfasst 543 Offline-Tests. Weitere 19 Tests sind optional.
Der folgende Befehl prüft Zusammenfassungen und Lorebook mit zwei erfundenen
deutschen Kapiteln. Dazu wird ein lokaler OpenAI-kompatibler Endpunkt benötigt,
der mindestens 32.768 Kontexttokens meldet.

```bash
FOLIO_LAN_URL=http://localhost:1234/v1 cargo test ai::tests::lan::german_lan_ -- --ignored --test-threads=1
```

`FOLIO_LAN_MODEL` und `FOLIO_LAN_API_KEY` sind optional; ohne Modellname
antwortet das geladene Modell des Endpunkts. Unter Windows-PowerShell setzt du
die Variable vorher mit `$env:FOLIO_LAN_URL="http://localhost:1234/v1"`. Die
Ergebnisse hängen von Modell und Einstellungen ab.
Die Tests decken unter anderem den SSE-Stream samt Abbruch und Fortsetzung,
den Entwurfs-Lebenszyklus, die Prompt-Zusammensetzung, das Lorebook-Matching,
die blockweisen Zusammenfassungen samt Merge, das Speichern und Laden alter
Bibliotheken, die Migration von `library.json` zu `config.json` plus einer Datei
pro Buch, die Story-/Kapitel-/Lore-Keys und den PDF-, DOCX- und EPUB-Writer ab.

Einige dieser Tests hängen davon ab, was das Modell tatsächlich antwortet. Ein
kleines lokales Modell liefert gelegentlich ein Sonderzeichen-Token oder eine
Wiederholungsschleife statt Text; die Offline-Suite ist davon nicht betroffen.

## Projektstruktur

```text
app/
├── src/
│   ├── app/        Obere Leiste, Bibliothek, Editor, rechte Seitenleiste,
│   │               Dialoge und die zustandsbezogenen Aktionen
│   ├── ai/         Prompts, Endpunkt, Streaming, Lore-Vorschläge, Korrektur,
│   │               Budgets und Demo-Autor
│   ├── model/      Bibliothek, Story/Kapitel/Entwurf, Einstellungen, Keys,
│   │               Store (config.json, eine Datei pro Buch), Export
│   ├── pdf/        kleiner PDF-Writer ohne externe Abhängigkeiten
│   ├── theme.rs    Die drei Looks: White, Paper und Corpo
│   ├── fonts.rs    Systemschriften
│   ├── folder.rs   Ordner im Explorer öffnen
│   └── main.rs     Start, Fenster, Icon
├── assets/         Icons und die Windows-Ressourcendatei
├── tools/          make_icon.py
├── shots/          Screenshots
├── build.rs        Icon und Versionsdaten in die EXE
├── Cargo.toml
└── Cargo.lock
dist/               lokale Release-Builds (nicht im Repository)
```

Jedes Untermodul bringt einen eigenen `impl`-Block für den Fensterzustand mit
und greift über `use super::*;` auf die gemeinsamen Typen zu. So bleibt eine
Änderung an einer Stelle lokal.

## Daten und Datenschutz

- Die Einstellungen liegen in `%APPDATA%\Fenstead\config.json`, jedes Buch in
  einer eigenen Datei unter `%APPDATA%\Fenstead\stories\` (unter Linux/macOS:
  `~/.fenstead/`).
- Die Dateien sind lesbares JSON: Endpoint-Adresse, Modellname, Prompts und
  alle übrigen Einstellungen lassen sich lesen und ändern. **Nur der API-Key ist
  versiegelt**: er liegt als `api_key_sealed` und hängt an diesem Rechner,
  diesem Konto und der Datei `secrets.pepper` neben der Config. Eine kopierte
  `config.json` geht auf keinem anderen Rechner auf; bewahre `secrets.pepper`
  zusammen mit ihr auf, sonst muss der Key neu eingegeben werden. Das schützt
  die Datei im Ruhezustand, nicht gegen Schadsoftware im eigenen Konto.
- Fenstead sendet keine Telemetrie. Netzwerkverkehr geht ausschließlich an den
  eingestellten Endpunkt.
- Beim ersten Start mit der neuen Ablage wird eine alte `library.json`
  automatisch konvertiert und als `library.json.migrated-*` aufbewahrt.
- Lässt sich eine Buchdatei nicht lesen, wird sie als `*.broken-*` beiseitegelegt
  und nicht überschrieben; die übrigen Bücher laden weiter.

## Screenshots

Die [englische Anleitung](README.md) enthält die Galerie mit Bildern aus
`app/shots/rework/` in 1040×680 und 1440×900.

## Entstehung und Autoren

Fenstead ist ein Beispiel dafür, wie weit menschliche Führung und KI-Code
zusammenkommen können – und wo die Grenze bleibt.

- **truekry** – Idee, Design, Anforderungen, Auswahl der Funktionen, Tests und
  Abnahme. Jede Entscheidung darüber, was die App können soll und was gut genug
  ist, kam von hier.
- **DeepSeek V4.1 Flash** – Code, Tests und Dokumentation, geschrieben im
  Zusammenspiel mit dem Autor in OpenCode. Dazu gehören auch der Umbau von einer
  großen Datei in die heutige Modulstruktur, die Fehlersuche mit
  Regressionstests, die blockweisen Zusammenfassungen und die geteilte Ablage
  mit Story-Keys.
- **OpenAI Codex** – KI-Unterstützung für 0.5.1 bei der Fehlerprüfung, den
  Kapitelzusammenfassungen und der Kontextplanung, der Feldübernahme und
  Duplikatprüfung im Lorebook sowie den Regressionstests.

Der Quelltext wurde bewusst nicht als „von einer KI erzeugt“ versteckt: Die
Module sind kommentiert, die Tests sind lesbar, und wer daran weiterarbeitet,
soll das mit vollem Bild tun können.

## Lizenz

MIT – siehe [`LICENSE`](LICENSE).
