// @vitest-environment node
import { describe, expect, it } from "vitest";
import {
    depthsOf,
    gather,
    groupsOf,
    hubColorsOf,
    hubsOf,
    labelHeight,
    LARGE_LABEL,
    MAX_LABELS,
    MAX_ZOOM,
    MIN_ZOOM,
    neighborsOf,
    networkUrl,
    parseStrategies,
    parseZoom,
    type NetworkData,
} from "./network_data";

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

describe("parseStrategies", () => {
    it("reads known names, and falls back to links", () => {
        expect(parseStrategies("tag link nonsense")).toEqual(["link", "tag"]);
        expect(parseStrategies(null)).toEqual(["link"]);
    });

    it("uses `all` on its own", () => {
        expect(parseStrategies("all")).toEqual(["all"]);
        expect(parseStrategies("link all")).toEqual(["all"]);
    });
});

describe("a network of every note", () => {
    const network = (ids: string, links: string[]): NetworkData => ({
        nodes: [...ids].map((id) => ({ id, title: id })),
        links: links.map(([source, target]) => ({ source, target, strategy: "link" as const })),
    });

    it("is asked for without a note", () => {
        expect(networkUrl("fluster-asset://network/", ["all"])).toBe("fluster-asset://network/?strategy=all");
    });

    it("groups connected notes in either direction, largest first", () => {
        const data = network("abcdef", ["ab", "dc", "ec", "de"]);
        const groups = groupsOf(data, neighborsOf(data));
        expect(Object.fromEntries(groups)).toEqual({ c: 1, d: 1, e: 1, a: 2, b: 2 });
        expect(groups.has("f")).toBe(false);
    });

    it("has no distances without an origin", () => {
        const data = network("ab", ["ab"]);
        expect(depthsOf(data, neighborsOf(data)).size).toBe(0);
        expect(depthsOf({ ...data, origin: "a" }, neighborsOf(data)).get("b")).toBe(1);
    });

    it("pulls notes toward the middle", () => {
        const node = { x: 10, y: -10, z: 0, vx: 0, vy: 0, vz: 0 };
        const force = gather();
        force.initialize([node]);
        force(1);
        expect(node.vx).toBeLessThan(0);
        expect(node.vy).toBeGreaterThan(0);
        expect(node.vz).toBeCloseTo(0);
    });
});

describe("hubs", () => {
    const data: NetworkData = {
        nodes: [
            { id: "a", title: "A" },
            { id: "b", title: "B" },
            { id: "tag:small", title: "small", kind: "tag" },
            { id: "tag:big", title: "big", kind: "tag" },
        ],
        links: [
            { source: "a", target: "tag:small", strategy: "tag" },
            { source: "a", target: "tag:big", strategy: "tag" },
            { source: "b", target: "tag:big", strategy: "tag" },
        ],
    };

    it("puts the hub with the most notes first", () => {
        expect(hubsOf(data, neighborsOf(data)).map(({ title }) => title)).toEqual(["big", "small"]);
    });

    it("gives each hub a color, and a note its first hub's", () => {
        const colors = hubColorsOf(data, neighborsOf(data));
        expect(Object.fromEntries(colors)).toEqual({ "tag:big": 1, "tag:small": 2, a: 2, b: 1 });
    });
});
