/**
 * `<cdrm-table>`'s styles, scoped to its shadow root: a plain data table. A row of controls, a
 * bordered table with thin rules between its rows, and a line of small print under it. Nothing
 * is filled in, so it sits on any page.
 *
 * Colors come from the page's theme variables (`--foreground`, `--muted-foreground`, … as HSL
 * triplets), which reach inside the shadow root. The fallbacks are Conundrum's light theme.
 * Borders are the foreground at low opacity rather than `--border`: many dark themes give
 * `--border`, `--muted` and `--card` the same value, which makes a border disappear.
 *
 * The custom properties set here are inherited by a Markdown table in the light DOM too, so
 * `markup_table.ts` uses the same ones.
 */
import { iconStyle } from "./table_icons";

export const TABLE_CSS = /* css */ `
:host {
    --_fg: hsl(var(--foreground, 222.2 84% 4.9%));
    --_muted-fg: hsl(var(--muted-foreground, 215.4 16.3% 46.9%));
    --_popover: hsl(var(--popover, var(--background, 0 0% 100%)));
    --_ring: hsl(var(--ring, 221.2 83.2% 53.3%));
    --_danger: color-mix(in srgb, hsl(var(--destructive, 0 84.2% 60.2%)) 75%, var(--_fg));
    --_radius: 0.5rem;
    --_radius-control: 0.375rem;

    --_line: color-mix(in srgb, var(--_fg) 12%, transparent);
    --_line-control: color-mix(in srgb, var(--_fg) 16%, transparent);
    --_hover: color-mix(in srgb, var(--_fg) 4%, transparent);
    --_hover-control: color-mix(in srgb, var(--_fg) 7%, transparent);
    /* A highlighter, the same in every theme, for filter matches. */
    --_mark: rgb(250 204 21 / 0.38);

    --_cell-x: 0.75rem;
    --_cell-y: 0.5625rem;
    --_head-height: 2.5rem;
    --_head-bg: transparent;

    display: block;
    margin-block: 1.5rem;
    color: var(--_fg);
    font: inherit;
    font-size: 0.875rem;
    line-height: 1.43;
}

:host([hidden]),
[hidden] {
    display: none !important;
}

* {
    box-sizing: border-box;
}

.root {
    container-type: inline-size;
}

.title {
    margin-bottom: 0.75rem;
    font-size: 1rem;
    font-weight: 600;
    letter-spacing: -0.01em;
    overflow-wrap: anywhere;
}

/* Controls ------------------------------------------------------------------------------- */

.toolbar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;
    margin-bottom: 0.75rem;
}

input,
.button {
    height: 2.25rem;
    margin: 0;
    border: 1px solid var(--_line-control);
    border-radius: var(--_radius-control);
    background: transparent;
    color: inherit;
    font: inherit;
    font-size: 0.875rem;
    outline: none;
    transition: border-color 120ms ease, background-color 120ms ease, box-shadow 120ms ease;
}

input {
    -webkit-appearance: none;
    appearance: none;
    flex: 0 1 24rem;
    min-width: 0;
    padding: 0 0.75rem;
}

input::placeholder {
    color: var(--_muted-fg);
    opacity: 1;
}

input::-webkit-search-decoration {
    -webkit-appearance: none;
}

.button {
    display: inline-flex;
    flex: none;
    align-items: center;
    justify-content: center;
    gap: 0.375rem;
    padding: 0 0.875rem;
    font-weight: 500;
    text-decoration: none;
    white-space: nowrap;
    cursor: pointer;
    user-select: none;
    -webkit-user-select: none;
}

.button.small {
    height: 2rem;
    padding: 0 0.75rem;
    font-size: 0.8125rem;
}

.button:hover,
.button[aria-expanded="true"] {
    background: var(--_hover-control);
}

input:focus-visible,
.button:focus-visible {
    border-color: var(--_ring);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--_ring) 30%, transparent);
}

.button:disabled {
    background: transparent;
    opacity: 0.5;
    cursor: default;
}

/* On the right, with or without the filter box beside it. */
.toolbar .button {
    margin-left: auto;
}

.chevron {
    width: 1rem;
    height: 1rem;
    margin-right: -0.25rem;
    background: var(--_muted-fg);
    ${iconStyle("chevron")}
}

/* The Columns menu ------------------------------------------------------------------------ */

.menu {
    position: fixed;
    inset: auto;
    margin: 0;
    min-width: 10rem;
    max-width: min(20rem, calc(100vw - 1rem));
    max-height: min(20rem, calc(100vh - 1rem));
    padding: 0.25rem;
    overflow-y: auto;
    overscroll-behavior: contain;
    border: 1px solid var(--_line);
    border-radius: var(--_radius);
    background: var(--_popover);
    color: var(--_fg);
    font-size: 0.875rem;
    box-shadow: 0 4px 12px rgb(0 0 0 / 0.12);
}

.menu button {
    display: flex;
    width: 100%;
    align-items: center;
    gap: 0.5rem;
    padding: 0.375rem 0.75rem 0.375rem 0.5rem;
    border: 0;
    border-radius: calc(var(--_radius) - 0.25rem);
    background: none;
    color: inherit;
    font: inherit;
    text-align: left;
    overflow-wrap: anywhere;
    outline: none;
    cursor: pointer;
}

.menu button::before {
    content: "";
    flex: none;
    width: 1rem;
    height: 1rem;
    background: currentColor;
    opacity: 0;
    ${iconStyle("check")}
}

.menu button[aria-checked="true"]::before {
    opacity: 1;
}

.menu button:hover,
.menu button:focus-visible {
    background: var(--_hover-control);
}

.menu button[aria-disabled="true"] {
    background: none;
    opacity: 0.5;
    cursor: default;
}

/* Table ----------------------------------------------------------------------------------- */

.frame {
    overflow: hidden;
    border: 1px solid var(--_line);
    border-radius: var(--_radius);
}

.scroll {
    max-height: var(--cdrm-table-max-height, none);
    overflow: auto;
}

.scroll:focus-visible {
    border-radius: calc(var(--_radius) - 1px);
    outline: 2px solid var(--_ring);
    outline-offset: -2px;
}

table {
    width: 100%;
    border-collapse: separate;
    border-spacing: 0;
}

th {
    position: sticky;
    top: 0;
    z-index: 1;
    padding: 0;
    border-bottom: 1px solid var(--_line);
    background: var(--_head-bg);
    font-weight: 500;
    text-align: left;
    white-space: nowrap;
}

th.numeric,
td.numeric {
    text-align: right;
    font-variant-numeric: tabular-nums;
}

/* A first column of numbers is usually an index: no wider than it needs, so it isn't pushed away
   from the table's edge. */
th.numeric:first-child {
    width: 1%;
}

th button {
    display: inline-flex;
    width: 100%;
    height: var(--_head-height);
    align-items: center;
    gap: 0.375rem;
    padding: 0 var(--_cell-x);
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: inherit;
    cursor: pointer;
}

/* Before the label, so the label lines up with the numbers under it. */
th.numeric button {
    flex-direction: row-reverse;
}

th button:focus-visible {
    border-radius: var(--_radius-control);
    outline: 2px solid var(--_ring);
    outline-offset: -2px;
}

.sort {
    flex: none;
    width: 0.875rem;
    height: 0.875rem;
    background: currentColor;
    opacity: 0;
    transition: opacity 120ms ease;
    ${iconStyle("unsorted")}
}

th button:hover .sort,
th button:focus-visible .sort {
    opacity: 0.5;
}

/* Nothing hovers on a touch screen, so the headings say they can be tapped. */
@media (hover: none) {
    .sort {
        opacity: 0.5;
    }
}

th[aria-sort] button .sort {
    opacity: 1;
}

th[aria-sort="ascending"] .sort {
    ${iconStyle("ascending")}
}

th[aria-sort="descending"] .sort {
    ${iconStyle("descending")}
}

td {
    padding: var(--_cell-y) var(--_cell-x);
    vertical-align: middle;
}

tr + tr > td {
    border-top: 1px solid var(--_line);
}

/* A number, date or name stays on one line; the table scrolls sideways if it must. */
td.numeric,
td.short {
    white-space: nowrap;
}

@media (hover: hover) {
    tbody tr:hover td {
        background: var(--_hover);
    }
}

td.empty-cell::after {
    content: "—";
    color: var(--_muted-fg);
    opacity: 0.5;
}

mark {
    border-radius: 2px;
    background: var(--_mark);
    color: inherit;
}

.notice {
    padding: 2.25rem var(--_cell-x);
    color: var(--_muted-fg);
    text-align: center;
}

/* Under the table ------------------------------------------------------------------------- */

.errors {
    margin: 0.75rem 0 0;
    padding: 0 0 0 1.125rem;
    color: var(--_danger);
    font-size: 0.8125rem;
}

.errors li + li {
    margin-top: 0.125rem;
}

/* The space above belongs to what's in it, so an empty footer takes none. */
.footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    justify-content: space-between;
    column-gap: 1rem;
    color: var(--_muted-fg);
    font-size: 0.8125rem;
    font-variant-numeric: tabular-nums;
}

.footer > * {
    margin-top: 0.75rem;
}

.actions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 0.5rem;
    margin-left: auto;
}

.actions .button {
    color: var(--_fg);
}

.page {
    margin-right: 0.25rem;
    white-space: nowrap;
}

@media (pointer: coarse) {
    /* Safari on iOS zooms the page into a field with smaller text. */
    input {
        font-size: 1rem;
    }
    .button.small {
        height: 2.25rem;
    }
    .menu button {
        padding-block: 0.5625rem;
    }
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
    .toolbar,
    .actions,
    .sort,
    .count:not(.partial) {
        display: none !important;
    }
    .scroll {
        max-height: none;
        overflow: visible;
    }
    th {
        position: static;
    }
}
`;
