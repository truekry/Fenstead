# Fenstead — Story Studio

![Version](https://img.shields.io/badge/version-1.0.0-blue)
![Platform](https://img.shields.io/badge/platform-Windows-lightgrey)
![License](https://img.shields.io/badge/license-MIT-green)
![Rust](https://img.shields.io/badge/Rust-2021-orange)

**A quiet desktop studio for writing stories with an AI partner.**
A library, a chapter desk, a lorebook and a full-page export — built as a
native Rust application (egui/eframe) for Windows.

![Fenstead — the title menu](app/shots/rework/01-title-1440x900.png)

> **Transparency** — **truekry** directs the project and makes the design,
> requirements and sign-off decisions. **DeepSeek V4.1 Flash** wrote the original
> code, tests and documentation in OpenCode. **OpenAI Codex** assisted with
> bug checks, chapter summaries, the lorebook and tests for 0.5.1.

## What Fenstead is

Fenstead is not a word processor, and it is not a chat window. It is a desk for
prose with a clear layout. Your **library** is the starting page; from there four
pages fill the window — **Write**, **Lorebook**, **Export** and **Settings**.

- **The title menu is your library.** Choosing or creating a story opens Write.
  The first tile is **New story**. The logo and the story title in the top bar
  lead back to the library; the tabs disappear there.
- **Write is the chapter desk.** The sidebar lists only the chapters of the
  active story, plus new chapter and generate chapter. **Chat** and Find live in
  the right panel. The trash icon at the bottom left opens “Recently deleted” as
  a window.
- **Every book can carry a cover.** Choose a PNG or JPEG in Story details. PDF
  and EPUB exports begin with it.
- **Lorebook belongs to the active story.** Search, category filters and a
  responsive grid of 3:2 cards. Click a preview to open the full entry.
  Right-click to pin, edit or delete it.
- **Export is its own page** for the active story: PDF, Word, EPUB or one text
  file per chapter, with a preview of the file name and contents.
- **Settings holds everything** in five categories: **General**, **AI Settings**,
  **Prompts**, **Banned Phrases** and **About**.

The AI does not write into the chapter text; it produces a **draft** that the
author accepts or discards. Nothing in the manuscript changes unless it was
explicitly accepted.

Fenstead needs no account and no cloud. It talks to any OpenAI-compatible API —
a local model on your home network as well as a remote service. With no endpoint
configured, a demo writer steps in so you can try everything.

**Version 1.0.0** saves changes automatically. [Deutsche Anleitung](README.de.md)

### Why the name changed

The app used to be called **Folio**. That name was already taken by other
programs and websites, so it was changed to **Fenstead** to avoid shipping under
a name that was already in use. The rename also covers the executable, the data
folder and the exports; an existing Folio library is migrated on first start.

## What is new in 1.0.0

- **Lorebook.** Cards keep a 3:2 shape across window sizes. The entry editor
  scrolls long descriptions while keeping Save and Cancel visible.
- **AI writing.** Generated chapter blocks use their own word target when the
  context size is known. Regular writing requests keep their configured reply
  limit. The default prompts give more precise guidance on expanding a passage,
  preserving negations in summaries and adding only new lore facts.
- **Saving and recovery.** If saving fails when you close the window, you can
  keep editing or explicitly discard unsaved changes. Fenstead saves a copy
  in Recently deleted before removing a book and preserves damaged trash files.
- **Editing.** Undo after Replace or Proofread skips chapters you have edited
  since. Stopping a prose draft keeps the text received so far for review.
  Draft errors and progress follow the chapter that owns the request.
- **Export.** Long words wrap inside PDF margins. DOCX and EPUB handle invalid
  XML characters, and text exports sort correctly for books with 100+ chapters.
  PDF, Word and EPUB format `[b]`, `[i]`, `[u]` and `[center]` tags inside
  sentences as well as around complete lines; TXT removes the tags. Overwrite
  confirmation checks the active story and the destination files again before
  writing.

## What is new in 0.5.1

- **Lorebook duplicates.** Fenstead checks names and aliases when it reads a
  suggestion and again when you accept it. A unique match can correct a mistaken
  NEW label. Ambiguous names, conflicting aliases and invented names that
  collide with existing entries need review. The matcher recognizes category
  labels copied into names, such as `[Character]`. Existing duplicates stay untouched.
- **Lorebook fields.** Both the assistant and the passage dialog preserve
  existing facts, aliases, triggers, category and pinning. Repeated facts and
  list items are skipped. The parser accepts common German field labels.
  The passage dialog sends the full selection. Chat uses the available context
  for the open chapter and marks partial excerpts.
- **Chapter memory.** The default target is 200 words per block. The merged
  summary has a 150-word floor and a 10% ceiling, with the floor taking
  precedence for short chapters. Explicit settings remain in effect. Earlier
  chapters and block summaries receive more space on larger local models.
  The default prompt asks for the source language. When combining blocks,
  Fenstead highlights sentences about aliases, conditions and open questions.
- **Request limits.** The budget counts the actual system message, conversation
  and reply, with a safety margin for larger windows. Extreme unpunctuated
  passages are split. Truncated summaries are retried. If the merge fails,
  Fenstead keeps the completed block summaries. The chapter planner now uses
  the correct chapter number.

## What is new in 0.5.0

0.5.0 is the GUI overhaul, the new name and a large writing round. Folio becomes
**Fenstead**; the existing library, settings and books move over on the first
start.

- **Four pages instead of panels.** Write, Lorebook, Export and Settings each
  fill the window. The title menu is the home screen; **Home** and the story
  title lead back to it, and the tabs disappear there.
- **Stories live in the title menu.** The Write sidebar lists only chapters.
  **Delete** moved to the trash icon at the bottom left, which opens a window.
- **Full-page story forms.** Creating a story and editing Story details use the
  whole window, not a popup. The new-story form includes the narration settings.
- **Narration settings for every story.** Point of view, prose style, tense,
  content rating and house rules are chosen at creation and editable later. They
  travel with the premise on every prose request. The prompt block that used to
  be called “Story bible” is now simply **Premise**.
- **New stories start empty.** A new story has no chapters, so the first one can
  be typed or generated from the blank-book page.
- **Book covers.** Import a PNG or JPEG in Story details; PDF and EPUB start with
  it.
- **Banned Phrases.** Add words or phrases the AI must never use and switch each
  one on or off. The switched-on ones travel with Continue, Rewrite, Elaborate
  and generated chapters.
- **Full sampling controls.** Temperature, Top P, Top K, Min P, Top A,
  Repetition Penalty, Frequency Penalty and Presence Penalty, each with a short
  tooltip.
- **Summary rework.** Starting a summary opens the chapter dialog and streams the
  text there. The overwrite question closes when answered. Every block of a long
  chapter is read, later blocks see the earlier summaries so names do not turn
  into “the woman”, and the final text uses a factual record-keeper voice. The
  default block target was 90 words. The whole-chapter length was a range of at least 150 words, at most 5 % of the
  chapter by default, both configurable.
- **About in Settings.** Clicking the version at the foot of the Write sidebar
  opens **Settings → About** with the build time, MIT license and the GitHub link.
- **The name is everywhere.** Window title, executable, DOCX/PDF metadata, the
  data folder (`%APPDATA%\Fenstead`, migrated from `%APPDATA%\Folio`) and the
  default export folder follow Fenstead.

## Writing with the AI

- **Drafts you control.** Continue writes into a coloured draft below the
  chapter; only **Accept** changes the manuscript. **Delete**, **Retry** and
  **Stop** sit right beside it.
- **A whole chapter, planned then written.** Generate chapter builds a new
  chapter from the premise, the recent summaries and the lorebook, one block at
  a time. The ending is planned before the first sentence is written.
- **Steering and selective rewrites.** Tell the partner where the next passage
  should go — a storm, a confession, a quieter scene — or leave it empty and let
  the model decide. Select a passage and Rewrite or Elaborate replaces only
  those lines, with one paragraph of context on each side.
- **An assistant that reads this chapter.** A separate chat per chapter can
  discuss the page, propose a new summary, extract lore facts, or invent a new
  character, place or item on request. Every action waits for
  Accept/Deny/Retry; invented entries are marked **invented** in the lorebook.
- **Memory of the whole book.** Every chapter gets its own summary. The most
  recent ones are sent in full, older ones condense into a “story so far” recap,
  and every request carries the recap, the recent summaries and the open
  chapter. Long chapters are summarised block by block; a stopped run keeps the
  blocks it finished.
- **A summary you can watch.** Summarise a chapter from its right-click menu or
  the Edit dialog. The chapter dialog opens and streams the new summary with
  progress and a Stop button, then keeps the finished text.
- **Lorebook that keeps the story straight.** Categories, aliases, trigger
  words and pinning. Mentioned or pinned entries travel with every request, so
  the AI can follow established facts. Fenstead checks proposed names and aliases
  against the current lorebook before saving. A unique match can update an entry
  even if the model suggested a new one. Conflicting matches need review.
  Updates add facts, aliases and trigger words while keeping existing values.
- **Lore on the page.** The **Lore** button in the type bar underlines every
  lorebook name, alias and trigger word with a green dotted line. Right-click
  one and choose **Lorebook** to open the matching entry.
- **Proofreading that respects the page.** Spelling and grammar are checked
  paragraph by paragraph; only exact corrections are applied. A model that
  returns advice or a rewrite leaves the paragraph untouched.

## The story premise

A story’s premise is more than a paragraph. The **Premise** block sent to the AI
also carries the way the story is told:

- **Point of View** — first, second, third limited or third omniscient.
- **Prose Style** — Invisible, Literary, Cinematic, Dry & Lean or Pulp.
- **Tense** — past or present.
- **Content Rating** — SFW, Mature or Explicit.
- **House Rules** — anything the narrator must always or never do.

These are chosen when the story is created and can be changed at any time in
Story details.

## Settings

- **General** — the three looks (White, Paper, Corpo), the story data folder,
  save now and export.
- **AI Settings** — endpoint, sealed API key, model, context window, sampling
  controls, reply length and summary block size.
- **Prompts** — the instruction and target length of each AI function, plus the
  two layouts that shape Continue and Chat. The whole-chapter summary length is a
  configurable range, not a fixed count.
- **Banned Phrases** — words and phrases the AI must avoid; click a chip to
  switch it on or off, right-click to remove it.
- **About** — version, credits, build time, MIT license and the project link.

## Export

On the Export page, choose one of:

- **PDF** — one file for the whole book, with a title page, contents page and a
  bookmark per chapter. Starts with the cover when one is set. Characters
  outside WinAnsi, such as emoji, appear as `?`. Use DOCX or EPUB for those.
- **Word (`.docx`)** — title page, contents and every chapter as Heading 1.
- **EPUB (`.epub`)** — a book for e-readers with a cover page, title page, table
  of contents and one chapter per section.
- **Text per chapter** — UTF-8 files such as `Book_01_Arrival.txt`. At 100
  chapters the numbering changes to `001`, `002`, etc. Export into a fresh
  folder to avoid mixing these files with older two-digit exports.

PDF, Word and EPUB recognise `[center]`, `[b]`, `[i]` and `[u]` tags,
including nested tags and tags inside a sentence. For example,
`[i]dinokm[/i], [i]drem[/i] and [i]lok[/i]` renders three italic words with
normal punctuation and spaces. `[center]` centres the paragraph. Text export
keeps the words and removes the recognised tags. Unknown brackets such as
`[Note]` stay literal. The manuscript stays unchanged.

Export writes locally to the folder you choose. AI requests send text to
the endpoint you configure.

## Connecting your AI partner

In **Settings → AI Settings**:

1. Leave **Endpoint address** empty for the demo writer, or enter an
   OpenAI-compatible address, for example:
   - LM Studio: `http://localhost:1234/v1`
   - Ollama: `http://localhost:11434/v1`
   - KoboldCpp or a llama.cpp server: the respective local address
   - a remote, OpenAI-compatible service
2. Optionally paste an **API key**, if the service requires one.
3. **Test connection** checks the endpoint and loads its model list.
4. Pick the **model** from the dropdown. If the endpoint reports its context
   window, Fenstead picks it up automatically.

If the endpoint stays empty, the **demo writer** keeps writing — useful for
trying things out and for screenshots.

## Download

Published builds are on the
[Releases page](https://github.com/truekry/Fenstead/releases/latest). The Windows build is a
single portable executable — `Fenstead-1.0.0.exe` — double-click, no installation. The
file is not code-signed, so Windows SmartScreen may ask once on first start.

## Building from source

Requirements: a current stable Rust (edition 2021). Built and tested with Rust
1.99.

```bash
cd app
cargo build --release
```

The executable ends up in `app/target/release/fenstead.exe`.

On Windows, `build.rs` finds the resource compiler (`rc.exe` for MSVC,
`windres` for GNU) and embeds the icon and version data. Without an SDK the
project still builds; the executable then carries the default icon while the
window still shows the Fenstead logo.

## Tests

```bash
cd app
cargo test
```

The default Windows suite runs 543 offline tests. Another 19 tests are opt-in.
To test chapter memory and lorebook updates with two synthetic German
chapters, use a local OpenAI-compatible endpoint reporting at least 32,768
tokens of context. The following command runs only these two live tests.

```bash
FOLIO_LAN_URL=http://localhost:1234/v1 cargo test ai::tests::lan::german_lan_ -- --ignored --test-threads=1
```

`FOLIO_LAN_MODEL` and `FOLIO_LAN_API_KEY` are optional; without a model name the
endpoint's loaded model answers. On Windows PowerShell, set the variable first
with `$env:FOLIO_LAN_URL="http://localhost:1234/v1"`. Results can vary by model and sampling settings.

The offline suite covers the SSE stream including cancellation and
continuation, the draft lifecycle, prompt composition, lorebook matching,
block-wise summaries and their merge, the summary range and name carry-over,
loading and saving older libraries, the migration to one file per book,
story/chapter/lore keys, the screenshot view mapping and the PDF writer.

## Data and privacy

- Settings live in `%APPDATA%\Fenstead\config.json`; every book has its own file
  in `%APPDATA%\Fenstead\stories\<key>.json` (on Linux/macOS: `~/.fenstead/`).
- An older library folder and an older single `library.json` are converted once
  on start. The old `library.json` is kept as `library.json.migrated-*` next to
  the new layout.
- These files are readable JSON: the endpoint address, the model name, the
  prompts and every other setting can be read and edited. **Only the API key is
  sealed**: it is stored as `api_key_sealed` and bound to this machine, this
  account and the `secrets.pepper` file next to the config. A copied
  `config.json` opens on no other machine; keep `secrets.pepper` with it, or the
  key must be entered again. This protects the file at rest, not against
  malware running as you.
- Fenstead sends no telemetry. Network traffic goes only to the configured
  endpoint.
- If a book file cannot be read, Fenstead sets it aside as `*.broken-*` and keeps
  loading the other books. A broken `config.json` is handled the same way and
  replaced with defaults or the migrated settings.
- `FENSTEAD_DATA_DIR` points the app at another library folder; `FOLIO_DATA_DIR`
  still works as an alias.

## Screenshots

All images come from `app/shots/rework/`. The folder also holds the 1040×680
variants.

| Your library | Write |
| --- | --- |
| ![Your library](app/shots/rework/01-title-1440x900.png) | ![Write](app/shots/rework/03-write-1440x900.png) |

| Lorebook | Export |
| --- | --- |
| ![Lorebook](app/shots/rework/05-lorebook-1440x900.png) | ![Export](app/shots/rework/13-export-1440x900.png) |

| New story | Story details |
| --- | --- |
| ![New story](app/shots/rework/16-new-story-1440x900.png) | ![Story details](app/shots/rework/17-story-editor-1440x900.png) |

| A summary being written | Generate chapter |
| --- | --- |
| ![Summary streaming](app/shots/rework/18-summary-running-1440x900.png) | ![Generate chapter](app/shots/rework/19-generate-chapter-1440x900.png) |

| Settings: General | Settings: AI Settings |
| --- | --- |
| ![General settings](app/shots/rework/07-settings-1440x900.png) | ![AI settings](app/shots/rework/09-settings-connection-1440x900.png) |

| Prompts | Banned Phrases |
| --- | --- |
| ![Prompts](app/shots/rework/10-settings-prompts-1440x900.png) | ![Banned Phrases](app/shots/rework/11-settings-banned-1440x900.png) |

| About | Recently deleted |
| --- | --- |
| ![About](app/shots/rework/12-settings-about-1440x900.png) | ![Recently deleted](app/shots/rework/15-trash-1440x900.png) |

| Find | Assistant chat |
| --- | --- |
| ![Find](app/shots/rework/20-find-1440x900.png) | ![Assistant chat](app/shots/rework/22-chapter-chat-1440x900.png) |

The screenshots are a debug-build tool: release builds ignore the screenshot
variables.

- `FENSTEAD_VIEW` picks one view: `title`, `new-story`, `story-editor`, `write`,
  `lorebook`, `export`, `trash`, `settings`, `settings-connection`,
  `settings-prompts`, `settings-banned`, `settings-about`, `find`, `recap`,
  `chapter-chat`, `generate-chapter`, `summary-running`, and the other state
  views in `app/src/app/setup.rs`.
- `FENSTEAD_STEPS` lists `view@WIDTHxHEIGHT` steps for `--shots <folder>`.
- `FENSTEAD_WINDOW` sets the window size for a single `--screenshot`.
- `FENSTEAD_THEME` forces `white`, `paper` or `corpo`.

The older `FOLIO_*` names still work as aliases.

```powershell
cd app
$env:FENSTEAD_STEPS = "title@1440x900,write@1440x900,lorebook@1440x900,settings@1440x900,export@1440x900"
.\target\debug\fenstead.exe --shots .\shots\rework
Remove-Item Env:FENSTEAD_STEPS
```

## Project layout

```text
app/
├── src/
│   ├── app/        window: top bar, tabs, title menu, chapters, editor,
│   │               full-page views, dialogs and the stateful actions
│   │   └── ui/     top bar, tabs, chapter rail, editor, right panel,
│   │               pages/ (title, lorebook, export, settings) and windows/
│   ├── ai/         prompts, endpoint, streaming, lore suggestions, proofreading,
│   │               budgets and the demo writer
│   ├── model/      library, story/chapter/draft, settings, narration setup,
│   │               covers, keys, store (config.json, one file per book),
│   │               the one-instance guard, export
│   ├── pdf/        small PDF writer without external dependencies
│   ├── theme.rs    three looks (White, Paper, Corpo)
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

Every submodule brings its own `impl` block for the window state and reaches the
shared types through `use super::*;`. That keeps a change local to one place.

## Origin and authors

Fenstead is an example of how far human direction and AI code can come together
— and where the line stays.

- **truekry** — idea, design, requirements, choice of features, tests and
  sign-off. Every decision about what the app should do and what is good enough
  came from here.
- **DeepSeek V4.1 Flash** — code, tests and documentation, written together with
  the author in OpenCode. That includes the move from one large file to today's
  module layout, the GUI rework, the bug hunts with regression tests, the
  block-wise summaries and the split storage with story keys.
- **OpenAI Codex** — AI assistance for 0.5.1 with bug investigation, chapter
  summaries and context budgeting, lorebook field handling and duplicate
  prevention, and regression tests.

The source is deliberately not hidden as “generated by an AI”: the modules are
commented, the tests are readable, and anyone who wants to work on this should
be able to do so with the full picture.

## License

MIT — see [`LICENSE`](LICENSE).
