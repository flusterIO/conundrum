import { onAdmonitionResize } from "../component_glue/admonition/on_admonition_resize";
import { onTabResize } from "../methods";
import { onPlotResize } from "../component_glue/plot/draw_plots";

export const onResize = () => {
    onTabResize();
    onAdmonitionResize();
    onPlotResize();
};
