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
    colorscale: { position: number; color: string }[];
}

interface PlotSpec {
    data: Record<string, unknown>[];
    layout: Record<string, unknown>;
    themes: { light: PlotColorMap; dark: PlotColorMap };
    is3d: boolean;
}

type PlotlyLike = {
    react: (el: HTMLElement, data: unknown[], layout: unknown, config: unknown) => Promise<unknown>;
    Plots: { resize: (el: HTMLElement) => void };
};

type PlotWindow = Window & {
    Plotly?: PlotlyLike;
    cdrmLoadPlotly?: () => Promise<unknown>;
    __cdrmPlotGlue?: boolean;
};

// TODO: Standalone HTML exports need plotly.js bundled to work offline.
const PLOTLY_CDN = "https://cdn.plot.ly/plotly-3.4.0.min.js";

(() => {
    const win = window as PlotWindow;
    // Every plot component includes this script, so only the first copy runs.
    if (win.__cdrmPlotGlue) {
        return;
    }
    win.__cdrmPlotGlue = true;

    let loading: Promise<PlotlyLike> | null = null;
    const drawn = new WeakMap<HTMLElement, string>();

    function loadPlotly(): Promise<PlotlyLike> {
        if (win.Plotly) {
            return Promise.resolve(win.Plotly);
        }
        if (!loading) {
            if (win.cdrmLoadPlotly) {
                loading = win.cdrmLoadPlotly().then(() => win.Plotly as PlotlyLike);
            } else {
                loading = new Promise((resolve, reject) => {
                    const script = document.createElement("script");
                    script.src = PLOTLY_CDN;
                    script.async = true;
                    script.onload = () => resolve(win.Plotly as PlotlyLike);
                    script.onerror = () => reject(new Error("plotly.js couldn't be loaded."));
                    document.head.appendChild(script);
                });
            }
        }
        return loading;
    }

    function isDark(): boolean {
        return document.body.classList.contains("dark") || document.documentElement.classList.contains("dark");
    }

    function isObject(value: unknown): value is Record<string, unknown> {
        return typeof value === "object" && value !== null && !Array.isArray(value);
    }

    function merge(base: Record<string, unknown>, patch: Record<string, unknown>): Record<string, unknown> {
        for (const [key, value] of Object.entries(patch)) {
            const current = base[key];
            if (isObject(current) && isObject(value)) {
                merge(current, value);
            } else if (current === undefined) {
                base[key] = value;
            }
        }
        return base;
    }

    /** A CSS color, variables included, as the browser computes it. */
    function resolveColor(color: string, probe: HTMLElement): string {
        probe.style.color = "";
        probe.style.color = color;
        return getComputedStyle(probe).color || color;
    }

    /** `rgb(r, g, b)` with an alpha, for grid lines in the text color. */
    function withAlpha(color: string, alpha: number): string {
        const parts = color.match(/[\d.]+/g);
        if (!parts || parts.length < 3) {
            return color;
        }
        return `rgba(${parts[0]}, ${parts[1]}, ${parts[2]}, ${alpha})`;
    }

    function applyColorscale(trace: Record<string, unknown>, colorscale: [number, string][]) {
        const type = trace.type as string;
        if ((type === "surface" || type === "heatmap" || type === "contour") && !trace.colorscale) {
            trace.colorscale = colorscale;
        }
        for (const key of ["marker", "line"]) {
            const part = trace[key];
            if (isObject(part) && Array.isArray(part.color) && !part.colorscale) {
                part.colorscale = colorscale;
            }
        }
    }

    function themed(spec: PlotSpec, el: HTMLElement): { data: Record<string, unknown>[]; layout: Record<string, unknown> } {
        const theme = isDark() ? spec.themes.dark : spec.themes.light;
        const probe = document.createElement("span");
        probe.style.display = "none";
        el.appendChild(probe);
        const colorway = theme.colorway.map((c) => resolveColor(c, probe));
        const colorscale = theme.colorscale.map((stop) => [stop.position, resolveColor(stop.color, probe)] as [number, string]);
        probe.remove();

        const style = getComputedStyle(el);
        const text = style.color;
        const grid = withAlpha(text, 0.15);
        const transparent = "rgba(0, 0, 0, 0)";
        const axis = { gridcolor: grid, linecolor: grid, zerolinecolor: grid, color: text };

        const data = spec.data.map((trace) => {
            const copy = structuredClone(trace);
            applyColorscale(copy, colorscale);
            return copy;
        });
        const layout = merge(structuredClone(spec.layout), {
            paper_bgcolor: transparent,
            plot_bgcolor: transparent,
            font: { color: text, family: style.fontFamily },
            colorway,
            xaxis: axis,
            yaxis: axis,
        });
        if (spec.is3d) {
            const sceneAxis = { ...axis, backgroundcolor: transparent };
            layout.scene = merge(isObject(layout.scene) ? layout.scene : {}, {
                bgcolor: transparent,
                xaxis: sceneAxis,
                yaxis: sceneAxis,
                zaxis: sceneAxis,
            });
        }
        return { data, layout };
    }

    const config = {
        responsive: true,
        displaylogo: false,
        modeBarButtonsToRemove: ["lasso2d", "select2d"],
        toImageButtonOptions: { format: "png", scale: 2 },
    };

    function showError(el: HTMLElement, message: string) {
        el.textContent = message;
        el.style.display = "flex";
        el.style.alignItems = "center";
        el.style.justifyContent = "center";
        el.style.opacity = "0.7";
    }

    async function draw(el: HTMLElement, force: boolean) {
        const raw = el.getAttribute("data-cdrm-plot");
        if (!raw || (!force && drawn.get(el) === raw)) {
            return;
        }
        let spec: PlotSpec;
        try {
            spec = JSON.parse(raw) as PlotSpec;
        } catch {
            return showError(el, "This plot's data couldn't be read.");
        }
        try {
            const plotly = await loadPlotly();
            const { data, layout } = themed(spec, el);
            await plotly.react(el, data, layout, config);
            drawn.set(el, raw);
        } catch (e) {
            console.error("Conundrum couldn't draw a plot:", e);
            showError(el, "Plots need plotly.js, which couldn't be loaded. Check your connection and reload.");
        }
    }

    function drawAll(force = false) {
        const plots = document.getElementsByClassName("cdrm-plot-canvas");
        for (let i = 0; i < plots.length; i++) {
            void draw(plots.item(i) as HTMLElement, force);
        }
    }

    function resizeAll() {
        if (!win.Plotly) {
            return;
        }
        const plots = document.getElementsByClassName("cdrm-plot-canvas");
        for (let i = 0; i < plots.length; i++) {
            const el = plots.item(i) as HTMLElement;
            if (drawn.has(el)) {
                win.Plotly.Plots.resize(el);
            }
        }
    }

    // Redraw in the new colors when light/dark mode or the theme changes.
    const themeObserver = new MutationObserver(() => drawAll(true));
    for (const el of [document.documentElement, document.body]) {
        themeObserver.observe(el, { attributes: true, attributeFilter: ["class", "data-cdrm-theme"] });
    }

    drawAll();
    // Fluster swaps the note's HTML right after this event, so draw once it's in place.
    window.addEventListener("cdrm-content-loaded", () => setTimeout(() => drawAll(), 0));
    window.addEventListener("cdrm-manual-resize", resizeAll);
})();
