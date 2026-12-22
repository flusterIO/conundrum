import { onFootnotesLoad, onTabLoad } from "../methods";
import { onPlotLoad } from "../component_glue/plot/draw_plots";
import { onImagesLoad } from "../web_components/image/cdrm_image_popover";
import { onResize } from "./on_resize";

export const onLoad = () => {
    onTabLoad();
    onResize();
    onPlotLoad();
    onImagesLoad();
    onFootnotesLoad(); // Just click listeners, ok to leave towards the bottom.
    console.info("Conundrum content loaded from @conundrum/ts");
};
