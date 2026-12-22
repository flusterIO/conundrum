/**
 * Clicking an image in a note opens it over the page, as large as fits.
 *
 * Every image comes from Conundrum's image template, whether its `src` is a web address or a host's
 * asset (`fluster-asset://image/…`), and `<Paper>` uses it too, so one listener on the document
 * covers them all, including notes compiled after it was added.
 */
import { IMAGE_POPOVER_CSS } from "./image_popover_styles";

const IMAGE_SELECTOR = "img.cdrm-image";

/** Things that already do something when clicked, like a link or a Kanban card, keep doing that. */
const CLICKABLE_SELECTOR = "a[href], button, summary, [role='button']";

const CLOSE_ICON = `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>`;

/** `HTMLElement`, or a stand-in where there's no DOM (server rendering), so importing is safe. */
const ElementBase: typeof HTMLElement =
    typeof HTMLElement === "undefined"
        ? (class {} as unknown as typeof HTMLElement)
        : HTMLElement;

/** Shows one image. It's in the page only while it's open. */
export class ConundrumImagePopover extends ElementBase {
    static readonly elementName = "cdrm-image-popover";

    static open(source: HTMLImageElement): void {
        if (document.querySelector(ConundrumImagePopover.elementName)) {
            return;
        }
        const popover = document.createElement(ConundrumImagePopover.elementName) as ConundrumImagePopover;
        document.body.append(popover);
        popover.show(source);
    }

    private show(source: HTMLImageElement): void {
        const root = this.attachShadow({ mode: "open" });
        root.innerHTML = `<style>${IMAGE_POPOVER_CSS}</style>
<dialog>
    <img>
    <div class="caption" hidden><slot></slot></div>
    <button type="button" aria-label="Close">${CLOSE_ICON}</button>
</dialog>`;
        const dialog = root.querySelector("dialog")!;
        const image = root.querySelector("img")!;
        dialog.setAttribute("aria-label", source.alt || "Image");
        image.alt = source.alt;
        image.src = source.currentSrc || source.src;
        // A small picture the note enlarges shouldn't shrink when it's opened. The height is limited
        // too, so a tall one keeps its shape.
        const box = source.getBoundingClientRect();
        const ratio = source.naturalWidth / source.naturalHeight;
        if (Number.isFinite(ratio)) {
            const drawnWidth = Math.round(Math.min(box.width, box.height * ratio));
            image.style.minWidth = `min(100%, ${drawnWidth}px, ${60 * ratio}vh)`;
        }

        const caption = source
            .closest(".cdrm-image-figure")
            ?.querySelector(":scope > .cdrm-image-caption");
        if (caption) {
            // Kept outside the shadow root, so the page's styles reach its math and links.
            const copy = document.createElement("div");
            copy.innerHTML = caption.innerHTML;
            copy.querySelectorAll("[id]").forEach((element) => element.removeAttribute("id"));
            this.append(copy);
            root.querySelector<HTMLElement>(".caption")!.hidden = false;
        }

        dialog.addEventListener("click", (event) => {
            const target = event.composedPath()[0];
            // Links in a caption leave for somewhere else; anything but the caption closes.
            if (!(target instanceof Element) || !isInCaption(this, target) || target.closest("a[href]")) {
                dialog.close();
            }
        });
        // A presentation behind this listens for arrow keys on the window.
        dialog.addEventListener("keydown", (event) => event.stopPropagation());
        dialog.addEventListener("close", () => this.remove());
        dialog.showModal();
    }
}

function isInCaption(popover: HTMLElement, target: Element): boolean {
    return (popover !== target && popover.contains(target)) || target.closest(".caption") !== null;
}

function imageToOpen(event: Event): HTMLImageElement | null {
    const target = event.target;
    if (event.defaultPrevented || !(target instanceof HTMLImageElement) || !opens(target)) {
        return null;
    }
    // One that didn't load has nothing to show.
    return target.complete && target.naturalWidth === 0 ? null : target;
}

function opens(image: HTMLImageElement): boolean {
    return image.matches(IMAGE_SELECTOR) && !image.parentElement?.closest(CLICKABLE_SELECTOR);
}

let installed = false;

/** Opens images when they're clicked. Safe to call more than once, and without a DOM. */
export function installImagePopover(): void {
    if (installed || typeof document === "undefined") {
        return;
    }
    installed = true;
    const style = document.createElement("style");
    style.textContent = `${IMAGE_SELECTOR}:not(:is(${CLICKABLE_SELECTOR}) *) { cursor: zoom-in; }`;
    document.head.append(style);

    document.addEventListener("click", (event) => {
        const image = event.metaKey || event.ctrlKey || event.shiftKey ? null : imageToOpen(event);
        if (image) {
            ConundrumImagePopover.open(image);
        }
    });
    document.addEventListener("keydown", (event) => {
        const image = event.key === "Enter" || event.key === " " ? imageToOpen(event) : null;
        if (image) {
            // Space would scroll the page.
            event.preventDefault();
            ConundrumImagePopover.open(image);
        }
    });
}

/** Lets the keyboard and screen readers reach the images that open. */
export function onImagesLoad(): void {
    document.querySelectorAll<HTMLImageElement>(IMAGE_SELECTOR).forEach((image) => {
        if (opens(image)) {
            image.tabIndex = 0;
            image.setAttribute("role", "button");
            image.setAttribute("aria-label", image.alt ? `Open image: ${image.alt}` : "Open image");
        }
    });
}
