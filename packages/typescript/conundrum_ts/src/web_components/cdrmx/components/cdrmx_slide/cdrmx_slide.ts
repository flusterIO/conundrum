/**
 * `<cdrmx-slide>`: one slide of a `<cdrmx-presentation>`, which positions it on its stage and
 * shows one slide at a time.
 *
 * ```html
 * <cdrmx-slide id="intro" data-slide-index="0" data-center><h1>Title</h1></cdrmx-slide>
 * ```
 *
 * The content stays in the light DOM, so it keeps the page's own styles. Attributes, from the
 * compiler (`templates/web_components/cdrmx/cdrmx_slide.html`):
 * - `data-center`: centers the content, for title slides.
 * - `data-overflow-x`, `data-overflow-y`: scrolls content that doesn't fit, instead of clipping it.
 * - `data-duration`: seconds before the presentation moves on by itself.
 * - `class="dark"` / `class="light"`: the slide in that color scheme, whatever the page's.
 *
 * The presentation sets `data-active` on the slide shown.
 */
import { SLIDE_CSS } from "./slide_styles";

/** `HTMLElement`, or a stand-in where there's no DOM (server rendering), so importing is safe. */
const ElementBase: typeof HTMLElement =
    typeof HTMLElement === "undefined"
        ? (class {} as unknown as typeof HTMLElement)
        : HTMLElement;

let sharedSheet: CSSStyleSheet | null | undefined;

function styleSheet(): CSSStyleSheet | null {
    if (sharedSheet !== undefined) {
        return sharedSheet;
    }
    try {
        const sheet = new CSSStyleSheet();
        sheet.replaceSync(SLIDE_CSS);
        sharedSheet = sheet;
    } catch {
        // No constructable stylesheets (older WebKit): a <style> element instead.
        sharedSheet = null;
    }
    return sharedSheet;
}

export class CDRMXSlide extends ElementBase {
    static readonly elementName = "cdrmx-slide";

    constructor() {
        super();
        const root = this.attachShadow({ mode: "open" });
        const sheet = styleSheet();
        if (sheet) {
            root.adoptedStyleSheets = [sheet];
        } else {
            const style = document.createElement("style");
            style.textContent = SLIDE_CSS;
            root.append(style);
        }
        const body = document.createElement("div");
        body.className = "body";
        body.setAttribute("part", "body");
        body.append(document.createElement("slot"));
        root.append(body);
    }

    /** Seconds before the presentation moves on from this slide by itself, or null. */
    get duration(): number | null {
        const seconds = Number.parseFloat(this.dataset.duration ?? "");
        return Number.isFinite(seconds) && seconds > 0 ? seconds : null;
    }

    /** Whether this is the slide shown. */
    get active(): boolean {
        return this.hasAttribute("data-active");
    }
}
