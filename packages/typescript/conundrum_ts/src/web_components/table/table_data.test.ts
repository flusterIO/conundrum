// @vitest-environment node
import { describe, expect, it } from "vitest";
import {
    cellNumber,
    filterRows,
    matchRuns,
    parseCsvTable,
    queryTerms,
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

    it("marks matching runs for highlighting", () => {
        expect(matchRuns("Banana", ["an"])).toEqual([
            { text: "B", match: false },
            { text: "anan", match: true },
            { text: "a", match: false },
        ]);
        expect(matchRuns("Red", [])).toEqual([{ text: "Red", match: false }]);
    });
});
