import { handleConundrumTabClick } from "./component_glue/tabs/handle_tab_click";
import { onCopyCodeBlockClick } from "./component_glue/code/on_copy_code";
import { onCodeBlockContainerClick } from "./component_glue/code/on_codeblock_container_click";
import { onAdmonitionHeadingClick } from "./component_glue/admonition/on_admonition_heading_click";
import { onLoad } from "./event_handlers/on_load";
import { observePlotTheme } from "./component_glue/plot/draw_plots";
import { onResize } from "./event_handlers/on_resize";
import { copyStringToClipboard } from "./utils/copy_string_to_clipboard";
import { onEmojiDocsInputChange } from "./component_glue/emoji_docs/on_emoji_docs_input_change";
import { onIconDocsInputChange } from "./component_glue/icon_docs/on_icon_docs_input_change";
import { handleNoteLinkClick } from "./markdown_glue/extensions/note_link/handle_note_link_click";
import { onDictionaryEntryClick } from "./event_handlers/on_dictionary_entry_click";
import { onTocItemClick } from "./event_handlers/on_toc_item_click";
import { handleTagClick } from "./event_handlers/on_tag_click";
export { attachConundrumWasm } from "./conundrum_web";
export {
    CDRMX_CONTROLS_ATTRIBUTE,
    CDRMX_CONTROLS_HIDDEN,
    CDRMX_SLIDE_ATTRIBUTE,
    CDRMX_SLIDE_CHANGE_EVENT,
    CDRMXPresentation,
    type CDRMXSlideChangeDetail,
    CDRMXSlide,
    ConundrumTable,
    defineConundrumWebComponents,
} from "./web_components";
import { defineConundrumWebComponents } from "./web_components";
import { installImagePopover } from "./web_components/image/cdrm_image_popover";
import { type ConundrumWebClient } from "./conundrum_web";

declare global {
    interface Window {
        conundrum: ConundrumWebClient;
    }
}

const handleContainerMutations = (container: HTMLDivElement) => {
    const haveSet = container.getAttribute("data-cdrm-mutated") === "true";
    if (haveSet) {
        return;
    }
    /// Document was just reloaded... do your thing.
    onLoad();

    container.setAttribute("data-cdrm-mutated", "true");
};

const handleMutations = (): void => {
    const container = document.getElementById("cdrm-body-container") as
        | HTMLDivElement
        | undefined;
    if (container) {
        handleContainerMutations(container);
    }
};

export const initializeConundrumWeb = () => {
    window.conundrum = {
        ...((window.conundrum as typeof window.conundrum | undefined) ?? {}),
        handleConundrumTabClick,
        onCodeBlockContainerClick,
        onCopyCodeBlockClick,
        onAdmonitionHeadingClick,
        handleNoteLinkClick,
        onLoad,
        onResize,
        onEmojiDocsInputChange,
        onIconDocsInputChange,
        copyString: copyStringToClipboard,
        onDictionaryEntryClick,
        onTocItemClick,
        handleTagClick,
    };
    const mainObserver = new MutationObserver(handleMutations);

    mainObserver.observe(document.body, {
        childList: true,
        attributes: true,
        attributeFilter: ["data-cdrm-mutated"],
        subtree: true,
    });

    defineConundrumWebComponents();
    installImagePopover();
    window.addEventListener("cdrm-manual-resize", onResize);
    observePlotTheme();
};
