import { observeContentHeight, withoutTransition } from "../observe_content_height";
import { handleConundrumAdmonitionHeight } from "./on_admonition_heading_click";

/// Keeps an open admonition's body container sized to its content as the content changes.
const observeAdmonitionContent = (admon: HTMLDivElement): void => {
    const body = admon.querySelector(".cdrm-admon-body");
    if (!body) {
        return;
    }
    observeContentHeight(body, () => {
        if (admon.getAttribute("data-cdrm-folded") === "true") {
            return;
        }
        const bodyContainer = admon.querySelector(".cdrm-admon-body-container") as
            | HTMLDivElement
            | undefined;
        if (!bodyContainer) {
            return;
        }
        // Follow the content immediately: an animated max-height lags behind fast edits and lets
        // the content spill out of the bottom.
        withoutTransition(bodyContainer, () => handleConundrumAdmonitionHeight(admon));
    });
};

export const onAdmonitionResize = (): void => {
    const admonitions = document.getElementsByClassName("cdrm-admon");
    for (let l = 0; l < admonitions.length; l++) {
        const admon = admonitions.item(l) as HTMLDivElement | undefined;
        if (admon) {
            handleConundrumAdmonitionHeight(admon);
            observeAdmonitionContent(admon);
        }
    }
};
