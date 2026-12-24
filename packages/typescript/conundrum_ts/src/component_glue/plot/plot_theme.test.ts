import { describe, expect, it } from "vitest";
import { type PlotColors, colorAt, plotConfig, themeLayout, themeTrace } from "./plot_theme";

const colors: PlotColors = {
    text: "rgb(10, 20, 30)",
    grid: "rgba(10, 20, 30, 0.15)",
    colorway: ["rgb(1, 1, 1)", "rgb(2, 2, 2)"],
    colorscale: [
        [0, "rgb(0, 0, 0)"],
        [0.5, "rgb(100, 0, 0)"],
        [1, "rgb(200, 100, 0)"],
    ],
};

describe("colorAt", () => {
    it("mixes the stops around a place", () => {
        expect(colorAt(colors.colorscale, 0)).toBe("rgb(0, 0, 0)");
        expect(colorAt(colors.colorscale, 0.25)).toBe("rgb(50, 0, 0)");
        expect(colorAt(colors.colorscale, 0.75)).toBe("rgb(150, 50, 0)");
        expect(colorAt(colors.colorscale, 1)).toBe("rgb(200, 100, 0)");
        expect(colorAt(colors.colorscale, 2)).toBe("rgb(200, 100, 0)");
    });

    it("uses the nearest stop when a color can't be mixed", () => {
        const scale: PlotColors["colorscale"] = [
            [0, "oklch(0.5 0.1 20)"],
            [1, "rgb(1, 2, 3)"],
        ];
        expect(colorAt(scale, 0.4)).toBe("oklch(0.5 0.1 20)");
        expect(colorAt(scale, 0.6)).toBe("rgb(1, 2, 3)");
    });
});

describe("themeTrace", () => {
    it("gives a band of cones one color", () => {
        const cone = themeTrace({ type: "cone", cdrmColor: 0 }, colors);
        expect(cone).toEqual({
            type: "cone",
            colorscale: [
                [0, "rgb(0, 0, 0)"],
                [1, "rgb(0, 0, 0)"],
            ],
        });
    });

    it("colors a band of arrows, line and heads", () => {
        const arrows = themeTrace({ type: "scatter", cdrmColor: 1, cdrmArrows: true, marker: { size: [0, 9] } }, colors);
        expect(arrows).toEqual({
            type: "scatter",
            line: { color: "rgb(200, 100, 0)" },
            marker: { size: [0, 9], color: "rgb(200, 100, 0)" },
        });
    });

    it("lets traces share a series' color, around the end of the list", () => {
        expect(themeTrace({ type: "histogram", cdrmSeries: 3 }, colors)).toEqual({
            type: "histogram",
            marker: { color: "rgb(2, 2, 2)" },
        });
        const violin = themeTrace({ type: "violin", cdrmSeries: 0 }, colors);
        expect(violin.line).toEqual({ color: "rgb(1, 1, 1)" });
        expect(violin.fillcolor).toBe("rgba(1, 1, 1, 0.35)");
        // A rug hides the box around its points.
        const rug = themeTrace({ type: "box", cdrmSeries: 0, fillcolor: "clear", line: { color: "clear" } }, colors);
        expect(rug.line).toEqual({ color: "clear" });
        expect(rug.fillcolor).toBe("clear");
    });

    it("uses the theme's scale for everything drawn along one", () => {
        for (const type of ["surface", "volume", "contourcarpet"]) {
            expect(themeTrace({ type }, colors).colorscale).toBe(colors.colorscale);
        }
        expect(themeTrace({ type: "scatter", marker: { color: [1, 2] } }, colors).marker).toEqual({
            color: [1, 2],
            colorscale: colors.colorscale,
        });
        expect(themeTrace({ type: "scatter" }, colors)).toEqual({ type: "scatter" });
    });
});

describe("error bars", () => {
    it("are left out where the length is missing", () => {
        const trace = themeTrace({ type: "scatter", error_y: { type: "data", array: [0.5, null] } }, colors);
        expect(trace.error_y).toEqual({ type: "data", array: [0.5, Number.NaN] });
    });

    it("are in the text's color on bars, and the line's elsewhere", () => {
        expect(themeTrace({ type: "bar", error_y: { value: 1 } }, colors).error_y).toEqual({ value: 1, color: colors.text });
        expect(themeTrace({ type: "scatter", error_y: { value: 1 } }, colors).error_y).toEqual({ value: 1 });
    });
});

describe("themeLayout", () => {
    it("colors a polar plot, without flat axes", () => {
        const layout = themeLayout({ polar: { radialaxis: { range: [0, 1] } } }, colors, "serif", false);
        const polar = layout.polar as Record<string, Record<string, unknown>>;
        expect(polar.bgcolor).toBe("rgba(0, 0, 0, 0)");
        expect(polar.radialaxis).toEqual({ range: [0, 1], gridcolor: colors.grid, linecolor: colors.grid, color: colors.text });
        expect(polar.angularaxis.color).toBe(colors.text);
        expect(layout.xaxis).toBeUndefined();
    });

    it("keeps the camera and colors every axis of a 3D plot", () => {
        const layout = themeLayout({ scene: { camera: { eye: { x: 1 } }, zaxis: { showgrid: false } } }, colors, "serif", true);
        const scene = layout.scene as Record<string, Record<string, unknown>>;
        expect(scene.camera).toEqual({ eye: { x: 1 } });
        expect(scene.zaxis.showgrid).toBe(false);
        expect(scene.zaxis.color).toBe(colors.text);
    });
});

describe("plotConfig", () => {
    it("hides every button only when asked", () => {
        expect(plotConfig({ hideButtons: true }).displayModeBar).toBe(false);
        expect("displayModeBar" in plotConfig({ hideButtons: false })).toBe(false);
        expect("displayModeBar" in plotConfig({})).toBe(false);
    });
});
