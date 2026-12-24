/** The colors of a plot, worked out apart from the page so they can be tested. */

/** Places from 0 to 1 and their colors, in order. */
export type Colorscale = [number, string][];

type Json = Record<string, unknown>;

export interface PlotColors {
    text: string;
    grid: string;
    colorway: string[];
    colorscale: Colorscale;
}

const TRANSPARENT = "rgba(0, 0, 0, 0)";

export function isObject(value: unknown): value is Json {
    return typeof value === "object" && value !== null && !Array.isArray(value);
}

/** Adds what `base` doesn't have yet. */
export function merge(base: Json, patch: Json): Json {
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

/** `rgb(r, g, b)` with an alpha, for grid lines in the text color. */
export function withAlpha(color: string, alpha: number): string {
    const parts = color.match(/[\d.]+/g);
    if (!parts || parts.length < 3) {
        return color;
    }
    return `rgba(${parts[0]}, ${parts[1]}, ${parts[2]}, ${alpha})`;
}

/** The color at `at`, from 0 to 1, between the scale's stops. */
export function colorAt(colorscale: Colorscale, at: number): string {
    const after = colorscale.findIndex(([position]) => position >= at);
    if (after <= 0) {
        return colorscale[after === 0 ? 0 : colorscale.length - 1]?.[1] ?? "gray";
    }
    const [low, high] = [colorscale[after - 1], colorscale[after]];
    const share = (at - low[0]) / (high[0] - low[0]);
    const channels = [low[1], high[1]].map((color) => (/^rgba?\(/.test(color) ? color.match(/[\d.]+/g)?.map(Number) : undefined));
    const [from, to] = channels;
    if (!from || !to || from.length < 3 || to.length < 3) {
        return share < 0.5 ? low[1] : high[1];
    }
    const mixed = [0, 1, 2].map((i) => Math.round(from[i] + (to[i] - from[i]) * share));
    return `rgb(${mixed.join(", ")})`;
}

/** `part` of a trace, made if it isn't there. */
function partOf(trace: Json, key: string): Json {
    if (!isObject(trace[key])) {
        trace[key] = {};
    }
    return trace[key] as Json;
}

const SCALED_TYPES = new Set(["surface", "heatmap", "contour", "volume", "contourcarpet"]);

/**
 * Colors a trace in place. Rust can't know the page's colors, so it leaves notes about them:
 *
 * - `cdrmColor`: a place on the color scale, from 0 to 1, for the whole trace.
 * - `cdrmSeries`: the trace takes the color of this series, counting from 0, so that traces can
 *   share one.
 * - `cdrmArrows`: for PDFs only.
 */
export function themeTrace(trace: Json, colors: PlotColors): Json {
    const { colorscale, colorway } = colors;
    if (SCALED_TYPES.has(trace.type as string) && !trace.colorscale) {
        trace.colorscale = colorscale;
    }
    for (const key of ["marker", "line"]) {
        const part = trace[key];
        if (isObject(part) && Array.isArray(part.color) && !part.colorscale) {
            part.colorscale = colorscale;
        }
    }
    if (typeof trace.cdrmColor === "number") {
        const color = colorAt(colorscale, trace.cdrmColor);
        if (trace.type === "cone") {
            trace.colorscale = [
                [0, color],
                [1, color],
            ];
        } else {
            partOf(trace, "line").color = color;
            partOf(trace, "marker").color = color;
        }
    }
    if (typeof trace.cdrmSeries === "number" && colorway.length > 0) {
        const color = colorway[trace.cdrmSeries % colorway.length];
        merge(trace, { marker: { color } });
        if (trace.type !== "histogram") {
            merge(trace, { line: { color }, fillcolor: withAlpha(color, 0.35) });
        }
    }
    if (trace.type === "carpet") {
        const axis = { color: colors.text, gridcolor: withAlpha(colors.text, 0.35), linecolor: colors.text };
        merge(trace, { aaxis: axis, baxis: { ...axis }, color: colors.text });
    }
    for (const key of ["error_x", "error_y", "error_z"]) {
        const errors = trace[key];
        if (isObject(errors)) {
            for (const side of ["array", "arrayminus"]) {
                const lengths = errors[side];
                if (Array.isArray(lengths)) {
                    // Plotly reads null as a length of 0 and draws it. NaN draws nothing.
                    errors[side] = lengths.map((length) => length ?? Number.NaN);
                }
            }
        }
    }
    // Plotly's own error bars on bars are dark gray, which a dark page hides.
    if (trace.type === "bar") {
        for (const key of ["error_x", "error_y"]) {
            const errors = trace[key];
            if (isObject(errors)) {
                merge(errors, { color: colors.text });
            }
        }
    }
    delete trace.cdrmColor;
    delete trace.cdrmSeries;
    delete trace.cdrmArrows;
    return trace;
}

/** Colors a layout in place, wherever it doesn't have colors of its own. */
export function themeLayout(layout: Json, colors: PlotColors, fontFamily: string, is3d: boolean): Json {
    const { text, grid, colorway } = colors;
    const axis = { gridcolor: grid, linecolor: grid, zerolinecolor: grid, color: text };
    merge(layout, {
        paper_bgcolor: TRANSPARENT,
        plot_bgcolor: TRANSPARENT,
        font: { color: text, family: fontFamily },
        colorway,
    });
    if (isObject(layout.polar)) {
        const polarAxis = { gridcolor: grid, linecolor: grid, color: text };
        merge(layout.polar, { bgcolor: TRANSPARENT, radialaxis: polarAxis, angularaxis: { ...polarAxis } });
        return layout;
    }
    merge(layout, { xaxis: axis, yaxis: { ...axis } });
    if (isObject(layout.yaxis2)) {
        merge(layout.yaxis2, axis);
    }
    if (is3d) {
        const sceneAxis = { ...axis, backgroundcolor: TRANSPARENT };
        merge(partOf(layout, "scene"), {
            bgcolor: TRANSPARENT,
            xaxis: sceneAxis,
            yaxis: { ...sceneAxis },
            zaxis: { ...sceneAxis },
        });
    }
    return layout;
}

/** Plotly's config: how the plot behaves, apart from what it shows. */
export function plotConfig(spec: { hideButtons?: boolean }): Json {
    return {
        responsive: true,
        displaylogo: false,
        // toImage is removed: the "download plot as png" button does not work inside the app webviews.
        modeBarButtonsToRemove: ["lasso2d", "select2d", "toImage"],
        ...(spec.hideButtons ? { displayModeBar: false } : {}),
    };
}
