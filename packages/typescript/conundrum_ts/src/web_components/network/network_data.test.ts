// @vitest-environment node
import { describe, expect, it } from "vitest";
import { labelHeight, LARGE_LABEL, MAX_LABELS, MAX_ZOOM, MIN_ZOOM, parseZoom } from "./network_data";

describe("parseZoom", () => {
    it("reads positive numbers", () => {
        expect(parseZoom("2.5")).toBe(2.5);
        expect(parseZoom("0.5")).toBe(0.5);
    });

    it("fits the whole network when it's missing or makes no sense", () => {
        for (const value of [null, "", "0", "-2", "close", "Infinity"]) expect(parseZoom(value)).toBe(1);
    });

    it("stays within its limits", () => {
        expect(parseZoom("1000")).toBe(MAX_ZOOM);
        expect(parseZoom("0.0001")).toBe(MIN_ZOOM);
    });
});

describe("labelHeight", () => {
    it("shrinks as labels are added, and stays smaller than a dot", () => {
        const heights = [2, 10, 30, MAX_LABELS].map(labelHeight);
        expect(heights[0]).toBe(heights[1]);
        expect(heights[1]).toBeGreaterThan(heights[2]);
        expect(heights[2]).toBeGreaterThan(heights[3]);
        for (const height of heights) expect(height).toBeLessThan(LARGE_LABEL);
    });

    it("is large when only the origin has a label", () => {
        expect(labelHeight(MAX_LABELS + 1)).toBe(LARGE_LABEL);
    });
});
