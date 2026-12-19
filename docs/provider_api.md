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
| The host implements | A URL handler for its asset URLs | The `DatasetProvider` trait |
| Used for | Everything the browser can show or fetch itself | Data the compiler must read to write the HTML |
| Used by | `Image`, `Audio`, `Video`, `Model`, `Table`, `Paper` | The plots, and `Table` in text formats |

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
| `paper` | `Paper` | `<note>/<page>` | An image of the page. See [Paper](#paper) |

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
- **`paper`:** send `Cache-Control: no-store`. The URL stays the same when the drawing changes.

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
image: white for `light`, dark gray for `dark`. The page sets the size it's shown at, so the
image's pixel size doesn't affect the layout beyond its proportions.

**Errors.** `404` when there's no such note, the note has no such page, or the URL is malformed.

The component renders through `Image`, so the HTML is the same as an image's (`.cdrm-image`, inside
`.cdrm-image-figure` when there's a title or caption).

## The compile-time route

`DatasetProvider` (`ecosystem/datasets/dataset_provider.rs`) is the only one so far:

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
