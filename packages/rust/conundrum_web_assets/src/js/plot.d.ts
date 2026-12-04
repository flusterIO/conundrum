/**
 * Draws Conundrum's plots with plotly.js.
 *
 * Each plot is a `.cdrm-plot-canvas` element whose `data-cdrm-plot` attribute holds the Plotly
 * spec built in Rust: the traces, the layout, and the plot's colors for light and dark mode.
 * This script resolves those colors against the page (so `var(--chart-1)` follows the app's
 * theme), adds the page's text and grid colors, and redraws when the theme or mode changes.
 *
 * plotly.js comes from `window.Plotly` when it's set, then from `window.cdrmLoadPlotly` (Fluster
 * bundles plotly.js so plots work offline), and otherwise from a CDN.
 */
interface PlotColorMap {
    colorway: string[];
    colorscale: {
        position: number;
        color: string;
    }[];
}
interface PlotSpec {
    data: Record<string, unknown>[];
    layout: Record<string, unknown>;
    themes: {
        light: PlotColorMap;
        dark: PlotColorMap;
    };
    is3d: boolean;
}
type PlotlyLike = {
    react: (el: HTMLElement, data: unknown[], layout: unknown, config: unknown) => Promise<unknown>;
    Plots: {
        resize: (el: HTMLElement) => void;
    };
};
type PlotWindow = Window & {
    Plotly?: PlotlyLike;
    cdrmLoadPlotly?: () => Promise<unknown>;
    __cdrmPlotGlue?: boolean;
};
declare const PLOTLY_CDN = "https://cdn.plot.ly/plotly-3.4.0.min.js";
//# sourceMappingURL=plot.d.ts.map