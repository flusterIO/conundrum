// @vitest-environment node
import Papa from "papaparse";
import { afterEach, describe, expect, it, vi } from "vitest";
import {
    cellNumber,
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

describe("parseCsvTable", () => {
    it("reads headers, rows and numeric columns", () => {
        const table = parseCsvTable("name,speed\nalpha,3.5\nbeta,12\n");
        expect(table.headers).toEqual(["name", "speed"]);
        expect(table.rows).toEqual([
            ["alpha", "3.5"],
            ["beta", "12"],
        ]);
        expect(table.numericColumns).toEqual([false, true]);
        expect(table.errors).toEqual([]);
    });

    it("keeps quoted delimiters, quotes and line breaks inside cells", () => {
        const table = parseCsvTable('quote,who\n"Hello, ""world""",x\n"two\nlines",y');
        expect(table.rows).toEqual([
            ['Hello, "world"', "x"],
            ["two\nlines", "y"],
        ]);
    });

    it("detects other delimiters, or uses the one given", () => {
        expect(parseCsvTable("a;b\n1;2").headers).toEqual(["a", "b"]);
        expect(parseCsvTable("a\tb\n1\t2").headers).toEqual(["a", "b"]);
        expect(parseCsvTable("a|b\n1|2", { delimiter: "|" }).rows).toEqual([["1", "2"]]);
    });

    it("names columns when there's no header row", () => {
        const table = parseCsvTable("1,2\n3,4", { hasHeader: false });
        expect(table.headers).toEqual(["Column 1", "Column 2"]);
        expect(table.rows).toHaveLength(2);
    });

    it("fills blank headers and pads short rows", () => {
        const table = parseCsvTable("a,,c\n1\n1,2,3");
        expect(table.headers).toEqual(["a", "Column 2", "c"]);
        expect(table.rows[0]).toEqual(["1", "", ""]);
    });

    it("skips blank lines and handles a single column", () => {
        const table = parseCsvTable("only\n\none\n  \ntwo\n");
        expect(table.headers).toEqual(["only"]);
        expect(table.rows).toEqual([["one"], ["two"]]);
        expect(table.errors).toEqual([]);
    });

    it("handles empty input", () => {
        expect(parseCsvTable("")).toMatchObject({ headers: [], rows: [] });
    });

    it("reports malformed rows but keeps what it read", () => {
        const table = parseCsvTable('a,b\n"unclosed,1\n2,3');
        expect(table.errors.length).toBeGreaterThan(0);
        expect(table.headers).toEqual(["a", "b"]);
    });

    it("treats a column with empty cells as numeric, but not one with text", () => {
        expect(parseCsvTable("n\n1\n\n3").numericColumns).toEqual([true]);
        expect(parseCsvTable("n,m\n1,x\n,").numericColumns).toEqual([true, false]);
        expect(parseCsvTable("n\n\n").numericColumns).toEqual([false]);
    });
});

describe("cellNumber", () => {
    it.each([
        ["42", 42],
        ["-3.5", -3.5],
        [" .5 ", 0.5],
        ["1e3", 1000],
        ["1,234.5", 1234.5],
        ["45%", 45],
    ])("reads %j", (cell, value) => {
        expect(cellNumber(cell)).toBe(value);
    });

    it.each(["", "abc", "1.2.3", "12abc", "1,23", "NaN", "Infinity"])("rejects %j", (cell) => {
        expect(cellNumber(cell)).toBeNull();
    });
});

describe("sortRows", () => {
    const rows = [["b", "10"], ["a", "9"], ["", "100"], ["C", ""], ["a", "1"]];

    it("sorts numbers numerically", () => {
        const sorted = sortRows(rows, { column: 1, direction: "ascending" }, true);
        expect(sorted.map((r) => r[1])).toEqual(["1", "9", "10", "100", ""]);
    });

    it("sorts text naturally, ignoring case, and keeps ties in order", () => {
        const sorted = sortRows(rows, { column: 0, direction: "ascending" }, false);
        expect(sorted.map((r) => r.join(":"))).toEqual(["a:9", "a:1", "b:10", "C:", ":100"]);
        const natural = sortRows([["item 10"], ["item 2"]], { column: 0, direction: "ascending" }, false);
        expect(natural.map((r) => r[0])).toEqual(["item 2", "item 10"]);
    });

    it("keeps empty cells last when descending", () => {
        const sorted = sortRows(rows, { column: 1, direction: "descending" }, true);
        expect(sorted.map((r) => r[1])).toEqual(["100", "10", "9", "1", ""]);
    });

    it("doesn't change the rows it was given", () => {
        const copy = rows.map((r) => [...r]);
        sortRows(rows, { column: 0, direction: "descending" }, false);
        expect(rows).toEqual(copy);
    });
});

describe("filtering", () => {
    const rows = [["Apple", "red"], ["Banana", "yellow"], ["Cherry", "red"]];

    it("keeps rows containing every word, in any cell, ignoring case", () => {
        expect(filterRows(rows, queryTerms("RED"))).toHaveLength(2);
        expect(filterRows(rows, queryTerms("red app"))).toEqual([["Apple", "red"]]);
        expect(filterRows(rows, queryTerms("   "))).toBe(rows);
        expect(filterRows(rows, queryTerms("purple"))).toEqual([]);
    });

    it("leaves hidden columns out of the search", () => {
        expect(filterRows(rows, queryTerms("red"), new Set([1]))).toEqual([]);
        expect(filterRows(rows, queryTerms("apple"), new Set([1]))).toEqual([["Apple", "red"]]);
    });

    it("marks matching runs for highlighting", () => {
        expect(matchRuns("Banana", ["an"])).toEqual([
            { text: "B", match: false },
            { text: "anan", match: true },
            { text: "a", match: false },
        ]);
        expect(matchRuns("Red", [])).toEqual([{ text: "Red", match: false }]);
    });
});

describe("dataset tables", () => {
    afterEach(() => {
        vi.restoreAllMocks();
        vi.unstubAllGlobals();
    });

    const hundred = ["n,sq", ...Array.from({ length: 100 }, (_, i) => `${i},${i * i}`)].join("\n");

    it("parseCsvTable respects rows", () => {
        const table = parseCsvTable(hundred, { rows: 20 });
        expect(table.headers).toEqual(["n", "sq"]);
        expect(table.rows.length).toBe(20);
        expect(table.rows[19]).toEqual(["19", "361"]);
    });

    it("rows without header", () => {
        const table = parseCsvTable("1,2\n3,4\n5,6\n7,8\n", { hasHeader: false, rows: 3 });
        expect(table.rows.length).toBe(3);
    });

    it("loadCsvTable asks Papa for a bounded download", async () => {
        const parse = vi.spyOn(Papa, "parse").mockImplementation(((_src: unknown, config: Papa.ParseConfig) => {
            (config as { complete: (r: unknown) => void }).complete({ data: [["a"], ["1"]], errors: [], meta: {} });
        }) as unknown as typeof Papa.parse);
        const table = await loadCsvTable("fluster-asset://dataset/run-4", { rows: 20 });
        expect(parse).toHaveBeenCalledWith(
            "fluster-asset://dataset/run-4",
            expect.objectContaining({ download: true, preview: 21, chunkSize: 65536 }),
        );
        expect(table.headers).toEqual(["a"]);
        expect(table.rows).toEqual([["1"]]);
    });

    it("loadCsvTable reads a whole dataset in one download", async () => {
        const parse = vi.spyOn(Papa, "parse").mockImplementation(((_src: unknown, config: Papa.ParseConfig) => {
            (config as { complete: (r: unknown) => void }).complete({ data: [["a"], ["1"]], errors: [], meta: {} });
        }) as unknown as typeof Papa.parse);
        await loadCsvTable("fluster-asset://dataset/run-4");
        expect(parse.mock.calls[0][1]).toMatchObject({ download: true, preview: 0 });
        expect(parse.mock.calls[0][1]).not.toHaveProperty("chunkSize");
    });

    it("loadCsvTable reports a failed load", async () => {
        vi.spyOn(Papa, "parse").mockImplementation(((_src: unknown, config: Papa.ParseConfig) => {
            (config as { error: (e: Error) => void }).error(new Error("404"));
        }) as unknown as typeof Papa.parse);
        const table = await loadCsvTable("fluster-asset://dataset/missing", { rows: 20 });
        expect(table.errors).toEqual(["Couldn't load the dataset."]);
    });

    it("datasetRowCount reads the header", async () => {
        vi.stubGlobal("fetch", vi.fn(async () => new Response(null, { headers: { "X-Dataset-Rows": "48212" } })));
        expect(await datasetRowCount("fluster-asset://dataset/run-4")).toBe(48212);
        vi.stubGlobal("fetch", vi.fn(async () => new Response(null)));
        expect(await datasetRowCount("fluster-asset://dataset/run-4")).toBeNull();
        vi.stubGlobal("fetch", vi.fn(async () => new Response(null, { headers: { "X-Dataset-Rows": "lots" } })));
        expect(await datasetRowCount("fluster-asset://dataset/run-4")).toBeNull();
        vi.stubGlobal("fetch", vi.fn(async () => { throw new Error("offline"); }));
        expect(await datasetRowCount("fluster-asset://dataset/run-4")).toBeNull();
    });
});

describe("columns", () => {
    const table = parseCsvTable("id,Name,speed\na1,x,3\nb2,y,4");

    it("keeps only the columns named, in that order, ignoring case", () => {
        const picked = pickColumns(table, ["speed", "name", "Speed"]);
        expect(picked.headers).toEqual(["speed", "Name"]);
        expect(picked.rows).toEqual([["3", "x"], ["4", "y"]]);
        expect(picked.numericColumns).toEqual([true, false]);
        expect(picked.errors).toEqual([]);
    });

    it("keeps every column when none are named", () => {
        expect(pickColumns(table, [])).toBe(table);
    });

    it("names the columns that aren't there", () => {
        const picked = pickColumns(table, ["id", "sped"]);
        expect(picked.headers).toEqual(["id"]);
        expect(picked.errors).toEqual(["There's no column named “sped”."]);
        expect(pickColumns(table, ["sped"]).headers).toEqual([]);
    });

    it("leaves the errors of a table that couldn't be read alone", () => {
        const failed = { headers: [], rows: [], numericColumns: [], errors: ["Couldn't load the dataset."] };
        expect(pickColumns(failed, ["id"])).toBe(failed);
    });
});

describe("hide", () => {
    it("reads a JSON list, or names separated by commas", () => {
        expect(columnNames('["a, b"," c "]')).toEqual(["a, b", "c"]);
        expect(columnNames("id, notes,")).toEqual(["id", "notes"]);
        expect(columnNames("2024")).toEqual(["2024"]);
        expect(columnNames(null)).toEqual([]);
    });

    it("finds columns by name, ignoring case and names that aren't there", () => {
        expect(columnsNamed(["EMAIL", "nope"], ["id", "Email"])).toEqual([1]);
    });

    it("always leaves a column to show", () => {
        expect(columnsNamed(["a", "b"], ["a", "b"])).toEqual([1]);
        expect(columnsNamed([], [])).toEqual([]);
    });
});

describe("rowSummary", () => {
    const whole = { loaded: 20, matching: null, total: null, partial: false };

    it("counts a whole table's rows", () => {
        expect(rowSummary(whole)).toBe("20 rows");
        expect(rowSummary({ ...whole, loaded: 1 })).toBe("1 row");
        expect(rowSummary({ ...whole, matching: 3 })).toBe("3 of 20 rows");
    });

    it("says when it's only the top of a dataset", () => {
        const top = { loaded: 20, matching: null, total: 48212, partial: true };
        expect(rowSummary(top)).toBe("First 20 of 48,212 rows");
        expect(rowSummary({ ...top, matching: 1 })).toBe("1 match in the first 20 of 48,212 rows");
        expect(rowSummary({ ...top, total: null })).toBe("First 20 rows");
    });
});
