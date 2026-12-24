/**
 * Draws Conundrum's plots with plotly.js.
 *
 * Each plot is a `.cdrm-plot-canvas` element whose `data-cdrm-plot` attribute holds the Plotly
 * spec built in Rust: the traces, the layout, and the plot's colors for light and dark mode.
 * These functions resolve those colors against the page (so `var(--chart-1)` follows the app's
 * theme), add the page's text and grid colors, and redraw when the theme or mode changes.
 *
 * They run from `onLoad` and `onResize`, so hosts that insert a note's HTML themselves (where an
 * inline `<script>` never runs) draw plots the same way standalone pages do. The `plot` glue
 * script for standalone pages calls them too.
 *
 * plotly.js comes from `window.Plotly` when it's set, then from `window.cdrmLoadPlotly` (a host
 * can bundle plotly.js so plots work offline), and otherwise from a CDN.
 */

import { type Colorscale, plotConfig, themeLayout, themeTrace, withAlpha } from "./plot_theme";

export { withAlpha };

interface PlotColorMap {
    colorway: string[];
    colorscale: { position: number; color: string }[];
}

interface PlotSpec {
    data: Record<string, unknown>[];
    layout: Record<string, unknown>;
    themes: { light: PlotColorMap; dark: PlotColorMap };
    is3d: boolean;
    /** Leave out the buttons over the plot. Missing in notes compiled before it existed. */
    hideButtons?: boolean;
}

type PlotlyLike = {
    react: (el: HTMLElement, data: unknown[], layout: unknown, config: unknown) => Promise<unknown>;
    Plots: { resize: (el: HTMLElement) => void };
};

type PlotWindow = Window & {
    Plotly?: unknown;
    cdrmLoadPlotly?: () => Promise<unknown>;
};

// TODO: Standalone HTML exports need plotly.js bundled to work offline.
const PLOTLY_CDN = "https://cdn.plot.ly/plotly-3.4.0.min.js";

const plotWindow = () => window as PlotWindow;

let loading: Promise<PlotlyLike> | null = null;
/** The spec each canvas was last drawn with, so unchanged plots aren't redrawn. */
const drawn = new WeakMap<HTMLElement, string>();
/** The spec each canvas is being drawn with right now. Drawing changes the DOM, which makes
 * hosts call `onLoad` again, so this keeps a plot from being drawn twice at once. */
const drawing = new WeakMap<HTMLElement, string>();
let themeObserver: MutationObserver | null = null;

function loadPlotly(): Promise<PlotlyLike> {
    const win = plotWindow();
    if (win.Plotly) {
        return Promise.resolve(win.Plotly as PlotlyLike);
    }
    if (loading) {
        return loading;
    }
    const next: Promise<PlotlyLike> = win.cdrmLoadPlotly
        ? win.cdrmLoadPlotly().then(() => win.Plotly as PlotlyLike)
        : new Promise((resolve, reject) => {
              const script = document.createElement("script");
              script.src = PLOTLY_CDN;
              script.async = true;
              script.onload = () => resolve(win.Plotly as PlotlyLike);
              script.onerror = () => reject(new Error("plotly.js couldn't be loaded."));
              document.head.appendChild(script);
          });
    loading = next;
    // Let a later call try again if this one failed.
    next.catch(() => {
        if (loading === next) {
            loading = null;
        }
    });
    return next;
}

export function isDark(): boolean {
    return document.body.classList.contains("dark") || document.documentElement.classList.contains("dark");
}

/** A CSS color, variables included, as the browser computes it. */
export function resolveColor(color: string, probe: HTMLElement): string {
    probe.style.color = "";
    probe.style.color = color;
    return getComputedStyle(probe).color || color;
}

function themed(spec: PlotSpec, el: HTMLElement): { data: Record<string, unknown>[]; layout: Record<string, unknown> } {
    const theme = isDark() ? spec.themes.dark : spec.themes.light;
    const probe = document.createElement("span");
    probe.style.display = "none";
    el.appendChild(probe);
    const colorway = theme.colorway.map((c) => resolveColor(c, probe));
    const colorscale: Colorscale = theme.colorscale.map((stop) => [stop.position, resolveColor(stop.color, probe)]);
    probe.remove();

    const style = getComputedStyle(el);
    const colors = { text: style.color, grid: withAlpha(style.color, 0.15), colorway, colorscale };
    const data = spec.data.map((trace) => themeTrace(structuredClone(trace), colors));
    const layout = structuredClone(spec.layout);
    // On a slide the canvas is sized by the presentation's styles, so Plotly fills it rather
    // than drawing at the note's height.
    if (el.closest(".cdrmx-presentation")) {
        delete layout.height;
    }
    themeLayout(layout, colors, style.fontFamily, spec.is3d);
    return { data, layout };
}

function showError(el: HTMLElement, message: string) {
    el.textContent = message;
    el.style.display = "flex";
    el.style.alignItems = "center";
    el.style.justifyContent = "center";
    el.style.opacity = "0.7";
}

async function drawPlot(el: HTMLElement, force: boolean) {
    const raw = el.getAttribute("data-cdrm-plot");
    if (!raw || drawing.get(el) === raw || (!force && drawn.get(el) === raw)) {
        return;
    }
    let spec: PlotSpec;
    try {
        spec = JSON.parse(raw) as PlotSpec;
    } catch {
        return showError(el, "This plot's data couldn't be read.");
    }
    drawing.set(el, raw);
    try {
        const plotly = await loadPlotly();
        if (!el.isConnected) {
            return;
        }
        const { data, layout } = themed(spec, el);
        await plotly.react(el, data, layout, plotConfig(spec));
        drawn.set(el, raw);
    } catch (e) {
        console.error("Conundrum couldn't draw a plot:", e);
        showError(el, "Plots need plotly.js, which couldn't be loaded. Check your connection and reload.");
    } finally {
        if (drawing.get(el) === raw) {
            drawing.delete(el);
        }
    }
}

/** Draws every plot on the page that hasn't been drawn with its current spec. Pass `force` to
 * redraw them all, as when the theme changes. */
export const onPlotLoad = (force = false): void => {
    const plots = document.getElementsByClassName("cdrm-plot-canvas");
    for (let i = 0; i < plots.length; i++) {
        void drawPlot(plots.item(i) as HTMLElement, force);
    }
};

/** Fits drawn plots to their containers. */
export const onPlotResize = (): void => {
    const plotly = plotWindow().Plotly as PlotlyLike | undefined;
    if (!plotly) {
        return;
    }
    const plots = document.getElementsByClassName("cdrm-plot-canvas");
    for (let i = 0; i < plots.length; i++) {
        const el = plots.item(i) as HTMLElement;
        if (drawn.has(el)) {
            plotly.Plots.resize(el);
        }
    }
};

/** Redraws plots in the new colors when light/dark mode or the theme changes. Safe to call more
 * than once. */
export const observePlotTheme = (): void => {
    if (themeObserver) {
        return;
    }
    themeObserver = new MutationObserver(() => onPlotLoad(true));
    for (const el of [document.documentElement, document.body]) {
        themeObserver.observe(el, { attributes: true, attributeFilter: ["class", "data-cdrm-theme"] });
    }
};
