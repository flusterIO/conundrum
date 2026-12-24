/**
 * `<cdrm-image>`: every single image in a note, matching the templates in
 * `conundrum/src/lang/lib/ui/components/media/image`. `![alt](src)`, `<Image>` and `<Paper>` all
 * compile to it, whether the `src` is a web address or a host's asset (`fluster-asset://image/…`).
 * An `<Image>` with a list of them is a `<cdrm-image-carousel>` instead.
 *
 * ```html
 * <cdrm-image style="display:contents"><img class="cdrm-image" src="…" alt="…" /></cdrm-image>
 * ```
 *
 * The `<img>` comes compiled inside and stays in the light DOM, so it shows without this being
 * registered. Clicking it, or Enter or Space when it has focus, opens it over the page.
 */
import { ConundrumImagePopover } from "./cdrm_image_popover";
import { canOpenImages, makeOpenable } from "./openable_image";

/** `HTMLElement`, or a stand-in where there's no DOM (server rendering), so importing is safe. */
const ElementBase: typeof HTMLElement =
    typeof HTMLElement === "undefined"
        ? (class {} as unknown as typeof HTMLElement)
        : HTMLElement;

export class ConundrumImage extends ElementBase {
    static readonly elementName = "cdrm-image";

    private stopOpening: (() => void) | null = null;

    /** The picture itself, and not one in its caption. */
    get image(): HTMLImageElement | null {
        return this.querySelector<HTMLImageElement>(":scope > img");
    }

    connectedCallback(): void {
        const image = this.image;
        if (image && canOpenImages(this)) {
            this.stopOpening = makeOpenable(image, () => this.open());
        }
    }

    disconnectedCallback(): void {
        this.stopOpening?.();
        this.stopOpening = null;
    }

    /** Opens the picture over the page. */
    open(): void {
        const image = this.image;
        if (image) {
            const caption = this.querySelector(":scope > .cdrm-image-caption");
            ConundrumImagePopover.open({ images: [image], index: 0, caption: () => caption });
        }
    }
}
