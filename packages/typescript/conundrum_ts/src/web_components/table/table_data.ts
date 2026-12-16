/**
 * The data behind `<cdrm-table>`: CSV parsing (PapaParse), column typing, sorting and filtering.
 * Kept free of the DOM so it can be tested on its own.
 */
import Papa from "papaparse";

export interface CsvTable {
    /** One label per column. Generated (`Column 1`, …) when the CSV has no header row. */
    headers: string[];
    /** Every row padded to `headers.length` cells. */
    rows: string[][];
    /** Whether every non-empty cell in each column is a number. */
    numericColumns: boolean[];
    /** Problems PapaParse reported, as readable messages. The rows it could read are kept. */
    errors: string[];
}

export interface ParseCsvOptions {
    /** A one-character delimiter. Detected from the content when omitted. */
    delimiter?: string;
    /** The most rows to read, not counting the header. Every row when omitted. */
    rows?: number;
    /** Whether the first row is a header row. Defaults to true. */
    hasHeader?: boolean;
}

export type SortDirection = "ascending" | "descending";

export interface SortState {
    column: number;
    direction: SortDirection;
}

/** `1,234.5`-style thousands separators, which a quoted CSV cell can hold. */
const THOUSANDS = /^[-+]?\d{1,3}(,\d{3})+(\.\d+)?$/;
const NUMBER = /^[-+]?(\d+(\.\d*)?|\.\d+)(e[-+]?\d+)?$/i;

/** The cell as a number (`12`, `-3.5`, `1e6`, `1,234`, `45%`), or null if it isn't one. */
export function cellNumber(cell: string): number | null {
    let text = cell.trim();
    if (text === "") {
        return null;
    }
    const percent = text.endsWith("%");
    if (percent) {
        text = text.slice(0, -1).trim();
    }
    if (THOUSANDS.test(text)) {
        text = text.replace(/,/g, "");
    }
    if (!NUMBER.test(text)) {
        return null;
    }
    const value = Number(text);
    return Number.isFinite(value) ? value : null;
}

/** Which columns hold only numbers (ignoring empty cells), and at least one. */
export function numericColumnsOf(rows: string[][], width: number): boolean[] {
    return Array.from({ length: width }, (_, column) => {
        let sawNumber = false;
        for (const row of rows) {
            const cell = row[column] ?? "";
            if (cell.trim() === "") {
                continue;
            }
            if (cellNumber(cell) === null) {
                return false;
            }
            sawNumber = true;
        }
        return sawNumber;
    });
}

export function parseCsvTable(text: string, options: ParseCsvOptions = {}): CsvTable {
    const result = Papa.parse<string[]>(text, {
        delimiter: options.delimiter ?? "",
        skipEmptyLines: "greedy",
        preview: previewOf(options),
    });
    return toCsvTable(result.data, result.errors, options.hasHeader ?? true);
}

/** PapaParse's `preview`: rows to read including the header, or 0 for every row. */
function previewOf(options: ParseCsvOptions): number {
    if (!options.rows || options.rows < 1) {
        return 0;
    }
    return Math.floor(options.rows) + ((options.hasHeader ?? true) ? 1 : 0);
}

/**
 * Reads the first rows of the CSV at `src`. PapaParse downloads it in 64 KB byte ranges and stops
 * once it has `rows` rows, so a large dataset is never read past its top.
 */
export function loadCsvTable(src: string, options: ParseCsvOptions = {}): Promise<CsvTable> {
    return new Promise((resolve) => {
        Papa.parse<string[]>(src, {
            download: true,
            chunkSize: 64 * 1024,
            delimiter: options.delimiter ?? "",
            skipEmptyLines: "greedy",
            preview: previewOf(options),
            complete: (result) => resolve(toCsvTable(result.data, result.errors, options.hasHeader ?? true)),
            error: () =>
                resolve({ headers: [], rows: [], numericColumns: [], errors: ["Couldn't load the dataset."] }),
        });
    });
}

/** How many rows the dataset at `src` has, from its `X-Dataset-Rows` header; null when unknown. */
export async function datasetRowCount(src: string): Promise<number | null> {
    try {
        const response = await fetch(src, { method: "HEAD" });
        const header = response.headers.get("X-Dataset-Rows");
        const count = header === null ? NaN : Number(header);
        return Number.isInteger(count) && count >= 0 ? count : null;
    } catch {
        return null;
    }
}

function toCsvTable(data: unknown[], parseErrors: Papa.ParseError[], hasHeader: boolean): CsvTable {
    const parsed = data.filter((row): row is string[] => Array.isArray(row));
    const width = parsed.reduce((max, row) => Math.max(max, row.length), 0);
    const padded = parsed.map((row) =>
        row.length === width ? row : [...row, ...Array<string>(width - row.length).fill("")],
    );

    const headerRow = hasHeader ? padded.shift() : undefined;
    const headers = Array.from({ length: width }, (_, i) => {
        const label = headerRow?.[i]?.trim();
        return label ? label : `Column ${i + 1}`;
    });

    const numericColumns = numericColumnsOf(padded, width);

    const errors = parseErrors
        // A single-column CSV has no delimiter to detect; that's not a problem.
        .filter((error) => error.code !== "UndetectableDelimiter")
        .map((error) =>
            typeof error.row === "number" ? `Row ${error.row + 1}: ${error.message}` : error.message,
        );

    return { headers, rows: padded, numericColumns, errors };
}

const collator = new Intl.Collator(undefined, { numeric: true, sensitivity: "base" });

/**
 * The rows sorted by one column. Stable, so equal cells keep their order, and empty cells always
 * go last whichever the direction.
 */
export function sortRows(rows: string[][], sort: SortState, numeric: boolean): string[][] {
    const sign = sort.direction === "ascending" ? 1 : -1;
    return rows
        .map((row, index) => ({ row, index }))
        .sort((a, b) => {
            const left = a.row[sort.column] ?? "";
            const right = b.row[sort.column] ?? "";
            const leftEmpty = left.trim() === "";
            const rightEmpty = right.trim() === "";
            if (leftEmpty || rightEmpty) {
                return leftEmpty === rightEmpty ? a.index - b.index : leftEmpty ? 1 : -1;
            }
            let order = 0;
            if (numeric) {
                order = (cellNumber(left) ?? 0) - (cellNumber(right) ?? 0);
            } else {
                order = collator.compare(left, right);
            }
            return order !== 0 ? order * sign : a.index - b.index;
        })
        .map(({ row }) => row);
}

/** The words of a filter query, lowercased. */
export function queryTerms(query: string): string[] {
    return query.toLowerCase().split(/\s+/).filter(Boolean);
}

/** The rows containing every term, each in any cell, ignoring case. */
export function filterRows(rows: string[][], terms: string[]): string[][] {
    if (terms.length === 0) {
        return rows;
    }
    return rows.filter((row) => {
        const text = row.join("\u0000").toLowerCase();
        return terms.every((term) => text.includes(term));
    });
}

/** The `[start, end)` of every occurrence of every term in `text`, ignoring case. */
export function findMatches(text: string, terms: string[]): [number, number][] {
    const lower = text.toLowerCase();
    const matches: [number, number][] = [];
    for (const term of terms) {
        let from = lower.indexOf(term);
        while (from !== -1) {
            matches.push([from, from + term.length]);
            from = lower.indexOf(term, from + term.length);
        }
    }
    return matches;
}

/**
 * `text` split into runs, marking the runs that match a term (ignoring case), for highlighting
 * filter matches.
 */
export function matchRuns(text: string, terms: string[]): { text: string; match: boolean }[] {
    if (terms.length === 0 || text === "") {
        return [{ text, match: false }];
    }
    const marked = new Array<boolean>(text.length).fill(false);
    for (const [start, end] of findMatches(text, terms)) {
        marked.fill(true, start, end);
    }
    const runs: { text: string; match: boolean }[] = [];
    let start = 0;
    for (let i = 1; i <= text.length; i++) {
        if (i === text.length || marked[i] !== marked[start]) {
            runs.push({ text: text.slice(start, i), match: marked[start] });
            start = i;
        }
    }
    return runs;
}
