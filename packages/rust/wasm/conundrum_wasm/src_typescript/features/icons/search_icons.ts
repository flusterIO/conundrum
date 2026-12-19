import { search_conundrum_icons_to_docs_html } from "../../../pkg/conundrum_wasm.js";

/** Shows the icons matching the query in the `Icon??` documentation. */
export const searchConundrumIconsAndAppendToContainer = (
    query: string,
    containerId = "icon-docs-content",
    page = 1,
    /* Enough for every match of a broad search like "arrow" or "square". */
    perPage = 300,
): void => {
    const container = document.getElementById(containerId);
    if (container) {
        container.innerHTML = search_conundrum_icons_to_docs_html(
            query,
            page,
            perPage,
        );
    }
};
