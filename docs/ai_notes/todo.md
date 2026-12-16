# Conundrum to-do list (AI notes)

Kept by Claude. Checked at the start of work and whenever a new goal might be in reach.
Mark items `[x]` when done, with the date. (The repo's own `todo.md` at the root is Andrew's
monorepo list; this one is separate.)

## Next Version Critical

- [x] Improve table parser, significantly. Write a ton of tests to get verify this. (2026-12-14: rows are split into cells before parsing; tests in `tests/render_tests/markdown_table.rs`)
- [ ] Create robust Polars Rhai API for working with tabular data directly in your note.
- [ ] Broken syntax highlighting:
  - [ ] Get `[[cite:myCitation]]` syntax highlighting working. Our LSP, like our compiler should be able to reach out to a "provider" server that can give access to available citation id's to provide autocomplete. We'll need to build the Swift provider for Fluster, but this should be well documented so that we can allow access to others in the future.
  - [ ] Inline math is not being highlighted at all, but block math works.
  - [ ] The content inside of a horizontal rule or the horizontal rule itself should be highlighted, in the `--- My text ---`. I'm not picky about which is highlighted, but currently, this is completely ignored, even if the child is a component.
- [ ] Missing snippets:
  - dictionary entry that expands to:
  ````
  ```dictionary -- term="<cursor here>"
  <tab stop here>
  ```
  ````

## Fluster links

- [ ] `[text](note:id#element)` must scroll to the element once the note opens. The compiler side is done (2026-12-14): the link has `data-dom-id`, and `cdrm-note-id-link-click` carries `domId`. The app does not act on it yet.

## CDRMX presentations (spec from Andrew, 2026-12-14)

- [ ] A note whose front matter sets `presentationMode` is parsed like a `.cdrmx` file.
  - Not in presentation mode: render the presentation inline, like any other component.
  - In presentation mode: render in the new presentation webview (already started), behaving like slideshow mode in Excel/PowerPoint, driven by the keyboard.
- [ ] Later: change slides from iPhone or Apple Watch.

## TVOS

- [ ] Template out complete TVOS application, important for classroom and other research support.

## iPad

- [ ] Page to view all paper sheets in a gallery view and re-order them

## MacOS

- [ ] Page to view all paper sheets in a gallery view and re-order them

## iPhone

- [ ] Create iphone application for portability of notes, primarily as a notes viewer and input device for other types of content like audio, images, and even video.

## Context

- Fluster version 2 integrates the full Conundrum server, with all the database models
  implemented, as a robust memory layer. The items below feed into that.

## Typst Integration

- Typst editor in Fluster, with at least syntax highlighting support (at least in the ghostty editor), if not a completely integrated lsp via tinymist or an existing opensource, rust powered Typst lsp.
- The ability to save their note as a pdf, directly in their assets which can be marked up, cited viewed like the other pdfs.
- All rust typst integrations must go behind a `typst` feature.

## Conundrum LSP

- Complete available property names from within a component, similar to react/tsx lsp.
- Improve regular, component snippets. They currently don't expand at certain locations within the note.
- Integrate the Rhaii lsp in the proper locations (Logic blocks)! This is critical for the usability of conundrum as a viable academic templating language.

## Blog UI (2026-12-03, not yet built in the website)

`@conundrum/ts/ui/blog(-ssr)`: `createBlogModel` + `BlogShell`, `BlogSidebar`, `BlogIndex`,
`BlogBreadcrumb`, `BlogPostNav`; styles in `src/prebuilt_ui/blog/blog.css` (exported as
`./ui/blog.css`). Settings: `BlogConfig` (conundrum_lang `ecosystem/glue/conundrum_web_types/
blog_config.rs`), the `blog` key of `ProjectConfig`, copied into `NextJsConundrumOutput.blog`.
Docs: Fluster repo `apps/website/cdrm/docs/blog/`. Keep them updated with API changes.

- [ ] Regenerate typeshare + `cli_config.json` schema (BlogConfig was hand-added to conundrum.ts).
- [ ] Post dates: needs a `date` front-matter field (FrontMatterResult is a DB/uniffi type).
- [ ] The old `prebuilt_ui/blog/sidebar/*` client components are unused by the new UI.

## Blog storage + search (2026-12-03, Rust not yet compiled)

`blog.storage = "sqlite" | "json"` (default sqlite). Writer: `conundrum_cli/src/environments/web/sqlite.rs`
(rusqlite 0.32 bundled, FTS5 `notes_search`, `PRAGMA user_version` = schema version). Reader:
`@conundrum/ts/server` (`src/server/`, node:sqlite, Node >= 22.13): `loadConundrumOutput`,
`openConundrumDatabase`, `searchConundrum`, `createSearchRoute`. Bump the schema version on both
sides together. Search is prefix-per-word, no stemming.

- [ ] Typeshare/schema for `BlogStorage` were hand-added; regenerate.
- [ ] The blog UI's `?q=` search still filters in memory; could call `searchConundrum` instead.

## Text compile targets (2026-12-03, not yet compiled)

`run_conundrum` honors `opts.target`. `ConundrumDocument::render_text` handles Markdown, plain text,
`Terminal` (new) and MDX/JSX: compiled elements, blank lines tidied by `tidy_document`, no HTML
template, footnotes left where they're written.

- [x] Markdown for every element and component; plain text fixed (no more `todo!()`s in lists,
      tables, quotes, colors, mermaid). Block-level elements are separated with blank lines in one
      place: `ParsedElement::separate_text_block`.
- [x] `Terminal` target: `src/output/text/terminal.rs` (ANSI, OSC 8 links, syntect code, box
      tables, colored admonition/hint/card/quote bars) and `terminal_plot.rs` (Braille `<Plot>`s).
      Anything without a terminal look uses its Markdown.
- [x] Tests: `tests/render_tests/text_targets.rs` (includes compiling `full_test.mdx` to each target).
- [x] Math images in the terminal (2026-12-03, not yet compiled): `output/text/terminal_graphics.rs`
      (conundrum_lang feature `terminal_graphics`, RaTeX → PNG). Output is kitty `a=T,C=1` escapes plus
      reserved cells; `cdrm print` writes them as is (Ghostty/kitty/Konsole) or converts to iTerm2
      (iTerm2/WezTerm); the TUI cuts them out and draws them with ratatui-image (kitty placeholders,
      Sixel, iTerm2). Open: tmux passthrough; images partly scrolled off the top of the preview
      aren't drawn; check RaTeX handles `\color` (math color, `CDRM_MATH_COLOR`).
- [x] `cdrm tui [path]` (2026-12-03, not yet compiled; `tui` feature, on by default, off in
      Fluster's bundled cdrm): `packages/rust/conundrum_cli/src/tui/`. Editor pane = `$CDRM_EDITOR`
      or `hx` in a PTY (portable-pty + vt100); preview = `Terminal` target, recompiled on save;
      Ctrl-p fuzzy finder over .cdrm/.mdx/.md (respects .gitignore); Ctrl-t switches panes; Ctrl-q
      quits. Possible later: run Fluster's in-process Helix (`conundrum_helix`) instead of `hx`, which
      means moving that crate into this workspace.

## Rhai logic and plots (2026-12-03, first pass, not yet compiled)

Design: `docs/ai_notes/rhai_logic_and_plots.md`. Code: `packages/rust/conundrum/src/parsers/conundrum/rhai/`
and `parsers/conundrum/logic/lambda.rs`.

- [x] `<Logic>` blocks (render="last" | "all" | "code" | "both", `inline`), Rhai runtime with
      note-wide functions, safety limits.
- [x] Arrow functions in props (`ConundrumLogicToken::Lambda`), `<Plot />` (function and
      parametric) rendered to SVG.
- [x] Negative numbers in props (`xMin={-2}`).
- [ ] First `cargo test -p conundrum_lang` and the wasm build (`rhai` with `wasm-bindgen`).
- [ ] numpy-like array API (second pass).
- [ ] Tree-sitter grammar / Helix: treat `<Logic>` bodies as code; snippets for Logic/Plot.
- [ ] Add Logic/Plot to the in-app docs and component registry/autocomplete.

## Plotting (2026-12-04, not yet compiled in full)

Design: `docs/ai_notes/plotting.md`.

- [x] `LinePlot` (`Plot` alias), `ScatterPlot`, `BarChart`, `PieChart`, `LinePlot3D`,
      `ScatterPlot3D`, `SurfacePlot`, drawn by plotly.js, themed, cached; `FigRef` and numbered
      figures (images too).
- [ ] **Plotting won't work offline in standalone HTML exports yet**: the glue loads plotly.js from
      the CDN there. Bundle it (or inline it) for standalone output.
- [ ] Fluster: a Dataset model (SwiftData) registered with `registerDatasetCsv`, with CSV import, on
      macOS and iPadOS.
- [ ] Run `pnpm build:plot` (conundrum) so the committed `plot.es.js` is the vite build.
- [ ] Regenerate typeshare/uniffi bindings (`fig_ref_map`, plot types, `Dataset`).
- [ ] Density and vector field plots.

## Priority

### 1. Generic data table for any database model

A TypeScript table component that can display **any** of our database models, with each cell
rendered according to the kind of data in it: long-form content trimmed (with a way to expand),
numeric cells with menus for numeric properties (sort, filter by range, formatting), and so on.

The field type comes from Rust, so every model gets a correct table for free.

Andrew started this by hand once (`table_output/`, below): build on that code or clean it up
when implementing, rather than adding a parallel version.

**Rust (`packages/rust/conundrum`)**

- [ ] Create `DataTableFieldType`: an enum listing every kind of cell the front end can render.
      Share it with TypeScript via `#[typeshare::typeshare]` (already used across the crate).
      Starting point for the variants (adjust as the cells get built):
      `Id`, `ShortText`, `LongText`, `Integer`, `Float`, `Boolean`, `DateTime`, `Enum`
      (fixed set of values, e.g. from `renamed_enum!`), `List`, `Json`, `Binary`, `Vector`
      (embeddings; hidden by default), `Color`.
- [ ] Add a method returning it to both field traits in
      `src/ecosystem/db/db_traits/db_field.rs`: - `DatabaseField::data_table_field_type() -> DataTableFieldType` - `DatabaseFieldLarge::data_table_field_type_large() -> DataTableFieldType` (large types
      usually map to `LongText` / `Binary`)
- [ ] Implement it for every current implementor: - `src/ecosystem/db/db_traits/impls/`: bool, f32, f64, int, u32, string, list, wrapped - `src/lifted_models/primitives/`: bytes, case_insensitive_string, date_time, db_id,
      db_id_single_instance - `src/lifted_models/text/json_content.rs` - `src/ecosystem/db/parameters/general/sort_order.rs` - `src/output/parsing_result/front_matter.rs` - `src/parsers/conundrum/color/`: color_pair, color_scheme_group, conundrum_color - `src/ai/models/`: agent_primary_task, vector_mode, chat_message_sender,
      user_message_input, chat_sender, vector_model, mcp_tool_name, mcp_tool_name_list
- [ ] Replace the existing, unused `src/ecosystem/db/table_output/` module: its `FieldTableType`
      (Number/Integer/Float/String/Date/Boolean) is an earlier version of this idea and its
      `TableFieldMap` (column key -> type, "to be used by the generateTableColumns function on the
      client side") is the shape to keep. Rename/rebuild them around `DataTableFieldType`; neither
      is referenced anywhere else yet.
- [ ] Per model, produce the column map (key -> `DataTableFieldType`, plus nullable) from its
      field definitions, so the table needs no hand-written columns. Possibly alongside
      `db_table_description.rs` or generated by a macro, like the existing CRUD macros in
      `src/ecosystem/db/macros/`.

**TypeScript**

- [ ] Generic `DataTable<T>` that takes rows of any model plus that model's column map, and a
      `generateTableColumns(fieldMap)` that picks a cell renderer per `DataTableFieldType`.
      Likely home: `packages/typescript/conundrum_web_components`.
- [ ] One cell component per `DataTableFieldType`: trimmed long text with expand; numeric cells
      with a menu (sort, range filter, precision/format); dates (relative/absolute); booleans;
      enum badges; list chips; collapsible JSON; ids (monospace + copy); binary (size only).

**Open questions**

- The trait method is per _type_, not per _field_: a `String` title and a `String` note body get
  the same `DataTableFieldType`. Long-form fields will need a field-level override (e.g. an
  attribute on the model field, or the `Large` trait choosing `LongText`). Decide before
  implementing.
- How nullable fields display (empty cell vs placeholder), and whether nullability comes from
  `field_definition(_, nullable)`.
