/**
 * `<cdrm-image>`: every image in a note, matching the templates in
 * `conundrum/src/lang/lib/ui/components/media/image`. `![alt](src)`, `<Image>` and `<Paper>` all
 * compile to it, whether the `src` is a web address or a host's asset (`fluster-asset://image/…`).
 *
 * ```html
 * <cdrm-image style="display:contents"><img class="cdrm-image" src="…" alt="…" /></cdrm-image>
 * ```
 *
 * The `<img>` comes compiled inside and stays in the light DOM, so it shows without this being
 * registered. Clicking it, or Enter or Space when it has focus, opens it over the page.
 */
import { ConundrumImagePopover } from "./cdrm_image_popover";

/** Things that already do something when clicked, like a link or a Kanban card, keep doing that. */
const CLICKABLE_SELECTOR = "a[href], button, summary, [role='button']";

/** `HTMLElement`, or a stand-in where there's no DOM (server rendering), so importing is safe. */
const ElementBase: typeof HTMLElement =
    typeof HTMLElement === "undefined"
        ? (class {} as unknown as typeof HTMLElement)
        : HTMLElement;

export class ConundrumImage extends ElementBase {
    static readonly elementName = "cdrm-image";

    /** The picture itself, and not one in its caption. */
    get image(): HTMLImageElement | null {
        return this.querySelector<HTMLImageElement>(":scope > img");
    }

    connectedCallback(): void {
        const image = this.image;
        if (!image || this.parentElement?.closest(CLICKABLE_SELECTOR)) {
            return;
        }
        image.style.cursor = "zoom-in";
        image.tabIndex = 0;
        image.setAttribute("role", "button");
        image.setAttribute("aria-label", image.alt ? `Open image: ${image.alt}` : "Open image");
        image.addEventListener("click", this.onClick);
        image.addEventListener("keydown", this.onKeyDown);
    }

    disconnectedCallback(): void {
        this.image?.removeEventListener("click", this.onClick);
        this.image?.removeEventListener("keydown", this.onKeyDown);
    }

    /** Opens the picture over the page. One that didn't load has nothing to show. */
    open(): void {
        const image = this.image;
        if (image && !(image.complete && image.naturalWidth === 0)) {
            ConundrumImagePopover.open(image);
        }
    }

    private readonly onClick = (event: MouseEvent): void => {
        if (!event.metaKey && !event.ctrlKey && !event.shiftKey) {
            this.open();
        }
    };

    private readonly onKeyDown = (event: KeyboardEvent): void => {
        if (event.key !== "Enter" && event.key !== " ") {
            return;
        }
        // Space would scroll the page, or move a presentation on.
        event.preventDefault();
        this.open();
    };
}
