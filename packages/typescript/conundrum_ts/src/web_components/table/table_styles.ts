/**
 * `<cdrm-table>`'s styles, scoped to its shadow root. Colors come from the page's theme variables
 * (`--border`, `--muted`, `--primary`, … as HSL triplets), which reach inside the shadow root, so
 * the table follows light and dark mode and the host app's theme. The fallbacks are Conundrum's
 * light theme, for pages that don't define them.
 */
export const TABLE_CSS = /* css */ `
:host {
    --_border: hsl(var(--border, 214.3 31.8% 91.4%));
    --_card: hsl(var(--card, 0 0% 100%));
    --_fg: hsl(var(--foreground, 222.2 84% 4.9%));
    --_muted: hsl(var(--muted, 210 40% 96.1%));
    --_muted-fg: hsl(var(--muted-foreground, 215.4 16.3% 46.9%));
    --_primary: hsl(var(--primary, 198.6 88.7% 48.4%));
    --_ring: hsl(var(--ring, 221.2 83.2% 53.3%));
    --_radius: var(--radius-lg, 0.5rem);

    display: block;
    margin-block: 1.5rem;
    color: var(--_fg);
    font: inherit;
    font-size: 0.875rem;
    line-height: 1.45;
}

:host([hidden]) {
    display: none;
}

* {
    box-sizing: border-box;
}

.frame {
    overflow: hidden;
    border: 1px solid var(--_border);
    border-radius: var(--_radius);
    background: var(--_card);
    box-shadow: 0 1px 2px 0 rgb(0 0 0 / 0.04);
}

/* Toolbar --------------------------------------------------------------------------------- */

.toolbar {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 0.625rem;
    border-bottom: 1px solid var(--_border);
}

.toolbar[hidden] {
    display: none;
}

.search {
    position: relative;
    flex: 1 1 auto;
    max-width: 18rem;
}

.search svg {
    position: absolute;
    top: 50%;
    left: 0.5rem;
    width: 0.9rem;
    height: 0.9rem;
    transform: translateY(-50%);
    color: var(--_muted-fg);
    pointer-events: none;
}

.search input {
    width: 100%;
    height: 1.875rem;
    padding: 0 0.5rem 0 1.75rem;
    border: 1px solid var(--_border);
    border-radius: calc(var(--_radius) - 2px);
    background: transparent;
    color: inherit;
    font: inherit;
    outline: none;
    transition: border-color 120ms ease, box-shadow 120ms ease;
}

.search input::placeholder {
    color: var(--_muted-fg);
}

.search input:focus-visible {
    border-color: var(--_ring);
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--_ring) 20%, transparent);
}

.search input::-webkit-search-cancel-button {
    cursor: pointer;
}

.count {
    margin-left: auto;
    color: var(--_muted-fg);
    font-size: 0.75rem;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
}

.dataset-footer {
    padding: 0.5rem 0.75rem;
    color: var(--_muted-fg);
    font-size: 0.75rem;
    font-variant-numeric: tabular-nums;
}

.dataset-footer[hidden] {
    display: none;
}

.open-full {
    color: inherit;
    font-weight: 500;
    text-decoration: underline;
    text-underline-offset: 2px;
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

caption {
    padding: 0.625rem 0.75rem 0;
    caption-side: top;
    color: var(--_muted-fg);
    font-size: 0.8125rem;
    text-align: left;
}

thead th {
    position: sticky;
    top: 0;
    z-index: 1;
    padding: 0;
    border-bottom: 1px solid var(--_border);
    background: color-mix(in srgb, var(--_muted) 85%, var(--_card));
    font-weight: 600;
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
    gap: 0.375rem;
    padding: 0.5rem 0.75rem;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    text-align: inherit;
    cursor: pointer;
    transition: color 120ms ease, background-color 120ms ease;
}

th.numeric button {
    flex-direction: row-reverse;
}

th button:hover {
    background: color-mix(in srgb, var(--_fg) 5%, transparent);
}

th button:focus-visible {
    outline: 2px solid var(--_ring);
    outline-offset: -2px;
}

th[aria-sort] button {
    color: var(--_primary);
}

.arrow {
    display: inline-flex;
    flex: none;
    width: 0.875rem;
    height: 0.875rem;
    opacity: 0;
    transition: opacity 120ms ease, transform 160ms ease;
}

th button:hover .arrow,
th button:focus-visible .arrow {
    opacity: 0.4;
}

th[aria-sort] .arrow {
    opacity: 1;
}

th[aria-sort="descending"] .arrow {
    transform: rotate(180deg);
}

td {
    padding: 0.4375rem 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--_border) 70%, transparent);
    vertical-align: top;
}

tbody tr:last-child td {
    border-bottom: 0;
}

tbody tr:nth-child(even) td {
    background: color-mix(in srgb, var(--_muted) 40%, transparent);
}

tbody tr:hover td {
    background: color-mix(in srgb, var(--_primary) 7%, transparent);
}

td.empty-cell::after {
    content: "—";
    color: var(--_muted-fg);
    opacity: 0.5;
}

mark {
    border-radius: 2px;
    background: color-mix(in srgb, var(--_primary) 22%, transparent);
    color: inherit;
}

/* States ---------------------------------------------------------------------------------- */

.notice {
    padding: 1.25rem 0.75rem;
    color: var(--_muted-fg);
    text-align: center;
}

.notice[hidden],
.more[hidden],
.errors[hidden] {
    display: none;
}

.more {
    display: flex;
    justify-content: center;
    padding: 0.5rem;
    border-top: 1px solid var(--_border);
}

.more button {
    padding: 0.25rem 0.75rem;
    border: 1px solid var(--_border);
    border-radius: calc(var(--_radius) - 2px);
    background: var(--_card);
    color: inherit;
    font: inherit;
    font-size: 0.75rem;
    cursor: pointer;
}

.more button:hover {
    background: var(--_muted);
}

.more button:focus-visible {
    outline: 2px solid var(--_ring);
    outline-offset: 1px;
}

.errors {
    margin: 0;
    padding: 0.5rem 0.75rem 0.5rem 2rem;
    border-top: 1px solid var(--_border);
    background: color-mix(in srgb, hsl(var(--destructive, 0 84.2% 60.2%)) 8%, transparent);
    color: hsl(var(--destructive, 0 84.2% 60.2%));
    font-size: 0.75rem;
}

slot[hidden],
table[hidden],
.markup-caption[hidden] {
    display: none;
}

.markup-caption {
    padding: 0.625rem 0.75rem;
    color: var(--_muted-fg);
    font-size: 0.8125rem;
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
    .more {
        display: none;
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
