# Provider API

How Conundrum gets content that lives in the app hosting it: images, recordings, videos, 3D
models, datasets and paper.

**Status:** working notes, the starting point for a full specification. This describes what
Conundrum 0.1.14 plus `Paper` does. Fluster is the only host so far. Undecided points are under
[Open questions](#open-questions).

## Terms

- **Host:** the app that calls Conundrum and owns the user's library. Fluster, for example.
- **Asset:** something in that library, found by a **kind** and a **reference**.
- **Reference:** the name the user writes in a note, like `run-4` in `<Table data="run-4" />`.
- **Page:** the compiled HTML, shown in a browser or webview.

## Two routes

| | URL route | Compile-time route |
| --- | --- | --- |
| Who asks | The page, when it loads | The compiler, while it compiles |
| The host implements | A URL handler for its asset URLs | The `DatasetProvider`, `ArrayProvider` and `TemplateProvider` traits |
| Used for | Everything the browser can show or fetch itself | Data the compiler must read to write the HTML |
| Used by | `Image`, `Audio`, `Video`, `Model`, `Table`, `Paper`, `PDF` | The plots, `Table` in text formats, and `Template` |

Prefer the URL route for anything new. Compiling stays fast, the HTML stays small, and the page
shows the asset as it is when it's viewed. Use the compile-time route only when the output depends
on the asset's contents.

Both routes name an asset by the same URL.

## Asset URLs

The host turns the URL route on by setting `UIParams::asset_base_url`, like `fluster-asset://`.
Without it, components fall back to whatever they can show on their own.

```text
<base><kind>/<reference>
```

`UIParams::asset_url(kind, reference)` builds it. The base is used exactly as given, so it must end
where the kind begins. The reference is trimmed, then every byte of its UTF-8 is percent-encoded
except `A–Z a–z 0–9 - . _ ~ /`. A `/` stays as it is, so a reference can be a path.

| Kind | Component | Reference | The host answers with |
| --- | --- | --- | --- |
| `image` | `Image` | Name or path | The image |
| `audio` | `Audio` | Id | The recording |
| `video` | `Video` | Id | The video |
| `video-thumbnail` | `Video` | Id | Its poster image |
| `model` | `Model` | Id | USDZ (`model/vnd.usdz+zip`) |
| `model-thumbnail` | `Model` | Id | A picture of it |
| `dataset` | `Table` and the plots | Id | CSV or TSV |
| `array` | `array("…")` in plots and `Logic` | Id | Nothing: only the compiler asks for it. See [Arrays](#arrays) |
| `paper` | `Paper` | `<note>/<page>` | An image of the page. See [Paper](#paper) |
| `pdf-image` | `PDF` | `<pdf>/<page>` | An image of the page, never the PDF. See [PDF pages](#pdf-pages) |
| `network` | `Network` | `<note>`, or nothing for every note | JSON, the notes related to it. See [Network](#network) |
| `kanban` | `KanbanBoard`, `KanbanList`, `KanbanCard` | `<board\|list\|card>/<id>` | JSON, the board it's on. See [Kanban](#kanban) |

Kinds are lowercase, with `-` between words.

### Responses

- **Found:** `200`, with a correct `Content-Type` and `Content-Length`.
- **No such asset, or an unknown kind:** an error. Use `404` where the host can send one.
- **Cross-origin:** send `Access-Control-Allow-Origin: *`. `Table` reads datasets with `fetch`.
- **`audio`, `video` and `dataset`:** answer `Range` requests with `206`, and `416` for a range
  that can't be satisfied. WebKit doesn't play media from a server that ignores ranges, and tables
  read only the rows they show. Send `Accept-Ranges: bytes`.
- **`dataset`:** send the number of rows in `X-Dataset-Rows` when it's known, and list that header
  and `Content-Range` in `Access-Control-Expose-Headers`. Answer `HEAD` with headers only.
- **`paper` and `pdf-image`:** send `Cache-Control: no-store`. The URL stays the same when the drawing changes.

### Paper

```text
<base>paper/<note>/<page>?appearance=<light|dark>
fluster-asset://paper/free-body-diagrams/2?appearance=dark
```

| Part | Meaning |
| --- | --- |
| `note` | Which note. It can contain `/`, so the page is whatever follows the **last** `/`. |
| `page` | The page's position in the note, a whole number from 1. |
| `appearance` | `light` or `dark`, from `UIParams::dark_mode`. Treat anything else, or nothing, as `light`. |

The appearance is part of the URL, so a compiled note only shows paper for the color scheme it was
compiled for. When the scheme changes, the host compiles the note again, with the same
`asset_base_url`, and replaces the page's content.

**Finding the note.** The host looks for a note whose front matter `id` is `note`, then for one
whose own internal id is `note`. Conundrum picks `note` like this:

1. The component's `note` property, which is always a front matter `id`.
2. `ParseConundrumOptions::note_id`, the host's internal id for the note being compiled.
3. The `id` in the front matter of the note being compiled.

With none of those, or without an asset base URL, the component shows its title in place of the
image and adds a warning to `MdxParsingResult::warnings`.

**Drawing the page.** The host answers with an image of the whole page in any format browsers show,
at a resolution it chooses. Fluster sends PNG, 1836 pixels wide. The background is part of the
image: white for `light`, dark gray for `dark`. So is anything the host shows on the sheet itself, like
Fluster's notebook lines and grid. The page sets the size it's shown at, so the
image's pixel size doesn't affect the layout beyond its proportions.

**Errors.** `404` when there's no such note, the note has no such page, or the URL is malformed.

The component renders through `Image`, so the HTML is the same as an image's (`.cdrm-image`, inside
`.cdrm-image-figure` when there's a title or caption).

### PDF pages

```text
<base>pdf-image/<pdf>/<page>
fluster-asset://pdf-image/einstein-1905/3
```

| Part | Meaning |
| --- | --- |
| `pdf` | Which PDF. It can contain `/`, so the page is whatever follows the **last** `/`. |
| `page` | The page's position in the file, a whole number from 1. It isn't the number printed on it. |

**Finding the PDF.** The host looks for a PDF the user gave the id `pdf`, then for the one attached
to the bibliography entry with that citation key, then for one whose own internal id is `pdf`.

**The answer** is a picture of the whole page, in any format browsers show, at a resolution the host
chooses. It's never the PDF: the host does the conversion, so the page needs nothing that can read
one. Draw it the way a PDF viewer shows it, cropped to its crop box and turned by its rotation, on
white. Fluster sends PNG, 1836 pixels wide, or smaller for a page so tall that it would pass 4096
pixels. It leaves out what the user has drawn on the page.

Send `Cache-Control: no-store`: the URL stays the same when the PDF is replaced. The page looks the
same in light and dark mode, so there's no `appearance`.

**Errors.** `404` when there's no such PDF, it has no such page, it can't be opened without a
password, or the URL is malformed.

Without an `id`, or without an asset base URL, the component shows its title in place of the image
and adds a warning to `MdxParsingResult::warnings`. It renders through `Image`, like `Paper`.

### Network

```text
<base>network/<note>?strategy=<name>[&strategy=<name>…]
fluster-asset://network/free-body-diagrams?strategy=link&strategy=tag
```

`Network` compiles to a web component that is given the URL and the strategies separately, and
joins them when it asks:

```html
<cdrm-network href="<base>network/<note>" strategies="link tag" zoom="1" theme="{…}"></cdrm-network>
```

`note` is everything between `network/` and `?`, percent-decoded, and can contain `/`. It's chosen
and looked up like a paper's note ([Finding the note](#paper)), with `origin` as the property. It's
empty for [every note](#every-note).

**The answer** is `application/json`, with `Cache-Control: no-store`:

```json
{
  "origin": "n1",
  "nodes": [
    { "id": "n1", "title": "Forces" },
    { "id": "n2", "title": "Friction" }
  ],
  "links": [{ "source": "n1", "target": "n2", "strategy": "link" }]
}
```

Node ids are the host's choice, unique in the answer. `origin` and both ends of every link are node
ids. `nodes` always has the origin, even when nothing is related to it. Clicking a
note sends the same event as a link to a note, `cdrm-note-id-link-click`, with the node's id as its
`noteId`, so the host must be able to open a note by the ids it sends.

**Strategies.** The answer joins what each one finds, with each note in `nodes` once:

| Strategy | Notes | Links |
| --- | --- | --- |
| `link` | Those the origin links to, those they link to, and so on to the end. Visit each note once: notes can link in circles. | From each note to the notes it links to |
| `topic`, `subject` | Those with the origin's topic or subject | From the origin to each |
| `bib-entry`, `tag` | Those sharing at least one with the origin | From the origin to each |

A strategy finds nothing when the origin has no topic, subject, entries or tags. Ignore strategies
the host doesn't know. With none, use `link`.

#### Every note

```text
<base>network/?strategy=all
<base>network/<note>?strategy=all
```

`strategy=all` asks for every note in the library, including those without links, and a link from
each note to each note it links to. It's always the only strategy. Leave out links to notes that
don't exist and from a note to itself, and send a link once however often a note repeats it. Two
notes that link to each other have two links, one each way. The links' `strategy` is `link`.

`note` is empty unless the component names an `origin`. Without one, leave `origin` out of the
answer. With one, it's the note to emphasize, and doesn't change which notes are in the answer. A
library without notes is `200` with empty `nodes` and `links`, not a `404`.

#### Every tag, topic or subject

```text
<base>network/?strategy=tag
```

With an empty `note`, `tag`, `topic` and `subject` ask for the whole library, joined through hubs.
Each tag, topic or subject that a note has is a node of its own, with a `kind`, and every note links
to those it has. Leave out notes that have none, tags that no note has, and `origin`.

```json
{
  "nodes": [
    { "id": "n1", "title": "Forces" },
    { "id": "tag:core", "title": "core", "kind": "tag" }
  ],
  "links": [{ "source": "n1", "target": "tag:core", "strategy": "tag" }]
}
```

`kind` is `tag`, `topic` or `subject`, and a hub's `title` is the name to show. Clicking a hub sends
the window event `cdrm-network-group-click` with `{ kind, title }`, not the one for a note. The
`Network` component always names a note for these strategies, so only a page of the host's own that
writes the element itself asks for this.

**Errors.** `404` when there's no such note, or when `note` is empty and the strategy isn't one of
`all`, `tag`, `topic` and `subject`.
`buildNetwork` in
`packages/typescript/conundrum_ts/dev/network_mock_host.ts` is a small working example of a host.

### Kanban

```text
<base>kanban/<kind>/<id>
fluster-asset://kanban/card/rotational-inertia
```

`kind` is `board`, `list` or `card`. `id` is everything after it, percent-decoded: the item's
`user_defined_id`, which can contain `/`. When several items of a kind have the same one, answer
with the oldest.

The components compile to an element Conundrum doesn't define. The host registers
`cdrm-kanban-board`, `cdrm-kanban-list` and `cdrm-kanban-card`, and draws them:

```html
<cdrm-kanban-card href="<base>kanban/card/<id>" reference="<id>">Kanban card: <id></cdrm-kanban-card>
```

A host that doesn't still shows the text inside. `href` is empty when the note gives no id, or the
host has no asset base URL.

**The answer** is a `KanbanEmbed` (`ecosystem/kanban/kanban_events.rs`) as `application/json`, with
`Cache-Control: no-store`. It has the whole board even for a card, so that the card can be moved to
the board's other lists.

**Changes.** The page sends a `KanbanChange` to the host as a `kanban-change` message. Once it's
saved, or refused, the host sends the window event `cdrm-kanban-changed`, and the elements ask
again. `answered_change_ids` in the answer lists the recent changes the host is done with, so each
element knows when to stop showing its own.

**Errors.** `404` when nothing has that id.

## The compile-time route

`DatasetProvider` (`ecosystem/datasets/dataset_provider.rs`):

```rust
pub trait DatasetProvider: Send + Sync {
    fn dataset(&self, url: String) -> Result<Option<DatasetSource>, DatasetProviderError>;
}
```

The host installs one with `set_dataset_provider`, once, at launch. Setting another replaces it.

- **The argument** is the asset's URL, the same one the page would load.
- **`Ok(None)`** means there's no such dataset. **`Err`** means it couldn't be read. Either becomes
  a warning on the note, which still compiles. A provider must never panic.
- **Threads:** components compile in parallel, so calls come from several threads at once, and never
  from the main thread. Conundrum holds no lock during a call. A provider must not wait for the
  host's main thread, which may itself be waiting for the compile.
- **Caching:** results are cached by name until the host reports a change.
  `DatasetSource::version` must change whenever the contents do.

### Arrays

`ArrayProvider` (`ecosystem/arrays/array_provider.rs`) answers `array("heat-grid")`:

```rust
pub trait ArrayProvider: Send + Sync {
    fn array(&self, url: String) -> Result<Option<ArraySource>, ArrayProviderError>;
}
```

The host installs one with `set_array_provider`, under the same rules about threads and panics.

- **`ArraySource::bytes`** is a NumPy `.npy` file, of numbers only.
- **Caching:** arrays are cached by name. Call `invalidate_array` when one is saved, renamed or deleted.
- **Checking a file:** `inspect_array` gives its type, its shape and a corner of its values.

### Templates

`TemplateProvider` (`ecosystem/templates/template_provider.rs`) answers `<Template id="…" data={…} />`:

```rust
pub trait TemplateProvider: Send + Sync {
    fn fill(&self, id: String, data: String) -> Result<Option<FilledTemplate>, TemplateProviderError>;
}
```

The host installs one with `set_template_provider`, under the same rules about threads and panics.

- **`data`** is always a JSON object, `{}` when the note gives none.
- **`FilledTemplate::text`** is Conundrum, without front matter. It's read in place of the component,
  so it shares the note's `Logic` variables and numbering. The host chooses how templates are filled
  in. Fluster uses `handlebars.js`, for templates that ask for it.
- **`FilledTemplate::warning`** is for something the note's author should know, though the template
  still shows.
- **`Ok(None)`** means there's no such template. **`Err`** has the reason, as a sentence. Either is
  shown in the template's place, with a warning on the note.
- **Nothing is cached.** When a template changes, the host compiles the notes that show it again.

## Finding the assets a note uses

`MdxParsingResult::assets` lists what a note refers to, as an `AssetType` and an id, for bundling a
shared note with its assets. `Paper` isn't listed yet.

## Adding a kind

1. Choose a lowercase kind and say exactly what its reference looks like.
2. Build the URL with `UIParams::asset_url`. Add `?name=value` only for things that change how the
   asset is shown, never for which asset it is.
3. Decide what the component shows without a host, and when the asset is missing.
4. Decide how the page learns that the asset changed.
5. Add it to the table above, with any headers it needs.

## Open questions

- **Versioning.** A host can't say which kinds it supports, or which version of this API it
  implements.
- **Changes.** Nothing tells an open page that an asset changed. `no-store` only helps the next time
  the page asks.
- **One provider interface.** Datasets have their own trait. Citations for the editor's
  autocomplete will need a provider too, so a general one may be better than one trait for each.
- **Servers.** A host on the web would use `https://…/` as its base. Sign-in, and stopping one
  user's note from loading another's assets, aren't covered.
- **Ambiguous ids.** One note's front matter `id` could equal another's internal id. The front
  matter wins, so the second note would show the wrong paper. Separate URL forms would prevent it.
- **Shared notes.** `Paper` pointing at another note finds nothing on a device without that note.
