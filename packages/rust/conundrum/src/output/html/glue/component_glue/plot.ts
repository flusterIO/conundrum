/**
 * Draws Conundrum's plots on standalone pages. The drawing itself lives in `@conundrum/ts`
 * (`onPlotLoad`), which hosts that insert a note's HTML themselves call from `onLoad`, since
 * an inline `<script>` like this one never runs there.
 *
 * plotly.js comes from `window.Plotly` when it's set, then from `window.cdrmLoadPlotly`, and
 * otherwise from a CDN.
 */
import { observePlotTheme, onPlotLoad, onPlotResize } from "@conundrum/ts/methods";

type PlotWindow = Window & { __cdrmPlotGlue?: boolean };

(() => {
    const win = window as PlotWindow;
    // Every plot component includes this script, so only the first copy runs.
    if (win.__cdrmPlotGlue) {
        return;
    }
    win.__cdrmPlotGlue = true;

    observePlotTheme();
    onPlotLoad();
    // A host may swap the note's HTML right after this event, so draw once it's in place.
    window.addEventListener("cdrm-content-loaded", () => setTimeout(() => onPlotLoad(), 0));
    window.addEventListener("cdrm-manual-resize", onPlotResize);
})();
