<p align="center">
  <img src="app/assets/icon.png" width="72" alt="">
</p>

<h1 align="center">Fenstead</h1>

<p align="center">
  A quiet desktop studio for writing stories with an AI partner.<br>
  Native Rust with egui/eframe for Windows.<br>
  <strong>Drafts you approve · Local library · No telemetry</strong>
</p>

<p align="center">
  <a href="https://github.com/truekry/Fenstead/releases/latest"><strong>Download for Windows x64</strong></a> ·
  <a href="#quick-start">Quick start</a> ·
  <a href="#connect-your-ai-partner">AI partner</a> ·
  <a href="#writing-with-fenstead">Writing</a> ·
  <a href="#export">Export</a> ·
  <a href="https://github.com/truekry/Fenstead/issues">Report a bug</a>
</p>

![Fenstead's library page](app/shots/rework/01-title-1440x900.png)

**Version 1.0.0** polishes the interface, hardens saving and recovery and completes export formatting. The planned feature set is in place. Future updates will focus on significant bugs and features requested by users.

## What Fenstead is

Fenstead is a quiet desktop studio for writing prose with an AI partner. Your library is the starting page; from there four pages fill the window: **Write**, **Lorebook**, **Export** and **Settings**.

- **A desk for prose, not a chat window.** Chapters live in a library; the sidebar lists chapters, the centre is the manuscript, and AI answers arrive as drafts you accept or discard. **Continue**, **Generate chapter**, **Rewrite**, **Elaborate**, **Summarise**, **Proofread** and a per-chapter assistant are built in.
- **Memory and lore for the whole book.** Every chapter gets a summary; recent summaries and a recap of older ones travel with each request. A per-story lorebook with categories, aliases, trigger words and pinning supplies established facts, and mentioned names are underlined on the page.
- **Export you control.** One PDF with cover, title page, contents and bookmarks; Word `.docx`; EPUB; or UTF-8 text files per chapter. Inline `[b]`, `[i]`, `[u]` and `[center]` tags are formatted in PDF, Word and EPUB and removed in text output.
- **Settings and looks.** White, Paper and Corpo looks, PNG/JPEG covers, banned phrases, editable prompts, sampling controls and per-story narration settings: point of view, style, tense, content rating and house rules.
- **Local by design.** No account and no cloud. It talks to any OpenAI-compatible API, local or remote, and falls back to a demo writer when no endpoint is set. Changes save automatically, one instance opens each library folder, the API key is sealed to this machine and account, and no telemetry is sent.

## Quick start

1. Download **`Fenstead-1.0.0.exe`** from [Releases](https://github.com/truekry/Fenstead/releases/latest) and double-click it. It is a single portable executable; no installation is needed. The file is not code-signed, so Windows SmartScreen may ask once.
2. Optional: open **Settings → AI Settings** and connect an endpoint, or leave **Endpoint address** empty to try the built-in demo writer.
3. On the library page choose **New story**, enter a premise and pick the narration settings. A new story starts with no chapters.
4. Write the first chapter, or choose **Generate chapter**. AI text appears as a draft; only **Accept** changes the manuscript. Use the **Export** page for PDF, Word, EPUB or per-chapter text files.

**Requirements:** Windows x64. No account or separate runtime is required for the executable. Books and settings are saved automatically under `%APPDATA%\Fenstead`; set `FENSTEAD_DATA_DIR` to use another folder. Read this guide in [German](README.de.md).

## Connect your AI partner

Fenstead talks to any OpenAI-compatible API, local or remote. In **Settings → AI Settings**:

1. Enter the **Endpoint address**, or use one of the backends below.
2. Paste an **API key** if the service requires one. It is sealed for this Windows account and machine.
3. Click **Test connection**. When the endpoint answers, choose a **model** from the list.
4. If the endpoint reports its context window, Fenstead picks it up automatically. Adjust reply length, sampling and summary block size to fit your model.

| Backend | Example address | Notes |
| --- | --- | --- |
| **Demo writer** | Leave empty | Works offline with a built-in writer, useful for trying everything and for screenshots |
| **LM Studio** | `http://localhost:1234/v1` | Local models |
| **Ollama** | `http://localhost:11434/v1` | Local models |
| **KoboldCpp / llama.cpp** | `http://localhost:5001/v1` | Use your server's address ending in `/v1` |
| **Remote service** | The service's OpenAI-compatible URL | May require an API key |

## Writing with Fenstead

| Action | What happens |
| --- | --- |
| **Continue** | Writes into a coloured draft below the chapter. Only **Accept** changes the manuscript; **Delete**, **Retry** and **Stop** sit beside the draft. |
| **Generate chapter** | Builds a new chapter from the premise, recent summaries and lorebook, one block at a time. The ending is planned before the first sentence. Stopping keeps the finished blocks. |
| **Rewrite / Elaborate** | Select a passage and replace only those lines, with one paragraph of context on each side. The default Elaborate prompt scales the passage instead of rewriting the whole scene. |
| **Summarise** | Start from the chapter's right-click menu or Edit dialog. The new summary streams in the chapter dialog with progress and a Stop button; finished blocks survive a stopped run. |
| **Proofread** | Checks spelling and grammar paragraph by paragraph. Only exact corrections are applied; advice or a rewrite leaves the paragraph untouched. |
| **Chapter chat** | Every chapter has its own conversation. Ask for an opinion, propose a summary, extract lore facts, or invent a character, place or item. Every action waits for **Accept**, **Deny** or **Retry**. |

- **Steering:** Tell the partner where the next passage should go — a storm, a confession, a quieter scene — or leave the field empty and let the model decide. The field is optional and is cleared after accepting a draft.
- **Memory of the whole book:** Every chapter gets its own summary. Recent summaries travel in full, older ones condense into a “story so far” recap, and every request carries the recap, recent summaries and the open chapter. Long chapters are summarised block by block; later blocks see the earlier summaries so names stay intact.
- **Story premise:** Point of View, Prose Style, Tense, Content Rating and House Rules are chosen at creation and can be edited in Story details. They travel with the premise on every prose request.
- **Banned Phrases:** Add words or phrases the AI must never use and switch each one on or off. Active phrases travel with Continue, Rewrite, Elaborate and generated chapters.
- **Lore on the page:** The **Lore** button in the type bar underlines every lorebook name, alias and trigger word with a green dotted line. Right-click a marked word and choose **Lorebook** to open its entry.

| Write | Assistant chat |
| :---: | :---: |
| [![Write a chapter with formatting controls and a draft area](app/shots/rework/03-write-1440x900.png)](app/shots/rework/03-write-1440x900.png) | [![Discuss a chapter with the assistant](app/shots/rework/22-chapter-chat-1440x900.png)](app/shots/rework/22-chapter-chat-1440x900.png) |

## Lorebook

Every story has its own lorebook. Categories, aliases, trigger words and pinning keep established facts available to the AI.

- **Cards at a glance:** Entries sit in a responsive grid of 3:2 cards. Names get up to two lines, descriptions show a preview, and aliases and triggers sit at the foot. Click a card to open the full entry; right-click to pin, edit or delete it.
- **Built for longer lists:** Rows stay aligned with 10 or more entries and across window sizes from 1040×680 to 1920×1080. Long descriptions scroll in the editor while Save and Cancel stay visible.
- **What travels with a request:** Mentioned or pinned entries go with every request, so the AI can follow established facts.
- **Safe updates:** Fenstead checks proposed names and aliases against existing entries before saving. Existing facts, aliases, triggers, category and pinning are preserved; repeated facts are skipped. Invented entries are marked **invented** in the lorebook. Ambiguous or conflicting matches need review.

| Lorebook | Story details |
| :---: | :---: |
| [![Lorebook entries as 3:2 cards](app/shots/rework/05-lorebook-1440x900.png)](app/shots/rework/05-lorebook-1440x900.png) | [![Edit a story's premise and narration settings](app/shots/rework/17-story-editor-1440x900.png)](app/shots/rework/17-story-editor-1440x900.png) |

## Export

On the **Export** page, choose one format for the whole book or one text file per chapter:

| Format | What you get |
| --- | --- |
| **PDF** | One file with a title page, contents page and a bookmark per chapter. Uses the cover when set. Characters outside WinAnsi (such as emoji) appear as `?`; choose DOCX or EPUB for those. |
| **Word (`.docx`)** | A title page, contents and every chapter as Heading 1, with native bold, italic, underline and centred paragraphs. |
| **EPUB (`.epub`)** | A book for e-readers with a cover page, title page, table of contents and one chapter per section. |
| **Text per chapter** | UTF-8 files such as `Book_01_Arrival.txt`. At 100 chapters the numbering changes to `001`, `002`, etc.; use a fresh folder so old and new files do not mix. |

PDF, Word and EPUB apply `[center]`, `[b]`, `[i]` and `[u]` tags, including nested tags and tags inside a sentence. `[i]dinokm[/i], [i]drem[/i] and [i]lok[/i] gives three italic words with ordinary punctuation. `[center]` centres the paragraph. Text export removes recognised tags; unknown brackets such as `[Note]` stay literal. The manuscript itself is never changed by an export.

If a target file already exists, Fenstead asks before replacing it and checks the active story and destination files again before writing. A file changed or added in the meantime is listed for confirmation again; a locked file reports the error and keeps its old contents.

| Export | Settings: AI Settings |
| :---: | :---: |
| [![Choose an export format and preview the files](app/shots/rework/13-export-1440x900.png)](app/shots/rework/13-export-1440x900.png) | [![Configure the AI endpoint, model and sampling](app/shots/rework/09-settings-connection-1440x900.png)](app/shots/rework/09-settings-connection-1440x900.png) |

## Updating, backup and rollback

Fenstead is portable, but its library lives in your Windows profile. Close Fenstead and back up your data before updating. Keep `Fenstead-1.0.0.exe` beside older copies if you want an easy rollback; every release stays on the [Releases page](https://github.com/truekry/Fenstead/releases).

| Keep | Contains |
| --- | --- |
| `%APPDATA%\Fenstead\config.json` | Settings, endpoint, model, prompts and sampling controls |
| `%APPDATA%\Fenstead\secrets.pepper` | Machine and account binding for the sealed API key. Keep it with `config.json`; without it the key must be entered again |
| `%APPDATA%\Fenstead\stories\` | One JSON file per book, plus covers and cover thumbnails |
| `%APPDATA%\Fenstead\trash.json` | Recently deleted books, chapters and lore entries |

For a fresh installation, copy that folder or point `FENSTEAD_DATA_DIR` at a library folder. A copied `config.json` opens on another PC, but its sealed API key does not; enter the key again. An older **Folio** library is migrated on first start, and an old `library.json` is kept as `library.json.migrated-*`.

## Troubleshooting

<details>
<summary><strong>The AI partner does not answer</strong></summary>

- Check that the local server is running and that the endpoint ends in `/v1` where your backend expects it.
- Click **Test connection** in **Settings → AI Settings**. When it answers, pick a **model** from the list.
- If the endpoint needs a key, paste it under **API key**. For a local server on your home network this is often unnecessary.
- If a request runs out of space, lower the reply length, shorten the prompt or set the model's context window. Chapter generation reserves enough reply tokens for each block when the context size is known.

</details>

<details>
<summary><strong>A draft, summary or correction did not finish</strong></summary>

- **Stop** keeps received text or finished blocks for review. A stopped prose draft stays under the chapter with Retry and Delete.
- A late answer never changes the chapter after Stop. Proofreading only applies exact corrections; a rewrite or advice leaves the paragraph untouched.
- AI output is non-deterministic. Review invented details, corrections, names and summaries before accepting them.
- Chapter summaries and lore proposals are not applied without confirmation.

</details>

<details>
<summary><strong>Saving, missing files or the bin</strong></summary>

- Changes are saved automatically after a short pause. If saving fails when you close the window, Fenstead offers **Keep editing** or **Close anyway**.
- A file that cannot be read is kept aside as `*.broken-*`; the other books keep loading. If a book cannot be saved, check folder permissions and whether another program holds the file open.
- A deleted book is copied to Recently deleted before its file is removed. Restoring it saves the book first, then removes the bin copy. A locked `trash.json` blocks deletion rather than risking the backup.
- Only one Fenstead instance can use a library folder. A second launch brings the running window forward.

</details>

<details>
<summary><strong>Exports: missing files, formatting or overwrite questions</strong></summary>

- Close the target file in your PDF viewer or editor before overwriting it; a locked target reports the error and stays unchanged.
- If the folder changed after you opened an overwrite question, Fenstead lists the current files again. Check the list and choose **Replace files** again.
- Inline `[b]`, `[i]`, `[u]` and `[center]` tags are formatted in PDF, DOCX and EPUB and removed in TXT. Unknown brackets stay literal. Use DOCX or EPUB for characters outside WinAnsi; PDF shows them as `?`.
- Text exports sort chapter numbers correctly for 100+ chapters. Export into a fresh folder when upgrading from an older two-digit export.
- Exports made with older versions should be repeated to pick up the formatting fixes.

</details>

<details>
<summary><strong>Building from source, tests and project layout</strong></summary>

Requirements: a current stable Rust (edition 2021). Built and tested with Rust 1.99.

```bash
cd app
cargo build --release
```

The executable ends up in `app/target/release/fenstead.exe`. On Windows, `build.rs` finds the resource compiler (`rc.exe` for MSVC, `windres` for GNU) and embeds the icon and version data. Without an SDK the project still builds; the executable then carries the default icon while the window still shows the Fenstead logo.

Run the offline suite with:

```bash
cd app
cargo test
```

The default Windows suite runs 543 offline tests. Another 19 tests are opt-in. Two German live tests cover chapter memory and lorebook updates with synthetic chapters against a local OpenAI-compatible endpoint reporting at least 32,768 tokens of context:

```bash
FOLIO_LAN_URL=http://localhost:1234/v1 cargo test ai::tests::lan::german_lan_ -- --ignored --test-threads=1
```

`FOLIO_LAN_MODEL` and `FOLIO_LAN_API_KEY` are optional; without a model name the endpoint's loaded model answers. On Windows PowerShell, set the variable first with `$env:FOLIO_LAN_URL="http://localhost:1234/v1"`. Results vary by model and sampling settings. A manual prompt evaluation harness is available with `FOLIO_LAN_URL=... cargo test ai::tests::prompt_eval -- --ignored --nocapture --test-threads=1`.

```text
app/
├── src/
│   ├── app/        window: top bar, tabs, title menu, chapters, editor full-page
│   │               views, dialogs and stateful actions; ui/ has pages and windows
│   ├── ai/         prompts, endpoint, streaming, lore suggestions, proofreading,
│   │               budgets and the demo writer
│   ├── model/      library, story/chapter/draft, settings, covers, keys, store
│   │               (config.json, one file per book), instance guard and export
│   ├── pdf/        small PDF writer without external dependencies
│   ├── theme.rs    three looks: White, Paper, Corpo
│   ├── fonts.rs    system fonts
│   ├── folder.rs   open a folder in Explorer
│   └── main.rs     startup, window, icon, screenshot CLI
├── assets/         icons and the Windows resource file
├── tools/          make_icon.py
├── shots/          screenshots, including shots/rework/
├── build.rs        icon and version data in the executable
├── Cargo.toml
└── Cargo.lock
```

The screenshots are a debug-build tool: release builds ignore the screenshot variables. Pick one view with `FENSTEAD_VIEW`, run several steps with `FENSTEAD_STEPS`, choose `FENSTEAD_WINDOW` for one shot and force `FENSTEAD_THEME` to `white`, `paper` or `corpo`. The older `FOLIO_*` names still work as aliases.

```powershell
cd app
$env:FENSTEAD_STEPS = "title@1440x900,write@1440x900,lorebook@1440x900,settings@1440x900,export@1440x900"
.\target\debug\fenstead.exe --shots .\shots\rework
Remove-Item Env:FENSTEAD_STEPS
```

More screens are in `app/shots/rework/`, including 1040×680 versions. The offline suite covers the SSE stream including cancellation and continuation, the draft lifecycle, prompt composition, lorebook matching, block-wise summaries and their merge, loading older libraries, the migration to one file per book, story/chapter/lore keys, the screenshot mapping, PDF, DOCX and EPUB.

</details>

## Licensing and credits

The original contributions to Fenstead are [MIT licensed](LICENSE). Fenstead was created by **truekry** with AI assistance and is built with Rust, egui/eframe and other open-source crates; third-party dependencies remain under their own licenses in `Cargo.lock`. Fenstead bundles no AI models or voices. Models and services you connect to are governed by their own terms.

- **truekry** — idea, design, requirements, choice of features, tests and sign-off. Every decision about what the app should do and what is good enough came from here.
- **DeepSeek V4.1 Flash** — code, tests and documentation, written with the author in OpenCode: module layout, GUI rework, bug hunts with regression tests, block-wise summaries and split storage with story keys.
- **OpenAI Codex** — AI assistance for 0.5.1 with bug investigation, chapter summaries and context budgeting, lorebook field handling and duplicate prevention, and regression tests.

Fenstead was previously called **Folio**. The rename covers the executable, data folder and exports; an existing Folio library is migrated on first start. The source is deliberately not hidden as “generated by an AI”: the modules are commented, the tests are readable, and anyone who wants to work on this should be able to do so with the full picture.
