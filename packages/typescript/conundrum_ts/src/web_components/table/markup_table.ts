/**
 * The half of `<cdrm-table>` that works on a `<table>` already in the page, which is what
 * Conundrum emits for a Markdown table. The table stays in the light DOM and its cells are never
 * rewritten, so rendered math, links and formatting (and the page's KaTeX CSS) keep working.
 * Sorting and filtering only reorder and hide rows.
 */
import { type SortState, findMatches, numericColumnsOf } from "./table_data";

const HIGHLIGHT_NAME = "cdrm-table-match";
const SORT_CLASS = "cdrm-sort";

/** Each row's place as written, so sorting can be undone even after the table is re-read. */
const originalOrder = new WeakMap<HTMLTableRowElement, number>();
const clickable = new WeakSet<HTMLTableCellElement>();
const styledRoots = new WeakSet<Node>();

/** Styles for the light DOM, which the component's shadow stylesheet can't reach. */
const MARKUP_CSS = /* css */ `
cdrm-table:defined > table {
    width: 100%;
    margin: 0;
    border-collapse: separate;
    border-spacing: 0;
}
cdrm-table:defined > table th,
cdrm-table:defined > table td {
    padding: 0.4375rem 0.75rem;
    border-bottom: 1px solid color-mix(in srgb, var(--_border) 70%, transparent);
    text-align: left;
    vertical-align: top;
}
cdrm-table:defined > table th {
    position: sticky;
    top: 0;
    z-index: 1;
    border-bottom-color: var(--_border);
    background: color-mix(in srgb, var(--_muted) 85%, var(--_card));
    font-weight: 600;
    cursor: pointer;
}
cdrm-table:defined > table tbody tr:last-child td {
    border-bottom: 0;
}
cdrm-table:defined > table tbody tr:nth-child(even) td {
    background: color-mix(in srgb, var(--_muted) 40%, transparent);
}
cdrm-table:defined > table tbody tr:hover td {
    background: color-mix(in srgb, var(--_primary) 7%, transparent);
}
cdrm-table:defined > table tr[hidden] {
    display: none;
}
cdrm-table:defined > table .numeric:not(.text-left):not(.text-center) {
    text-align: right;
    font-variant-numeric: tabular-nums;
}
cdrm-table:defined > table th.text-center,
cdrm-table:defined > table td.text-center {
    text-align: center;
}
cdrm-table:defined > table th.text-right,
cdrm-table:defined > table td.text-right {
    text-align: right;
}
cdrm-table .${SORT_CLASS} {
    margin-left: 0.375rem;
    padding: 0;
    border: 0;
    background: none;
    color: inherit;
    font: inherit;
    cursor: pointer;
    opacity: 0;
}
cdrm-table .${SORT_CLASS}::after {
    content: "↑";
}
cdrm-table th:hover .${SORT_CLASS},
cdrm-table .${SORT_CLASS}:focus-visible {
    opacity: 0.5;
}
cdrm-table th[aria-sort] .${SORT_CLASS} {
    color: var(--_primary);
    opacity: 1;
}
cdrm-table th[aria-sort="descending"] .${SORT_CLASS}::after {
    content: "↓";
}
::highlight(${HIGHLIGHT_NAME}) {
    background-color: rgb(25 170 230 / 0.28);
}
@media print {
    cdrm-table .${SORT_CLASS} {
        display: none;
    }
}
`;

function addStyles(element: Element): void {
    const root = element.getRootNode();
    const parent = root instanceof Document ? root.head : root instanceof ShadowRoot ? root : null;
    if (!parent || styledRoots.has(root)) {
        return;
    }
    styledRoots.add(root);
    const style = document.createElement("style");
    style.textContent = MARKUP_CSS;
    parent.append(style);
}

/** A cell's text for sorting and filtering: rendered math counts as the TeX it came from. */
export function cellText(cell: Element): string {
    const copy = cell.cloneNode(true) as Element;
    copy.querySelectorAll(`.${SORT_CLASS}`).forEach((el) => el.remove());
    copy.querySelectorAll(".katex").forEach((math) => {
        math.replaceWith(math.querySelector("annotation")?.textContent ?? math.textContent ?? "");
    });
    return (copy.textContent ?? "").trim();
}

/** One highlight shared by every table on the page. */
function sharedHighlight(): Highlight | null {
    if (typeof Highlight === "undefined" || !CSS.highlights) {
        return null;
    }
    let highlight = CSS.highlights.get(HIGHLIGHT_NAME);
    if (!highlight) {
        highlight = new Highlight();
        CSS.highlights.set(HIGHLIGHT_NAME, highlight);
    }
    return highlight;
}

export class MarkupTable {
    readonly headers: string[];
    readonly rows: string[][];
    readonly numericColumns: boolean[];

    private readonly head: HTMLTableRowElement;
    private readonly body: HTMLTableSectionElement;
    private readonly elements = new Map<string[], HTMLTableRowElement>();
    private ranges: Range[] = [];

    /** The host's table, if it has a header and a body to work with. */
    static find(host: Element): HTMLTableElement | null {
        const table = host.querySelector<HTMLTableElement>(":scope > table");
        return table?.tHead?.rows.length && table.tBodies.length ? table : null;
    }

    constructor(table: HTMLTableElement, onSort: (column: number) => void) {
        addStyles(table);
        this.head = table.tHead!.rows[0];
        this.body = table.tBodies[0];

        const headings = Array.from(this.head.cells, cellText);
        this.headers = headings.map((label, i) => label || `Column ${i + 1}`);

        const rows = Array.from(this.body.rows);
        rows.forEach((tr, index) => {
            if (!originalOrder.has(tr)) {
                originalOrder.set(tr, index);
            }
        });
        rows.sort((a, b) => originalOrder.get(a)! - originalOrder.get(b)!);
        this.rows = rows.map((tr) => {
            const texts = Array.from(tr.cells, cellText);
            this.elements.set(texts, tr);
            return texts;
        });
        this.numericColumns = numericColumnsOf(this.rows, this.headers.length);

        for (const tr of [this.head, ...rows]) {
            Array.from(tr.cells).forEach((cell, column) => {
                cell.classList.toggle("numeric", this.numericColumns[column] ?? false);
            });
        }

        // A table written only for its two columns (`| | |`) has no header row to show.
        table.tHead!.hidden = headings.every((label) => label === "");
        Array.from(this.head.cells).forEach((th) => this.addSortControl(th, onSort));
    }

    /** Shows exactly these rows, in this order. */
    show(visible: string[][]): void {
        const shown = new Set(visible);
        const fragment = document.createDocumentFragment();
        for (const row of [...visible, ...this.rows.filter((r) => !shown.has(r))]) {
            const tr = this.elements.get(row)!;
            tr.hidden = !shown.has(row);
            fragment.append(tr);
        }
        this.body.append(fragment);
    }

    setSort(sort: SortState | null): void {
        Array.from(this.head.cells).forEach((th, column) => {
            if (sort?.column === column) {
                th.setAttribute("aria-sort", sort.direction);
            } else {
                th.removeAttribute("aria-sort");
            }
        });
    }

    /** Marks filter matches without touching the cells. Math is left alone. */
    highlight(terms: string[]): void {
        const highlight = sharedHighlight();
        if (!highlight) {
            return;
        }
        this.clearHighlights();
        if (terms.length === 0) {
            return;
        }
        const walker = document.createTreeWalker(this.body, NodeFilter.SHOW_TEXT);
        for (let node = walker.nextNode(); node; node = walker.nextNode()) {
            if (node.parentElement?.closest(".katex, tr[hidden]")) {
                continue;
            }
            for (const [start, end] of findMatches(node.textContent ?? "", terms)) {
                const range = document.createRange();
                range.setStart(node, start);
                range.setEnd(node, end);
                highlight.add(range);
                this.ranges.push(range);
            }
        }
    }

    clearHighlights(): void {
        const highlight = sharedHighlight();
        this.ranges.forEach((range) => highlight?.delete(range));
        this.ranges = [];
    }

    private addSortControl(th: HTMLTableCellElement, onSort: (column: number) => void): void {
        if (!th.querySelector(`:scope > .${SORT_CLASS}`)) {
            const button = document.createElement("button");
            button.type = "button";
            button.className = SORT_CLASS;
            button.setAttribute("aria-label", `Sort by ${cellText(th) || "this column"}`);
            th.append(button);
        }
        if (!clickable.has(th)) {
            clickable.add(th);
            th.addEventListener("click", (event) => {
                // A link or other control in the heading keeps its own click.
                const control = (event.target as Element).closest("a, button, input");
                if (!control || control.classList.contains(SORT_CLASS)) {
                    onSort(th.cellIndex);
                }
            });
        }
    }
}
