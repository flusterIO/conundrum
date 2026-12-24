/**
 * The pictures of a `<cdrm-image>` or a `<cdrm-image-carousel>`, open over the page as large as fits.
 * A picture grows out of its place in the note, and goes back to it when it's closed.
 */
import { ARROWS_HTML, CLOSE_ICON, prefersReducedMotion, updateArrows } from "./glass_styles";
import { type Box, clampIndex, drawnBox, isInWindow, transformOnto } from "./image_geometry";
import { IMAGE_POPOVER_CSS } from "./image_popover_styles";

const OPEN_MS = 300;
const CLOSE_MS = 220;
const CHANGE_MS = 200;
const EASING = "cubic-bezier(0.2, 0.8, 0.2, 1)";
/** For a picture with no place in the window to grow from. */
const SMALL = "scale(0.9)";

export interface ImageGallery {
    /** The pictures in the page, in order. */
    images: HTMLImageElement[];
    /** The one to open. */
    index: number;
    caption(index: number): Element | null;
    /** The reader moved to another picture. */
    onMove?(index: number): void;
}

/** `HTMLElement`, or a stand-in where there's no DOM (server rendering), so importing is safe. */
const ElementBase: typeof HTMLElement =
    typeof HTMLElement === "undefined"
        ? (class {} as unknown as typeof HTMLElement)
        : HTMLElement;

/** Shows one image at a time. It's in the page only while it's open. */
export class ConundrumImagePopover extends ElementBase {
    static readonly elementName = "cdrm-image-popover";

    private gallery!: ImageGallery;
    private index = 0;
    private dialog!: HTMLDialogElement;
    private image!: HTMLImageElement;
    private opening: Animation | null = null;
    private closing = false;

    static open(gallery: ImageGallery): void {
        if (document.querySelector(ConundrumImagePopover.elementName) || !gallery.images[gallery.index]) {
            return;
        }
        const popover = document.createElement(ConundrumImagePopover.elementName) as ConundrumImagePopover;
        document.body.append(popover);
        popover.show(gallery);
    }

    private get source(): HTMLImageElement {
        return this.gallery.images[this.index]!;
    }

    private show(gallery: ImageGallery): void {
        this.gallery = gallery;
        this.index = gallery.index;
        const root = this.attachShadow({ mode: "open" });
        root.innerHTML = `<style>${IMAGE_POPOVER_CSS}</style>
<dialog>
    <img>
    <div class="caption" hidden><slot></slot></div>
    ${gallery.images.length > 1 ? ARROWS_HTML : ""}
    <button type="button" class="glass round close" autofocus aria-label="Close">${CLOSE_ICON}</button>
</dialog>`;
        this.dialog = root.querySelector("dialog")!;
        this.image = root.querySelector("img")!;

        this.dialog.addEventListener("click", (event) => this.onClick(event));
        this.dialog.addEventListener("keydown", (event) => this.onKeyDown(event));
        // Escape. A second one closes it without waiting for the animation.
        this.dialog.addEventListener("cancel", (event) => {
            if (!this.closing) {
                event.preventDefault();
                void this.close();
            }
        });
        this.dialog.addEventListener("close", () => this.remove());
        this.dialog.showModal();
        void this.showImage(() => {
            this.opening = this.animateImage(
                [{ transform: this.transformOntoSource() }, { transform: "none" }],
                OPEN_MS,
            );
        });
    }

    private onClick(event: MouseEvent): void {
        const target = event.composedPath()[0];
        const arrow = target instanceof Element ? target.closest(".arrow") : null;
        if (arrow) {
            this.move(arrow.classList.contains("next") ? 1 : -1);
            return;
        }
        // Links in a caption leave for somewhere else; anything but the caption closes.
        if (!(target instanceof Element) || !isInCaption(this, target) || target.closest("a[href]")) {
            void this.close();
        }
    }

    private onKeyDown(event: KeyboardEvent): void {
        // A carousel or a presentation behind this has arrow keys of its own.
        event.stopPropagation();
        if (event.key === "ArrowRight" || event.key === "ArrowLeft") {
            event.preventDefault();
            this.move(event.key === "ArrowRight" ? 1 : -1);
        }
    }

    private move(direction: 1 | -1): void {
        const index = clampIndex(this.index + direction, this.gallery.images.length);
        if (index === this.index || this.closing) {
            return;
        }
        this.index = index;
        this.gallery.onMove?.(index);
        this.opening?.cancel();
        this.opening = null;
        void this.showImage(() => {
            this.animateImage(
                [
                    { opacity: 0, transform: `translateX(${direction * 2.5}rem)` },
                    { opacity: 1, transform: "none" },
                ],
                CHANGE_MS,
            );
        });
    }

    /** Puts the current picture and its caption in place, then calls `enter` once it has a size. */
    private async showImage(enter: () => void): Promise<void> {
        const { index, source, image } = this;
        this.dialog.setAttribute("aria-label", source.alt || "Image");
        updateArrows(this.dialog, index, this.gallery.images.length);
        this.showCaption(this.gallery.caption(index));

        image.style.visibility = "hidden";
        image.alt = source.alt;
        image.src = source.currentSrc || source.src;
        // A small picture the note enlarges shouldn't shrink when it's opened. The height is limited
        // too, so a tall one keeps its shape.
        const drawn = drawnSource(source);
        const ratio = source.naturalWidth / source.naturalHeight;
        image.style.minWidth = drawn ? `min(100%, ${Math.round(drawn.width)}px, ${60 * ratio}vh)` : "";

        // The page has it already, so this is only a moment.
        await image.decode().catch(() => undefined);
        if (this.index !== index || !this.isConnected) {
            return;
        }
        image.style.visibility = "";
        if (!this.closing && !prefersReducedMotion()) {
            enter();
        }
    }

    private showCaption(caption: Element | null): void {
        const box = this.dialog.querySelector<HTMLElement>(".caption")!;
        box.hidden = !caption;
        if (!caption) {
            this.replaceChildren();
            return;
        }
        // Kept outside the shadow root, so the page's styles reach its math and links.
        const copy = document.createElement("div");
        copy.innerHTML = caption.innerHTML;
        copy.querySelectorAll("[id]").forEach((element) => element.removeAttribute("id"));
        this.replaceChildren(copy);
        box.scrollTop = 0;
    }

    private async close(): Promise<void> {
        if (this.closing) {
            return;
        }
        this.closing = true;
        if (!prefersReducedMotion()) {
            this.dialog.classList.add("closing");
            let shrinking = this.opening;
            if (shrinking?.playState === "running") {
                shrinking.reverse();
            } else {
                shrinking = this.animateImage(
                    [{ transform: "none" }, { transform: this.transformOntoSource() }],
                    CLOSE_MS,
                );
            }
            // A window in the background may never finish an animation.
            const giveUp = new Promise((resolve) => setTimeout(resolve, OPEN_MS + 100));
            await Promise.race([shrinking.finished.catch(() => undefined), giveUp]);
        }
        this.dialog.close();
    }

    private animateImage(keyframes: Keyframe[], duration: number): Animation {
        return this.image.animate(keyframes, { duration, easing: EASING, fill: this.closing ? "forwards" : "none" });
    }

    /** What makes the open picture cover the one in the page. */
    private transformOntoSource(): string {
        const from = drawnSource(this.source);
        const to = this.image.getBoundingClientRect();
        if (!from || to.width === 0 || !isInWindow(from, window.innerWidth, window.innerHeight)) {
            return SMALL;
        }
        return transformOnto(from, to);
    }
}

function drawnSource(source: HTMLImageElement): Box | null {
    const cover = getComputedStyle(source).objectFit === "cover";
    return drawnBox(source.getBoundingClientRect(), source.naturalWidth / source.naturalHeight, cover);
}

function isInCaption(popover: HTMLElement, target: Element): boolean {
    return (popover !== target && popover.contains(target)) || target.closest(".caption") !== null;
}
