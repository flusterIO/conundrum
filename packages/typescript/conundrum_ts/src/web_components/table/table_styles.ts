/**
 * `<cdrm-table>`'s styles, scoped to its shadow root. Colors come from the page's theme variables
 * (`--foreground`, `--card`, `--muted-foreground`, … as HSL triplets), which reach inside the
 * shadow root, so the table follows light and dark mode and the host app's theme. The fallbacks
 * are Conundrum's light theme, for pages that don't define them.
 *
 * Rules and tints are mixed from the theme's foreground into its card color rather than read from
 * `--border` and `--muted`: many dark themes give those two the same value, which flattens a
 * table's header, rows and frame into one another. The custom properties set on `:host` are
 * inherited by a Markdown table in the light DOM too, so `markup_table.ts` uses the same ones.
 */
export const TABLE_CSS = /* css */ `
:host {
    --_card: hsl(var(--card, 0 0% 100%));
    --_fg: hsl(var(--foreground, 222.2 84% 4.9%));
    --_muted-fg: hsl(var(--muted-foreground, 215.4 16.3% 46.9%));
    --_ring: hsl(var(--ring, 221.2 83.2% 53.3%));
    --_danger: color-mix(in srgb, hsl(var(--destructive, 0 84.2% 60.2%)) 75%, var(--_fg));
    --_radius: var(--radius-lg, 0.5rem);

    /* The frame and the rule under the headings. */
    --_line: color-mix(in srgb, var(--_fg) 11%, var(--_card));
    /* Between rows, and around the toolbar and footers. */
    --_line-soft: color-mix(in srgb, var(--_fg) 6.5%, var(--_card));
    /* Footers, and the filter field at rest. */
    --_wash: color-mix(in srgb, var(--_fg) 2.5%, var(--_card));
    --_field: color-mix(in srgb, var(--_fg) 5%, var(--_card));
    --_hover: color-mix(in srgb, var(--_fg) 3.5%, transparent);
    /* A highlighter, the same in every theme, for filter matches. */
    --_mark: rgb(250 204 21 / 0.38);

    --_cell-x: 0.875rem;
    --_cell-y: 0.5625rem;

    display: block;
    margin-block: 1.5rem;
    color: var(--_fg);
    font: inherit;
    font-size: 0.875rem;
    line-height: 1.45;
}

:host([hidden]),
[hidden] {
    display: none !important;
}

* {
    box-sizing: border-box;
}

.frame {
    container-type: inline-size;
    overflow: hidden;
    border: 1px solid var(--_line);
    border-radius: calc(var(--_radius) + 0.25rem);
    background: var(--_card);
}

/* Toolbar: the title on the left, the row count and the filter on the right -------------- */

.toolbar {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem 0.75rem;
    padding: 0.625rem 0.625rem 0.625rem var(--_cell-x);
    border-bottom: 1px solid var(--_line-soft);
}

.title {
    flex: 1 1 auto;
    min-width: 0;
    font-size: 0.9375rem;
    font-weight: 600;
    letter-spacing: -0.006em;
    overflow-wrap: anywhere;
}

/* Without a title, the count takes its place on the left. */
.toolbar:not(.titled) .count {
    margin-right: auto;
}

.count {
    color: var(--_muted-fg);
    font-size: 0.75rem;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
}

.search {
    position: relative;
    flex: 0 1 14rem;
    min-width: 9rem;
}

.search svg {
    position: absolute;
    top: 50%;
    left: 0.5625rem;
    width: 0.875rem;
    height: 0.875rem;
    transform: translateY(-50%);
    color: var(--_muted-fg);
    pointer-events: none;
}

.search input {
    width: 100%;
    height: 1.875rem;
    padding: 0 0.625rem 0 1.875rem;
    border: 1px solid transparent;
    border-radius: calc(var(--_radius) - 1px);
    background: var(--_field);
    color: inherit;
    font: inherit;
    font-size: 0.8125rem;
    outline: none;
    transition: border-color 120ms ease, background-color 120ms ease, box-shadow 120ms ease;
}

.search input::placeholder {
    color: var(--_muted-fg);
}

.search input:hover {
    border-color: var(--_line-soft);
}

.search input:focus-visible {
    border-color: color-mix(in srgb, var(--_ring) 60%, transparent);
    background: var(--_card);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--_ring) 16%, transparent);
}

.search input::-webkit-search-cancel-button {
    cursor: pointer;
}

/* In a narrow note the filter gets a line of its own, the full width. */
@container (max-width: 28rem) {
    .titled .search {
        flex-basis: 100%;
    }
    .toolbar:not(.titled) .search {
        flex-grow: 1;
    }
}

/* Table ----------------------------------------------------------------------------------- */

.scroll {
    max-height: var(--cdrm-table-max-height, 32rem);
    overflow: auto;
    overscroll-behavior: contain;
}

.scroll:focus-visible {
    outline: 2px solid var(--_ring);
    outline-offset: -2px;
}

table {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
}

thead th {
    position: sticky;
    top: 0;
    z-index: 1;
    padding: 0;
    border-bottom: 1px solid var(--_line);
    background: var(--_card);
    color: var(--_muted-fg);
    font-size: 0.8125rem;
    font-weight: 500;
    text-align: left;
    white-space: nowrap;
}

th.numeric,
td.numeric {
    text-align: right;
    font-variant-numeric: tabular-nums;
}

th button {
    display: inline-flex;
    width: 100%;
    align-items: center;
    gap: 0.3125rem;
    padding: 0.5625rem var(--_cell-x);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: inherit;
    cursor: pointer;
    transition: color 120ms ease;
}

th.numeric button {
    flex-direction: row-reverse;
}

th button:hover,
th[aria-sort] button {
    color: var(--_fg);
}

th button:focus-visible {
    outline: 2px solid var(--_ring);
    outline-offset: -2px;
    border-radius: calc(var(--_radius) - 2px);
}

.arrow {
    display: inline-flex;
    flex: none;
    width: 0.8125rem;
    height: 0.8125rem;
    opacity: 0;
    transition: opacity 120ms ease, transform 160ms ease;
}

th button:hover .arrow,
th button:focus-visible .arrow {
    opacity: 0.45;
}

th[aria-sort] .arrow {
    opacity: 1;
}

th[aria-sort="descending"] .arrow {
    transform: rotate(180deg);
}

td {
    padding: var(--_cell-y) var(--_cell-x);
    border-bottom: 1px solid var(--_line-soft);
    vertical-align: top;
}

tbody tr:last-child td {
    border-bottom: 0;
}

@media (hover: hover) {
    tbody tr:hover td {
        background: var(--_hover);
    }
}

td.empty-cell::after {
    content: "—";
    color: var(--_muted-fg);
    opacity: 0.45;
}

mark {
    border-radius: 2px;
    background: var(--_mark);
    color: inherit;
}

/* States and footers ---------------------------------------------------------------------- */

.notice {
    padding: 2rem var(--_cell-x);
    color: var(--_muted-fg);
    text-align: center;
}

.more {
    display: flex;
    justify-content: center;
    padding: 0.5rem;
    border-top: 1px solid var(--_line-soft);
    background: var(--_wash);
}

.more button {
    padding: 0.3125rem 0.875rem;
    border: 1px solid var(--_line);
    border-radius: calc(var(--_radius) - 1px);
    background: var(--_card);
    color: inherit;
    font: inherit;
    font-size: 0.75rem;
    font-weight: 500;
    cursor: pointer;
    transition: border-color 120ms ease;
}

.more button:hover {
    border-color: color-mix(in srgb, var(--_fg) 22%, var(--_card));
}

.more button:focus-visible {
    outline: 2px solid var(--_ring);
    outline-offset: 1px;
}

.dataset-footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    gap: 0.25rem 1rem;
    padding: 0.4375rem 0.5rem 0.4375rem var(--_cell-x);
    border-top: 1px solid var(--_line-soft);
    background: var(--_wash);
    color: var(--_muted-fg);
    font-size: 0.75rem;
    font-variant-numeric: tabular-nums;
}

.open-full {
    display: inline-flex;
    align-items: center;
    gap: 0.375rem;
    margin-left: auto;
    padding: 0.25rem 0.5rem;
    border-radius: calc(var(--_radius) - 2px);
    color: var(--_fg);
    font-weight: 500;
    text-decoration: none;
    transition: background-color 120ms ease;
}

.open-full svg {
    width: 0.8125rem;
    height: 0.8125rem;
    color: var(--_muted-fg);
}

.open-full:hover {
    background: color-mix(in srgb, var(--_fg) 6%, transparent);
}

.open-full:focus-visible {
    outline: 2px solid var(--_ring);
    outline-offset: 0;
}

.errors {
    margin: 0;
    padding: 0.625rem var(--_cell-x) 0.625rem calc(var(--_cell-x) + 1.125rem);
    border-top: 1px solid color-mix(in srgb, var(--_danger) 25%, var(--_card));
    background: color-mix(in srgb, var(--_danger) 7%, var(--_card));
    color: var(--_danger);
    font-size: 0.75rem;
}

.errors li + li {
    margin-top: 0.125rem;
}

.visually-hidden {
    position: absolute;
    width: 1px;
    height: 1px;
    overflow: hidden;
    clip: rect(0 0 0 0);
    white-space: nowrap;
}

@media (prefers-reduced-motion: reduce) {
    * {
        transition: none !important;
    }
}

@media print {
    .search,
    .count,
    .more {
        display: none !important;
    }
    .scroll {
        max-height: none;
        overflow: visible;
    }
    thead th {
        position: static;
    }
}
`;
