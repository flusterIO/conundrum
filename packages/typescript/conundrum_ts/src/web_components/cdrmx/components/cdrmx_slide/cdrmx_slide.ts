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
 *
 * A slide whose content is too tall makes its pictures (`Image`, `Paper`) smaller until it fits, so
 * a drawing is never cut off: see `fitPictures`.
 */
import { largestThatFits } from "./largest_that_fits";
import { SLIDE_CSS } from "./slide_styles";

/** What `cdrmx_presentation.scss` limits the height of a slide's pictures to. */
const FIT_HEIGHT = "--cdrmx-fit-height";
/** The smallest a picture is made to fit, in canvas pixels. Any smaller and it can't be read. */
const SMALLEST_PICTURE = 64;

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

    private readonly body: HTMLElement;
    private resizes: ResizeObserver | null = null;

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
        this.body = body;
    }

    connectedCallback(): void {
        // The content changes size as pictures and fonts load, and when the note is edited.
        this.resizes = new ResizeObserver(() => this.fitPictures());
        this.resizes.observe(this.body);
    }

    disconnectedCallback(): void {
        this.resizes?.disconnect();
        this.resizes = null;
    }

    /**
     * Limits the height of the slide's pictures to the most that lets all of its content fit. Does
     * nothing when the content fits as it is, when the slide scrolls, or when it's the text that's
     * too tall.
     */
    private fitPictures(): void {
        this.style.removeProperty(FIT_HEIGHT);
        const height = this.clientHeight;
        const fits = () => this.body.offsetHeight <= height;
        const hasPictures = this.querySelector(".cdrm-image, .cdrm-image-carousel") !== null;
        if (height === 0 || this.hasAttribute("data-overflow-y") || fits() || !hasPictures) {
            return;
        }
        const tallest = largestThatFits(SMALLEST_PICTURE, height, (limit) => {
            this.style.setProperty(FIT_HEIGHT, `${limit}px`);
            return fits();
        });
        if (tallest === null) {
            this.style.removeProperty(FIT_HEIGHT);
        } else {
            this.style.setProperty(FIT_HEIGHT, `${tallest}px`);
        }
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
