/**
 * `<cdrm-table>`: an interactive table, from a `<table>` inside it or from CSV.
 *
 * ```html
 * <cdrm-table><table><thead>…</thead><tbody>…</tbody></table></cdrm-table>
 * ```
 *
 * A `<table>` child (what Markdown tables compile to) is shown as written and gains sorting and
 * filtering; see `markup_table.ts`. Otherwise the table is built from CSV:
 *
 * ```html
 * <cdrm-table caption="Trials" csv="trial,speed (m/s)&#10;1,3.2&#10;2,4.1"></cdrm-table>
 * ```
 *
 * Attributes (`delimiter` and `no-header` apply to CSV only):
 * - `csv`: the CSV text. Without it, the element's own text content is read instead, so
 *   `<cdrm-table>trial,speed …</cdrm-table>` works too.
 * - `delimiter`: a one-character delimiter. Detected from the content when omitted.
 * - `no-header`: the first row is data, not column names.
 * - `caption`: a caption above the table, also its accessible name.
 * - `no-filter`: hides the filter box.
 *
 * Click a column heading to sort by it: ascending, then descending, then back to the CSV's
 * order. Columns whose cells are all numbers sort numerically and are right-aligned. Typing in
 * the filter box keeps the rows containing every word and highlights the matches.
 *
 * The CSS custom property `--cdrm-table-max-height` (default `32rem`) sets how tall the table gets
 * before it scrolls; its header row stays in view while scrolling.
 */
import { MarkupTable } from "./markup_table";
import { TABLE_CSS } from "./table_styles";
import {
    type CsvTable,
    type SortState,
    filterRows,
    matchRuns,
    parseCsvTable,
    queryTerms,
    sortRows,
} from "./table_data";

/** Rows rendered at first, and added by each "Show more". Keeps huge CSVs responsive. */
const PAGE_SIZE = 250;

const SEARCH_ICON = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><circle cx="11" cy="11" r="7"/><path d="m20 20-3.5-3.5"/></svg>`;
const ARROW_ICON = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.25" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M12 19V5"/><path d="m5 12 7-7 7 7"/></svg>`;

/** `HTMLElement`, or a stand-in where there's no DOM (server rendering), so importing is safe. */
const ElementBase: typeof HTMLElement =
    typeof HTMLElement === "undefined"
        ? (class {} as unknown as typeof HTMLElement)
        : HTMLElement;

let sharedSheet: CSSStyleSheet | null = null;

function styleSheet(): CSSStyleSheet | null {
    if (sharedSheet) {
        return sharedSheet;
    }
    try {
        const sheet = new CSSStyleSheet();
        sheet.replaceSync(TABLE_CSS);
        sharedSheet = sheet;
        return sheet;
    } catch {
        // No constructable stylesheets (older WebKit): fall back to a <style> element.
        return null;
    }
}

export class ConundrumTable extends ElementBase {
    static readonly elementName = "cdrm-table";
    static readonly observedAttributes = ["csv", "delimiter", "no-header", "caption", "no-filter"];

    private table: CsvTable = { headers: [], rows: [], numericColumns: [], errors: [] };
    private sort: SortState | null = null;
    private terms: string[] = [];
    private limit = PAGE_SIZE;
    private filterFrame = 0;
    private dirty = true;

    private readonly root: ShadowRoot;
    private readonly toolbar: HTMLDivElement;
    private readonly input: HTMLInputElement;
    private readonly count: HTMLSpanElement;
    private readonly scroller: HTMLDivElement;
    private readonly tableElement: HTMLTableElement;
    private readonly captionElement: HTMLTableCaptionElement;
    private readonly headRow: HTMLTableRowElement;
    private readonly body: HTMLTableSectionElement;
    private readonly notice: HTMLDivElement;
    private readonly more: HTMLDivElement;
    private readonly moreButton: HTMLButtonElement;
    private readonly errorList: HTMLUListElement;
    private readonly textObserver: MutationObserver;
    private readonly slotElement: HTMLSlotElement;
    private readonly slotCaption: HTMLDivElement;
    /** Set while the table comes from a `<table>` child rather than CSV. */
    private markup: MarkupTable | null = null;

    constructor() {
        super();
        this.root = this.attachShadow({ mode: "open" });
        const sheet = styleSheet();
        if (sheet) {
            this.root.adoptedStyleSheets = [sheet];
        } else {
            const style = document.createElement("style");
            style.textContent = TABLE_CSS;
            this.root.append(style);
        }

        const frame = this.make("div", "frame");

        this.toolbar = this.make("div", "toolbar");
        const search = this.make("label", "search");
        search.innerHTML = SEARCH_ICON;
        this.input = this.make("input");
        this.input.type = "search";
        this.input.placeholder = "Filter rows";
        this.input.autocomplete = "off";
        this.input.spellcheck = false;
        this.input.setAttribute("aria-label", "Filter rows");
        this.input.addEventListener("input", () => this.scheduleFilter());
        search.append(this.input);
        this.count = this.make("span", "count");
        this.count.setAttribute("aria-live", "polite");
        this.toolbar.append(search, this.count);

        this.scroller = this.make("div", "scroll");
        this.scroller.tabIndex = 0;
        this.scroller.setAttribute("role", "region");
        this.tableElement = this.make("table");
        this.captionElement = this.make("caption");
        const head = this.make("thead");
        this.headRow = this.make("tr");
        head.append(this.headRow);
        this.body = this.make("tbody");
        this.tableElement.append(this.captionElement, head, this.body);
        this.slotCaption = this.make("div", "markup-caption");
        this.slotElement = this.make("slot");
        this.scroller.append(this.tableElement, this.slotCaption, this.slotElement);

        this.notice = this.make("div", "notice");
        this.more = this.make("div", "more");
        this.moreButton = this.make("button");
        this.moreButton.type = "button";
        this.moreButton.addEventListener("click", () => {
            this.limit += PAGE_SIZE;
            this.renderBody();
        });
        this.more.append(this.moreButton);
        this.errorList = this.make("ul", "errors");

        frame.append(this.toolbar, this.scroller, this.notice, this.more, this.errorList);
        this.root.append(frame);

        // Without a `csv` attribute the table is read from the element's children, which may
        // arrive (or be filled in by a script) later.
        this.textObserver = new MutationObserver(() => {
            if (!this.hasAttribute("csv")) {
                this.dirty = true;
                this.render();
            }
        });
    }

    connectedCallback(): void {
        this.textObserver.observe(this, { childList: true, characterData: true, subtree: true });
        this.render();
    }

    disconnectedCallback(): void {
        this.textObserver.disconnect();
        cancelAnimationFrame(this.filterFrame);
        this.markup?.clearHighlights();
    }

    attributeChangedCallback(name: string, previous: string | null, next: string | null): void {
        if (previous === next) {
            return;
        }
        if (name === "csv" || name === "delimiter" || name === "no-header") {
            this.dirty = true;
        }
        if (this.isConnected) {
            this.render();
        }
    }

    /** The CSV the table shows: the `csv` attribute, or else the element's text. */
    get csv(): string {
        return this.getAttribute("csv") ?? this.textContent ?? "";
    }

    set csv(value: string) {
        this.setAttribute("csv", value);
    }

    /** The parsed table, for scripts. */
    get data(): Readonly<CsvTable> {
        return this.table;
    }

    private make<K extends keyof HTMLElementTagNameMap>(
        tag: K,
        className?: string,
    ): HTMLElementTagNameMap[K] {
        const element = document.createElement(tag);
        if (className) {
            element.className = className;
        }
        return element;
    }

    private render(): void {
        if (this.dirty) {
            this.dirty = false;
            this.readSource();
            if (this.sort && this.sort.column >= this.table.headers.length) {
                this.sort = null;
            }
            this.renderHead();
            this.renderErrors();
        }

        const caption = this.getAttribute("caption")?.trim() ?? "";
        for (const element of [this.captionElement, this.slotCaption]) {
            element.textContent = caption;
            element.hidden = caption === "";
        }
        this.scroller.setAttribute("aria-label", caption || "Table");
        this.toolbar.hidden = this.hasAttribute("no-filter") || this.table.headers.length === 0;
        this.renderBody();
        // Sorting and filtering move rows around; those changes aren't new content.
        this.textObserver.takeRecords();
    }

    private readSource(): void {
        this.markup?.clearHighlights();
        const source = this.hasAttribute("csv") ? null : MarkupTable.find(this);
        this.markup = source ? new MarkupTable(source, (column) => this.toggleSort(column)) : null;
        this.tableElement.hidden = this.markup !== null;
        this.slotElement.hidden = this.markup === null;
        if (this.markup) {
            const { headers, rows, numericColumns } = this.markup;
            this.table = { headers, rows, numericColumns, errors: [] };
            return;
        }
        const delimiter = this.getAttribute("delimiter") ?? undefined;
        this.table = parseCsvTable(this.csv, {
            delimiter: delimiter && delimiter.length === 1 ? delimiter : undefined,
            hasHeader: !this.hasAttribute("no-header"),
        });
    }

    private renderHead(): void {
        if (this.markup) {
            this.headRow.replaceChildren();
            this.markup.setSort(this.sort);
            return;
        }
        const cells = this.table.headers.map((label, column) => {
            const th = this.make("th");
            th.scope = "col";
            if (this.table.numericColumns[column]) {
                th.classList.add("numeric");
            }
            const button = this.make("button");
            button.type = "button";
            const text = this.make("span");
            text.textContent = label;
            const arrow = this.make("span", "arrow");
            arrow.innerHTML = ARROW_ICON;
            button.append(text, arrow);
            button.addEventListener("click", () => this.toggleSort(column));
            th.append(button);
            return th;
        });
        this.headRow.replaceChildren(...cells);
        this.renderSortState();
    }

    private toggleSort(column: number): void {
        if (this.sort?.column !== column) {
            this.sort = { column, direction: "ascending" };
        } else if (this.sort.direction === "ascending") {
            this.sort = { column, direction: "descending" };
        } else {
            this.sort = null;
        }
        this.renderSortState();
        this.renderBody();
        this.textObserver.takeRecords();
    }

    private renderSortState(): void {
        this.markup?.setSort(this.sort);
        Array.from(this.headRow.cells).forEach((th, column) => {
            const label = this.table.headers[column];
            const button = th.querySelector("button");
            if (this.sort?.column === column) {
                th.setAttribute("aria-sort", this.sort.direction);
                button?.setAttribute(
                    "aria-label",
                    `${label}, sorted ${this.sort.direction}. Click to ${
                        this.sort.direction === "ascending" ? "sort descending" : "clear sorting"
                    }.`,
                );
            } else {
                th.removeAttribute("aria-sort");
                button?.setAttribute("aria-label", `${label}. Click to sort ascending.`);
            }
        });
    }

    private scheduleFilter(): void {
        cancelAnimationFrame(this.filterFrame);
        this.filterFrame = requestAnimationFrame(() => {
            this.terms = queryTerms(this.input.value);
            this.limit = PAGE_SIZE;
            this.renderBody();
            this.textObserver.takeRecords();
        });
    }

    private renderBody(): void {
        const { headers, rows, numericColumns } = this.table;
        let visible = filterRows(rows, this.terms);
        if (this.sort) {
            visible = sortRows(visible, this.sort, numericColumns[this.sort.column] ?? false);
        }

        // A table already in the page is all there; only CSV rows are built a page at a time.
        const shown = this.markup ? visible : visible.slice(0, this.limit);
        if (this.markup) {
            this.markup.show(shown);
            this.markup.highlight(this.terms);
        }
        const fragment = document.createDocumentFragment();
        for (const row of this.markup ? [] : shown) {
            const tr = this.make("tr");
            for (let column = 0; column < headers.length; column++) {
                const td = this.make("td");
                const cell = row[column] ?? "";
                if (numericColumns[column]) {
                    td.classList.add("numeric");
                }
                if (cell.trim() === "") {
                    td.classList.add("empty-cell");
                } else {
                    this.fillCell(td, cell);
                }
                tr.append(td);
            }
            fragment.append(tr);
        }
        this.body.replaceChildren(fragment);

        const total = rows.length;
        const noun = (n: number) => (n === 1 ? "row" : "rows");
        this.count.textContent =
            this.terms.length > 0
                ? `${visible.length.toLocaleString()} of ${total.toLocaleString()} ${noun(total)}`
                : `${total.toLocaleString()} ${noun(total)}`;

        const hasColumns = headers.length > 0;
        this.scroller.hidden = !hasColumns;
        if (!hasColumns) {
            this.showNotice("This table has no data.");
        } else if (visible.length === 0 && this.terms.length > 0) {
            this.showNotice(`No rows match “${this.input.value.trim()}”.`);
        } else if (total === 0) {
            this.showNotice("This table has no rows.");
        } else {
            this.notice.hidden = true;
        }

        const remaining = visible.length - shown.length;
        this.more.hidden = remaining <= 0;
        if (remaining > 0) {
            const next = Math.min(remaining, PAGE_SIZE);
            this.moreButton.textContent = `Show ${next.toLocaleString()} more (${remaining.toLocaleString()} hidden)`;
        }
    }

    private fillCell(td: HTMLTableCellElement, cell: string): void {
        const runs = matchRuns(cell, this.terms);
        if (runs.length === 1 && !runs[0].match) {
            td.textContent = cell;
            return;
        }
        for (const run of runs) {
            if (run.match) {
                const mark = this.make("mark");
                mark.textContent = run.text;
                td.append(mark);
            } else {
                td.append(run.text);
            }
        }
    }

    private showNotice(text: string): void {
        this.notice.textContent = text;
        this.notice.hidden = false;
    }

    private renderErrors(): void {
        const errors = this.table.errors;
        this.errorList.hidden = errors.length === 0;
        this.errorList.replaceChildren(
            ...errors.slice(0, 5).map((message) => {
                const item = this.make("li");
                item.textContent = message;
                return item;
            }),
            ...(errors.length > 5
                ? [Object.assign(this.make("li"), { textContent: `…and ${errors.length - 5} more.` })]
                : []),
        );
        this.errorList.setAttribute("aria-label", "Problems reading this table's CSV");
    }
}

/** Registers `<cdrm-table>`. Safe to call more than once, and does nothing without a DOM. */
export function defineConundrumTable(tagName: string = ConundrumTable.elementName): void {
    if (typeof customElements === "undefined" || customElements.get(tagName)) {
        return;
    }
    customElements.define(tagName, ConundrumTable);
}

declare global {
    interface HTMLElementTagNameMap {
        "cdrm-table": ConundrumTable;
    }
}
