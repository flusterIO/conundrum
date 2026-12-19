/**
 * `<cdrm-table>`: a data table, from a `<table>` inside it or from CSV.
 *
 * ```html
 * <cdrm-table><table><thead>…</thead><tbody>…</tbody></table></cdrm-table>
 * ```
 *
 * A `<table>` child (what Markdown tables compile to) keeps its cells as written; see
 * `markup_table.ts`. Otherwise the table is built from CSV:
 *
 * ```html
 * <cdrm-table caption="Trials" csv="trial,speed (m/s)&#10;1,3.2&#10;2,4.1"></cdrm-table>
 * ```
 *
 * Attributes (`delimiter`, `no-header` and `columns` apply to CSV only):
 * - `csv`: the CSV text. Without it, the element's own text content is read instead, so
 *   `<cdrm-table>trial,speed …</cdrm-table>` works too.
 * - `src`: a URL to read the CSV from. With `rows`, only the top of it is downloaded, and a link
 *   under the table opens the rest.
 * - `rows`: the most rows to read.
 * - `delimiter`: a one-character delimiter. Detected from the content when omitted.
 * - `no-header`: the first row is data, not column names.
 * - `caption`: a title above the table, also its accessible name.
 * - `no-filter`: only the table, without the filter box and the Columns menu above it.
 * - `columns`: names of the only columns to show, in that order, written like `hide`. The table
 *   doesn't have the others: they aren't in the Columns menu, and the filter ignores them.
 * - `hide`: names of columns hidden at first, as a JSON list or separated by commas. They can be
 *   shown from the Columns menu, so it stays even with `no-filter`.
 * - `page-size`: rows on each page. 20 when omitted.
 *
 * Click a column heading to sort by it: ascending, then descending, then back to the original
 * order. Columns whose cells are all numbers sort numerically and are right-aligned. Typing in
 * the filter box keeps the rows containing every word and highlights the matches. The Columns
 * menu hides and shows columns. Printing shows the rows of every page.
 *
 * The CSS custom property `--cdrm-table-max-height` (default `none`) sets how tall the table gets
 * before its rows scroll under the headings.
 */
import { MarkupTable } from "./markup_table";
import { TABLE_CSS } from "./table_styles";
import {
    type CsvTable,
    type SortState,
    columnNames,
    columnsNamed,
    datasetRowCount,
    loadCsvTable,
    filterRows,
    matchRuns,
    parseCsvTable,
    pickColumns,
    queryTerms,
    rowSummary,
    sortRows,
} from "./table_data";

/** Rows on a page, unless `page-size` says otherwise. */
const PAGE_SIZE = 20;
/** The most CSV rows printed, so printing a huge table can't hang the page. */
const PRINT_LIMIT = 250;
/** Cells up to this long aren't wrapped. */
const SHORT_CELL = 16;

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

function make<K extends keyof HTMLElementTagNameMap>(tag: K, className?: string): HTMLElementTagNameMap[K] {
    const element = document.createElement(tag);
    if (className) {
        element.className = className;
    }
    return element;
}

function makeButton(className: string, label: string, onClick: (event: MouseEvent) => void): HTMLButtonElement {
    const button = make("button", className);
    button.type = "button";
    button.textContent = label;
    button.addEventListener("click", onClick);
    return button;
}

/** The attribute as a whole number of at least 1, or undefined. */
function countAttribute(element: Element, name: string): number | undefined {
    const value = Number(element.getAttribute(name));
    return Number.isInteger(value) && value >= 1 ? value : undefined;
}

/**
 * The color painted behind an element. Read from the page rather than from `--background`, which
 * needn't be what's behind this table: it may be in a card or on a slide.
 */
function paintedBehind(element: Element): string {
    let node: Node | null = element;
    while (node) {
        if (node instanceof Element) {
            const color = getComputedStyle(node).backgroundColor;
            if (color !== "transparent" && !/(,|\/) ?0\)$/.test(color)) {
                return color;
            }
        }
        node =
            (node instanceof Element && node.assignedSlot) ||
            (node instanceof ShadowRoot ? node.host : node.parentNode);
    }
    return "var(--_popover)";
}

const EMPTY_TABLE: CsvTable = { headers: [], rows: [], numericColumns: [], errors: [] };

export class ConundrumTable extends ElementBase {
    static readonly elementName = "cdrm-table";
    static readonly observedAttributes = [
        "csv",
        "src",
        "rows",
        "delimiter",
        "no-header",
        "caption",
        "no-filter",
        "columns",
        "hide",
        "page-size",
    ];

    private table: CsvTable = EMPTY_TABLE;
    /** The rows that match the filter, sorted: what the pages are cut from. */
    private matching: string[][] = [];
    private sort: SortState | null = null;
    private terms: string[] = [];
    private readonly hiddenColumns = new Set<number>();
    /** The page shown, from 0. */
    private page = 0;
    private printing = false;
    private scrolled = false;
    /** Where the Columns button was when its menu opened. */
    private menuAnchor = 0;
    private filterFrame = 0;
    private dirty = true;
    /** Set while a `src` dataset is loading; bumped per load so a stale one is ignored. */
    private loading = false;
    private loadToken = 0;
    /** How many rows a `src` dataset has in all, when the host says. */
    private totalRows: number | null = null;
    /** Set while the table comes from a `<table>` child rather than CSV. */
    private markup: MarkupTable | null = null;

    private readonly root: ShadowRoot;
    private readonly titleElement: HTMLDivElement;
    private readonly toolbar: HTMLDivElement;
    private readonly input: HTMLInputElement;
    private readonly columnsButton: HTMLButtonElement;
    private readonly menu: HTMLDivElement;
    private readonly scroller: HTMLDivElement;
    private readonly tableElement: HTMLTableElement;
    private readonly captionElement: HTMLTableCaptionElement;
    private readonly headRow: HTMLTableRowElement;
    private readonly body: HTMLTableSectionElement;
    private readonly slotElement: HTMLSlotElement;
    private readonly notice: HTMLDivElement;
    private readonly errorList: HTMLUListElement;
    private readonly count: HTMLSpanElement;
    private readonly openFull: HTMLAnchorElement;
    private readonly pageLabel: HTMLSpanElement;
    private readonly previousButton: HTMLButtonElement;
    private readonly nextButton: HTMLButtonElement;
    private readonly contentObserver: MutationObserver;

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

        // The caption is shown as a title; the `<caption>` itself stays for assistive technology
        // but is visually hidden.
        this.titleElement = make("div", "title");
        this.titleElement.setAttribute("aria-hidden", "true");

        this.input = make("input");
        this.input.type = "search";
        this.input.placeholder = "Filter rows…";
        this.input.autocomplete = "off";
        this.input.spellcheck = false;
        this.input.setAttribute("aria-label", "Filter rows");
        this.input.addEventListener("input", () => this.scheduleFilter());

        this.menu = make("div", "menu");
        this.columnsButton = makeButton("button", "Columns", (event) => this.openMenu(event));
        this.columnsButton.append(make("span", "chevron"));
        this.columnsButton.setAttribute("aria-haspopup", "menu");
        this.columnsButton.setAttribute("aria-expanded", "false");
        this.setUpMenu();

        // Parts, for a page to restyle these: a presentation's slides hide the first two.
        this.toolbar = make("div", "toolbar");
        this.toolbar.setAttribute("part", "toolbar");
        this.toolbar.append(this.input, this.columnsButton);

        this.scroller = make("div", "scroll");
        this.scroller.tabIndex = 0;
        this.scroller.setAttribute("role", "region");
        this.scroller.addEventListener(
            "scroll",
            () => {
                // The headings only need a background while rows pass under them.
                const scrolled = this.scroller.scrollTop > 0;
                if (scrolled !== this.scrolled) {
                    this.scrolled = scrolled;
                    this.scroller.style.setProperty(
                        "--_head-bg",
                        scrolled ? paintedBehind(this) : "transparent",
                    );
                }
            },
            { passive: true },
        );
        this.tableElement = make("table");
        this.captionElement = make("caption", "visually-hidden");
        const head = make("thead");
        this.headRow = make("tr");
        head.append(this.headRow);
        this.body = make("tbody");
        this.tableElement.append(this.captionElement, head, this.body);
        this.slotElement = make("slot");
        this.scroller.append(this.tableElement, this.slotElement);
        this.notice = make("div", "notice");
        const frame = make("div", "frame");
        frame.setAttribute("part", "frame");
        frame.append(this.scroller, this.notice);

        this.errorList = make("ul", "errors");
        this.errorList.setAttribute("aria-label", "Problems reading this table's CSV");

        this.count = make("span", "count");
        this.count.setAttribute("part", "count");
        this.count.setAttribute("aria-live", "polite");
        // A plain link: the host opens the whole dataset when it's followed.
        this.openFull = make("a", "button small");
        this.openFull.textContent = "Open full table";
        this.pageLabel = make("span", "page");
        this.pageLabel.setAttribute("aria-live", "polite");
        this.previousButton = makeButton("button small", "Previous", () => this.turnPage(-1));
        this.nextButton = makeButton("button small", "Next", () => this.turnPage(1));
        const actions = make("div", "actions");
        actions.append(this.openFull, this.pageLabel, this.previousButton, this.nextButton);
        const footer = make("div", "footer");
        footer.setAttribute("part", "footer");
        footer.append(this.count, actions);

        const root = make("div", "root");
        root.append(this.titleElement, this.toolbar, this.menu, frame, this.errorList, footer);
        this.root.append(root);

        // Without a `csv` attribute the table is read from the element's children, which may
        // arrive (or be filled in by a script) later.
        this.contentObserver = new MutationObserver(() => {
            if (!this.hasAttribute("csv") && !this.hasAttribute("src")) {
                this.dirty = true;
                this.render();
            }
        });
    }

    connectedCallback(): void {
        this.contentObserver.observe(this, { childList: true, characterData: true, subtree: true });
        window.addEventListener("beforeprint", this.onBeforePrint);
        window.addEventListener("afterprint", this.onAfterPrint);
        this.render();
    }

    disconnectedCallback(): void {
        this.contentObserver.disconnect();
        window.removeEventListener("beforeprint", this.onBeforePrint);
        window.removeEventListener("afterprint", this.onAfterPrint);
        window.removeEventListener("scroll", this.onPageScroll, true);
        cancelAnimationFrame(this.filterFrame);
        this.markup?.clearHighlights();
    }

    attributeChangedCallback(name: string, previous: string | null, next: string | null): void {
        if (previous === next) {
            return;
        }
        if (["csv", "src", "rows", "delimiter", "no-header", "columns"].includes(name)) {
            this.dirty = true;
        }
        if (this.isConnected) {
            if (name === "hide") {
                this.resetHiddenColumns();
                this.showHiddenColumns();
            }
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

    // Reading the table ------------------------------------------------------------------------

    private render(): void {
        if (this.dirty) {
            this.dirty = false;
            this.readSource();
        }
        const caption = this.getAttribute("caption")?.trim() ?? "";
        this.captionElement.textContent = caption;
        this.captionElement.hidden = caption === "";
        this.titleElement.textContent = caption;
        this.titleElement.hidden = caption === "";
        this.scroller.setAttribute("aria-label", caption || "Table");

        this.input.hidden = !this.hasControls();
        // A Markdown table written without headings has no columns to name.
        this.columnsButton.hidden =
            // Without its button there'd be no way to see a column hidden by `hide`.
            (!this.hasControls() && columnNames(this.getAttribute("hide")).length === 0) ||
            this.table.headers.length < 2 || this.markup?.headless === true || !("popover" in this.menu);
        this.toolbar.hidden = this.input.hidden && this.columnsButton.hidden;
        this.arrangeRows();
    }

    /** Whether the filter box and the row count are shown. */
    private hasControls(): boolean {
        return !this.hasAttribute("no-filter") && this.table.headers.length > 0;
    }

    private readSource(): void {
        this.markup?.clearHighlights();
        this.markup = null;
        this.loading = false;
        this.totalRows = null;
        const token = ++this.loadToken;

        const delimiter = this.getAttribute("delimiter") ?? undefined;
        const options = {
            delimiter: delimiter?.length === 1 ? delimiter : undefined,
            hasHeader: !this.hasAttribute("no-header"),
            rows: countAttribute(this, "rows"),
        };
        const src = this.getAttribute("src");
        if (src) {
            this.loading = true;
            this.setTable(EMPTY_TABLE);
            void Promise.all([loadCsvTable(src, options), datasetRowCount(src)]).then(([table, total]) => {
                if (token !== this.loadToken) {
                    return;
                }
                this.loading = false;
                this.totalRows = total;
                this.setTable(this.pickColumns(table));
                this.render();
            });
            return;
        }

        const source = this.hasAttribute("csv") ? null : MarkupTable.find(this);
        if (source) {
            this.markup = new MarkupTable(source, (column) => this.toggleSort(column));
            const { headers, rows, numericColumns } = this.markup;
            this.setTable({ headers, rows, numericColumns, errors: [] });
        } else {
            this.setTable(this.pickColumns(parseCsvTable(this.csv, options)));
        }
    }

    /** Only the columns `columns` names, when it's set. */
    private pickColumns(table: CsvTable): CsvTable {
        return pickColumns(table, columnNames(this.getAttribute("columns")));
    }

    /** Shows a newly read table. The sort and hidden columns stay if its columns are the same. */
    private setTable(table: CsvTable): void {
        const sameColumns = table.headers.join("\u0000") === this.table.headers.join("\u0000");
        this.table = table;
        // While a dataset is being read again there are no columns to compare yet.
        if (!sameColumns && !this.loading) {
            this.sort = null;
            this.resetHiddenColumns();
        }
        this.tableElement.hidden = this.markup !== null;
        this.slotElement.hidden = this.markup === null;
        this.renderHead();
        this.renderMenu();
        this.renderErrors();
    }

    // Choosing rows ----------------------------------------------------------------------------

    /** Filters and sorts. Turning a page doesn't need to do either again. */
    private arrangeRows(): void {
        const { rows, numericColumns } = this.table;
        this.matching = filterRows(rows, this.terms, this.hiddenColumns);
        if (this.sort) {
            this.matching = sortRows(this.matching, this.sort, numericColumns[this.sort.column] ?? false);
        }
        this.renderRows();
    }

    private toggleSort(column: number): void {
        if (this.sort?.column !== column) {
            this.sort = { column, direction: "ascending" };
        } else if (this.sort.direction === "ascending") {
            this.sort = { column, direction: "descending" };
        } else {
            this.sort = null;
        }
        this.renderSort();
        this.toFirstPage();
        this.arrangeRows();
    }

    private scheduleFilter(): void {
        cancelAnimationFrame(this.filterFrame);
        this.filterFrame = requestAnimationFrame(() => {
            this.terms = queryTerms(this.input.value);
            this.toFirstPage();
            this.arrangeRows();
        });
    }

    private toFirstPage(): void {
        this.page = 0;
        this.scroller.scrollTop = 0;
    }

    private turnPage(by: number): void {
        const used = by > 0 ? this.nextButton : this.previousButton;
        const hadFocus = this.root.activeElement === used;
        this.page += by;
        this.scroller.scrollTop = 0;
        this.renderRows();
        // The last page disables the button just used, which would drop the keyboard's place.
        if (hadFocus && used.disabled) {
            (by > 0 ? this.previousButton : this.nextButton).focus();
        }
    }

    private readonly onBeforePrint = (): void => {
        this.printing = true;
        this.renderRows();
    };

    private readonly onAfterPrint = (): void => {
        this.printing = false;
        this.renderRows();
    };

    // Drawing ----------------------------------------------------------------------------------

    private renderHead(): void {
        const cells = (this.markup ? [] : this.table.headers).map((label, column) => {
            const th = make("th");
            th.scope = "col";
            th.hidden = this.hiddenColumns.has(column);
            th.classList.toggle("numeric", this.table.numericColumns[column] ?? false);
            const button = makeButton("", "", () => this.toggleSort(column));
            const text = make("span");
            text.textContent = label;
            button.append(text, make("span", "sort"));
            th.append(button);
            return th;
        });
        this.headRow.replaceChildren(...cells);
        this.markup?.setHiddenColumns(this.hiddenColumns);
        this.renderSort();
    }

    private renderSort(): void {
        this.markup?.setSort(this.sort);
        Array.from(this.headRow.cells).forEach((th, column) => {
            const label = this.table.headers[column];
            const direction = this.sort?.column === column ? this.sort.direction : null;
            if (direction) {
                th.setAttribute("aria-sort", direction);
            } else {
                th.removeAttribute("aria-sort");
            }
            th.querySelector("button")?.setAttribute(
                "aria-label",
                direction
                    ? `${label}, sorted ${direction}. Click to ${
                          direction === "ascending" ? "sort descending" : "clear sorting"
                      }.`
                    : `${label}. Click to sort ascending.`,
            );
        });
    }

    private renderRows(): void {
        const size = countAttribute(this, "page-size") ?? PAGE_SIZE;
        const pages = Math.max(1, Math.ceil(this.matching.length / size));
        this.page = Math.min(Math.max(this.page, 0), pages - 1);
        const start = this.page * size;
        let shown = this.matching.slice(start, start + size);
        if (this.printing) {
            // A Markdown table's rows are all in the page already.
            shown = this.markup ? this.matching : this.matching.slice(0, Math.max(PRINT_LIMIT, size));
        }

        if (this.markup) {
            this.markup.show(shown);
            this.markup.highlight(this.terms);
        } else {
            this.body.replaceChildren(...shown.map((row) => this.rowElement(row)));
        }
        this.renderFooter(pages, shown.length);
        this.renderNotice();
        // Sorting, filtering and paging move rows around; those changes aren't new content.
        this.contentObserver.takeRecords();
    }

    private rowElement(row: string[]): HTMLTableRowElement {
        const tr = make("tr");
        for (let column = 0; column < this.table.headers.length; column++) {
            if (this.hiddenColumns.has(column)) {
                continue;
            }
            const td = make("td");
            const cell = row[column] ?? "";
            if (this.table.numericColumns[column]) {
                td.classList.add("numeric");
            } else if (cell.length <= SHORT_CELL) {
                td.classList.add("short");
            }
            if (cell.trim() === "") {
                td.classList.add("empty-cell");
            } else {
                td.append(
                    ...matchRuns(cell, this.terms).map((run) => {
                        if (!run.match) {
                            return run.text;
                        }
                        const mark = make("mark");
                        mark.textContent = run.text;
                        return mark;
                    }),
                );
            }
            tr.append(td);
        }
        return tr;
    }

    private renderFooter(pages: number, shown: number): void {
        const loaded = this.table.rows.length;
        const src = this.getAttribute("src");
        const limit = countAttribute(this, "rows");
        const cutShort = this.printing && shown < this.matching.length;
        const partial =
            cutShort ||
            (src !== null &&
                (this.totalRows !== null ? this.totalRows > loaded : limit !== undefined && loaded >= limit));

        this.count.hidden = loaded === 0 || (!this.hasControls() && !partial);
        this.count.classList.toggle("partial", partial);
        this.count.textContent = cutShort
            ? rowSummary({ loaded: shown, matching: null, total: this.matching.length, partial: true })
            : rowSummary({
                  loaded,
                  matching: this.terms.length > 0 ? this.matching.length : null,
                  total: this.totalRows,
                  partial,
              });

        this.openFull.hidden = !src || this.loading;
        if (src) {
            this.openFull.href = src;
        }
        for (const element of [this.pageLabel, this.previousButton, this.nextButton]) {
            element.hidden = pages === 1;
        }
        this.pageLabel.textContent = `Page ${(this.page + 1).toLocaleString()} of ${pages.toLocaleString()}`;
        this.previousButton.disabled = this.page === 0;
        this.nextButton.disabled = this.page === pages - 1;
    }

    private renderNotice(): void {
        const { headers, rows } = this.table;
        this.scroller.hidden = headers.length === 0;
        let text = "";
        if (this.loading) {
            text = "Loading…";
        } else if (headers.length === 0) {
            text = "This table has no data.";
        } else if (rows.length === 0) {
            text = "This table has no rows.";
        } else if (this.matching.length === 0) {
            text = "No matching rows.";
        }
        this.notice.textContent = text;
        this.notice.hidden = text === "";
    }

    private renderErrors(): void {
        const errors = this.table.errors;
        const messages = errors.slice(0, 5);
        if (errors.length > 5) {
            messages.push(`…and ${errors.length - 5} more.`);
        }
        this.errorList.hidden = errors.length === 0;
        this.errorList.replaceChildren(
            ...messages.map((message) => Object.assign(make("li"), { textContent: message })),
        );
    }

    // The Columns menu -------------------------------------------------------------------------

    /**
     * A native popover: it opens above everything on the page and closes on Escape or a click
     * elsewhere.
     */
    private setUpMenu(): void {
        const { menu, columnsButton } = this;
        menu.setAttribute("popover", "auto");
        menu.setAttribute("role", "menu");
        menu.setAttribute("aria-label", "Columns");
        // Makes the button the menu's own: pressing it while the menu is open closes it, rather
        // than closing it as a click elsewhere and opening it again.
        if ("popoverTargetElement" in columnsButton) {
            columnsButton.popoverTargetElement = menu;
            columnsButton.popoverTargetAction = "hide";
        }
        // The browser hands focus back to the element itself, not to a button in its shadow root.
        menu.addEventListener("beforetoggle", (event) => {
            if ((event as ToggleEvent).newState === "closed" && menu.contains(this.root.activeElement)) {
                columnsButton.focus({ preventScroll: true });
            }
        });
        menu.addEventListener("toggle", (event) => {
            const open = (event as ToggleEvent).newState === "open";
            columnsButton.setAttribute("aria-expanded", String(open));
            if (open) {
                window.addEventListener("scroll", this.onPageScroll, true);
            } else {
                window.removeEventListener("scroll", this.onPageScroll, true);
            }
        });
        menu.addEventListener("keydown", (event) => {
            const items = Array.from(menu.querySelectorAll("button"));
            const index = items.indexOf(this.root.activeElement as HTMLButtonElement);
            const target = {
                ArrowDown: (index + 1) % items.length,
                ArrowUp: (index - 1 + items.length) % items.length,
                Home: 0,
                End: items.length - 1,
            }[event.key];
            if (target !== undefined) {
                event.preventDefault();
                items[target].focus();
            } else if (event.key === "Tab") {
                menu.hidePopover();
            }
        });
    }

    /** The menu is placed once, when it opens, so it closes once its button moves from under it. */
    private readonly onPageScroll = (): void => {
        if (Math.abs(this.columnsButton.getBoundingClientRect().bottom - this.menuAnchor) > 4) {
            this.menu.hidePopover();
        }
    };

    private openMenu(event: MouseEvent): void {
        if (this.menu.matches(":popover-open")) {
            return;
        }
        // Or the click would go on to close the menu it's opening.
        event.preventDefault();
        this.menu.showPopover();
        const button = this.columnsButton.getBoundingClientRect();
        const menu = this.menu.getBoundingClientRect();
        const gap = 4;
        const margin = 8;
        this.menuAnchor = button.bottom;
        const below = button.bottom + gap;
        const fitsBelow = below + menu.height <= window.innerHeight - margin;
        const above = button.top - gap - menu.height;
        const top = fitsBelow ? below : above >= margin ? above : window.innerHeight - margin - menu.height;
        this.menu.style.top = `${Math.max(margin, top)}px`;
        this.menu.style.left = `${Math.max(margin, button.right - menu.width)}px`;
        this.menu.querySelector("button")?.focus();
    }

    private renderMenu(): void {
        this.menu.replaceChildren(
            ...this.table.headers.map((label, column) => {
                const item = makeButton("", label, () => this.toggleColumn(column));
                item.setAttribute("role", "menuitemcheckbox");
                return item;
            }),
        );
        this.renderMenuState();
    }

    private renderMenuState(): void {
        const items = Array.from(this.menu.children);
        const onlyOneLeft = items.length - this.hiddenColumns.size === 1;
        items.forEach((item, column) => {
            const visible = !this.hiddenColumns.has(column);
            item.setAttribute("aria-checked", String(visible));
            item.setAttribute("aria-disabled", String(visible && onlyOneLeft));
        });
    }

    private toggleColumn(column: number): void {
        if (this.hiddenColumns.has(column)) {
            this.hiddenColumns.delete(column);
        } else if (this.table.headers.length - this.hiddenColumns.size > 1) {
            this.hiddenColumns.add(column);
        } else {
            return;
        }
        this.showHiddenColumns();
        this.arrangeRows();
    }

    /** Back to the columns `hide` names. */
    private resetHiddenColumns(): void {
        this.hiddenColumns.clear();
        for (const column of columnsNamed(columnNames(this.getAttribute("hide")), this.table.headers)) {
            this.hiddenColumns.add(column);
        }
    }

    private showHiddenColumns(): void {
        Array.from(this.headRow.cells).forEach((th, i) => {
            th.hidden = this.hiddenColumns.has(i);
        });
        this.markup?.setHiddenColumns(this.hiddenColumns);
        this.renderMenuState();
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
