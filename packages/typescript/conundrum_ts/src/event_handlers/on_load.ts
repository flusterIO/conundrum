import { onFootnotesLoad, onTabLoad } from "../methods";
import { onPlotLoad } from "../component_glue/plot/draw_plots";
import { onResize } from "./on_resize";

export const onLoad = () => {
    onTabLoad();
    onResize();
    onPlotLoad();
    onFootnotesLoad(); // Just click listeners, ok to leave towards the bottom.
    console.info("Conundrum content loaded from @conundrum/ts");
};
