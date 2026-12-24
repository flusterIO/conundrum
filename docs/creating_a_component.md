# Creating a component

Every step needed to add a component a user can write in a note, like `<Paper />`. A step marked **(compiler)** or **(test)** is caught if you miss it. The others fail silently, or only when a reader opens the docs.

To copy from a complete example, see commit `8db9be8` (`Paper`), minus two mistakes: its template carried unrelated example code, and its pages in `component_pages/` were written by hand.

Paths are relative to this repository. `core/` is short for `packages/rust/conundrum/`. Read `core/AGENTS.md` first.

## 1. Name it

- [ ] `core/src/output/general/component_constants/component_ids.rs`: add the id to `EmbeddableComponentId`, with the same kebab-case string in `serde` and `strum`. This string names the docs files.
- [ ] The same file, `takes_raw_children`: add it if its children are taken as written (like CSV in `Table`) instead of parsed as Conundrum.
- [ ] `component_names.rs` beside it: add the tag's name to `EmbeddableComponentName`, and to `to_component_id` **(compiler)**.
- [ ] `component_name_id_map.rs` beside it: add **every** name to `COMPONENT_NAME_ID_MAP` **(test)**. A missing name panics when someone opens its docs, and the app reports that as a threading error. `Image` and `Quote` shipped this way.

## 2. Write it

- [ ] Create a folder under `core/src/lang/lib/ui/components/<category>/`, with its `mod.rs` entries, the component, and its askama template.
- [ ] Implement `ConundrumComponent` (`from_props`), `HtmlJsComponentResult`, `MarkdownComponentResult`, `PlainTextComponentResult` and `ConundrumComponentResult`. Every property has to work in, or be deliberately left out of, each output.
- [ ] Derive `#[typeshare]`, `Serialize` and `Deserialize` on the struct.
- [ ] Report a bad property with a message that says what to write instead. Don't `unwrap` or `panic!`.
- [ ] Release state locks (`read_arc`, `write_arc`) before rendering children. `Children::render` runs on another thread, so holding one can hang the render.
- [ ] If it shows something an existing component shows, build on that component, as `Paper` does with `Image`.

## 3. Connect it to the parser

- [ ] `core/src/parsers/react/components.rs`: insert its id and `from_props`. The compiler doesn't catch this one.
- [ ] `core/src/parsers/react/conundrum_component.rs`: add it to `ConundrumComponentType`, then to `component_is_block_level` and each output's `match` **(compiler)**.
- [ ] `core/src/output/typst/typst_target.rs`: how it prints in a PDF **(compiler)**. It should look like part of an ordinary academic paper: black text, no cards or icons. Call a function in `core/src/embedded/typst/conundrum.typ`, adding one if none fits, and pass text through `escape`. If only the web page can draw it, use `picture`, which prints a labeled box until the host supplies the image. Add it to `every_kind_of_element_can_be_typeset` in `typst_tests.rs`.
- [ ] `core/src/output/latex/latex_target.rs`: the same in LaTeX **(compiler)**. Write what someone would type by hand, using `callout`, `figure`, `picture` and `drawing` from that file. Text goes through `escape::text`, and anything inside a command's braces or a table through `escape::argument`. A new package or command goes in `preamble` in `project.rs`, loaded only when it's used. Add it to `every_kind_of_element_can_be_written` in `latex_tests.rs`.

## 4. Web component, only if it needs one

- [ ] Create it in `packages/typescript/conundrum_ts/src/web_components/`, and register it in `defineConundrumWebComponents` in `index.ts` there.
- [ ] Keep logic that doesn't need the page in its own file with tests, like `table/table_data.ts`.

## 5. Document it

- [ ] `core/src/ecosystem/docgen/component_configs/configs/<name>.rs`: its names, categories, description and snippets. Add it to `configs/mod.rs` and to `embeddable_component_configs()` in `embeddable_component_config.rs`. Everything below that checks "every component" reads this list, so a component missing here is missing from those checks too.
- [ ] `core/src/embedded/component_docs/<id>-full.mdx` and `<id>-short.mdx`: the text. List every property, with an example. Mark code blocks `tsx`, not `jsx`: the highlighter crashes on `jsx`.
- [ ] `packages/rust/conundrum_docgen/templates/components/<slug>.md`: its template. `<slug>` is the primary name in kebab case, which can differ from the id (`eq-ref.md` for `equation-reference`). It normally holds only this line. Don't copy the commented example from another template:

  ```
  {% extends "components/_layout.md" %}
  ```

- [ ] `packages/rust/conundrum_docgen/src/documentation/components/mod.rs`: add it to `component_pages!` **(test)**. Without this, docgen skips the component with only a warning. `Table` shipped this way.
- [ ] Never edit `core/src/embedded/component_pages/`. Docgen writes it, in step 8.

Some components' text comes from a note in the Fluster repository instead. If the component's TypeScript config there has a `docsPath`, docgen overwrites its `component_docs` files from that note, so edit the note.

## 6. Add snippets, in Fluster

A component isn't finished until both editors offer it. Follow the snippets in its Rust config.

- [ ] Web editor: `packages/webview_utils/src/features/editor/code_editor/data/snippets/component_snippets.ts` **(test)**
- [ ] Helix editor: `packages/rust/conundrum_helix/snippets/conundrum.json` **(test)**

## 7. Test it

- [ ] `core/tests/render_tests/<name>_component.rs`, added to `mod.rs` there. Cover HTML, Markdown and plain text, each property, and bad values.

## 8. Generate and check

These compile, so an AI agent asks before running them.

- [ ] `just docgen`: writes `component_pages/` and the shared TypeScript types, for this repository and Fluster.
- [ ] `cargo test -p conundrum_lang` and `cargo test -p conundrum_docgen`: the tests above.
- [ ] In Fluster, run the snippet tests for both editors.
- [ ] Open `Name?` and `Name??` in a note, for every name it has. Check the page is up to date and nothing on it is about another component.

Don't say a step is done until it has been run. If something hasn't been compiled or generated, say so.

## Changing a property

Adding or changing a property needs fewer steps, but the same care:

- [ ] The struct, `from_props`, and every output: HTML, Markdown, plain text and Conundrum (step 2).
- [ ] The web component's attribute, if it has one, with its comment and tests (step 4).
- [ ] `component_docs` (step 5), and check that the component has its template and `component_pages!` entry.
- [ ] A snippet, if people will reach for it often: in the Rust config and both of Fluster's editors (steps 5 and 6).
- [ ] Render tests (step 7), then generate and check (step 8).
