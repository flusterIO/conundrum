/**
 * `<cdrm-image-carousel>`: an `<Image>` whose `src` is a list, matching
 * `conundrum/src/lang/lib/ui/components/media/image/image_carousel_html_templ.rs`.
 *
 * ```html
 * <cdrm-image-carousel style="--cdrm-carousel-height:min(288px,90vh)" data-cover>
 *     <img src="…" alt="…" /><img src="…" alt="…" />
 *     <span slot="caption">…</span><span slot="caption">…</span>
 * </cdrm-image-carousel>
 * ```
 *
 * There's one caption for every picture, or one for each. Everything stays in the light DOM, so it
 * all shows without this being registered. The pictures are in a row that scrolls, so swiping is
 * the browser's own. Clicking one opens it over the page, where the arrows work too.
 */
import { ConundrumImagePopover } from "../cdrm_image_popover";
import { ARROWS_HTML, prefersReducedMotion, updateArrows } from "../glass_styles";
import { clampIndex, slideAt } from "../image_geometry";
import { canOpenImages, makeOpenable } from "../openable_image";
import { IMAGE_CAROUSEL_CSS } from "./image_carousel_styles";

/** More than this many dots is a number instead: `3 / 20`. */
const MOST_DOTS = 12;
/** How long after the last scroll event the row counts as still. */
const SETTLED_MS = 120;

/** `HTMLElement`, or a stand-in where there's no DOM (server rendering), so importing is safe. */
const ElementBase: typeof HTMLElement =
    typeof HTMLElement === "undefined"
        ? (class {} as unknown as typeof HTMLElement)
        : HTMLElement;

export class ConundrumImageCarousel extends ElementBase {
    static readonly elementName = "cdrm-image-carousel";

    private readonly frame: HTMLElement;
    private readonly track: HTMLElement;
    private readonly dots: HTMLElement;
    private images: HTMLImageElement[] = [];
    private captions: Element[] = [];
    private current = 0;
    /** True while an arrow, dot or key scrolls the row, passing slides that aren't the one chosen. */
    private isMoving = false;
    private settled: ReturnType<typeof setTimeout> | undefined;
    private resizes: ResizeObserver | null = null;
    private cleanups: (() => void)[] = [];

    constructor() {
        super();
        const root = this.attachShadow({ mode: "open" });
        root.innerHTML = `<style>${IMAGE_CAROUSEL_CSS}</style>
<div class="frame">
    <div class="track"><slot></slot></div>
    ${ARROWS_HTML}
    <div class="dots"></div>
</div>
<div class="captions" aria-live="polite"><slot name="caption"></slot></div>`;
        this.frame = root.querySelector(".frame")!;
        this.track = root.querySelector(".track")!;
        this.dots = root.querySelector(".dots")!;

        root.querySelector(".previous")!.addEventListener("click", () => this.goTo(this.current - 1));
        root.querySelector(".next")!.addEventListener("click", () => this.goTo(this.current + 1));
        root.addEventListener("slotchange", () => this.collect());
        this.track.addEventListener("scroll", () => this.onScroll(), { passive: true });
        this.addEventListener("keydown", (event) => this.onKeyDown(event));
        // A presentation around this would take a swipe as its own.
        this.frame.addEventListener("pointerdown", (event) => event.stopPropagation());
    }

    connectedCallback(): void {
        this.setAttribute("role", "group");
        this.setAttribute("aria-roledescription", "carousel");
        this.collect();
        // Slides are as wide as the frame, so a new width moves the row off the current one.
        this.resizes = new ResizeObserver(() => this.scrollToCurrent("instant"));
        this.resizes.observe(this.track);
    }

    disconnectedCallback(): void {
        this.resizes?.disconnect();
        this.resizes = null;
        clearTimeout(this.settled);
        this.isMoving = false;
        this.cleanUp();
    }

    /** The picture shown, from 0. */
    get index(): number {
        return this.current;
    }

    goTo(index: number, behavior: ScrollBehavior = "smooth"): void {
        const next = clampIndex(index, this.images.length);
        if (this.images.length === 0 || next === this.current) {
            return;
        }
        this.current = next;
        this.update();
        this.scrollToCurrent(prefersReducedMotion() ? "instant" : behavior);
    }

    /** Opens the current picture over the page. Moving there moves this too. */
    open(): void {
        ConundrumImagePopover.open({
            images: this.images,
            index: this.current,
            caption: (index) => this.captionFor(index),
            onMove: (index) => this.goTo(index, "instant"),
        });
    }

    private captionFor(index: number): Element | null {
        return (this.captions.length === 1 ? this.captions[0] : this.captions[index]) ?? null;
    }

    private cleanUp(): void {
        this.cleanups.forEach((cleanup) => cleanup());
        this.cleanups = [];
    }

    /** Reads the pictures and captions, which can arrive after the element does. */
    private collect(): void {
        this.cleanUp();
        this.images = [...this.querySelectorAll<HTMLImageElement>(":scope > img")];
        this.captions = [...this.querySelectorAll(":scope > [slot='caption']")];
        this.current = clampIndex(this.current, Math.max(1, this.images.length));
        if (canOpenImages(this)) {
            this.cleanups = this.images.map((image, index) =>
                makeOpenable(image, () => {
                    this.goTo(index, "instant");
                    this.open();
                }),
            );
        }
        this.drawDots();
        this.update();
    }

    private drawDots(): void {
        if (this.images.length > MOST_DOTS) {
            const count = document.createElement("span");
            count.className = "glass count";
            this.dots.replaceChildren(count);
            return;
        }
        this.dots.replaceChildren(
            ...this.images.map((_, index) => {
                const dot = document.createElement("button");
                dot.type = "button";
                dot.className = "dot";
                dot.setAttribute("aria-label", `Image ${index + 1} of ${this.images.length}`);
                const mark = document.createElement("span");
                mark.className = "glass";
                dot.append(mark);
                dot.addEventListener("click", () => this.goTo(index));
                return dot;
            }),
        );
    }

    /** Shows which picture is the current one. */
    private update(): void {
        updateArrows(this.frame, this.current, this.images.length);
        const count = this.dots.querySelector(".count");
        if (count) {
            count.textContent = `${this.current + 1} / ${this.images.length}`;
        }
        this.dots.querySelectorAll(".dot").forEach((dot, index) => {
            dot.setAttribute("aria-current", String(index === this.current));
        });
        const active = this.captionFor(this.current);
        this.captions.forEach((caption) => caption.toggleAttribute("data-active", caption === active));
    }

    private scrollToCurrent(behavior: ScrollBehavior): void {
        const left = this.current * this.track.clientWidth;
        if (Math.abs(this.track.scrollLeft - left) < 1) {
            return;
        }
        this.isMoving = true;
        this.waitUntilSettled();
        this.track.scrollTo({ left, behavior });
    }

    private onScroll(): void {
        this.waitUntilSettled();
        if (!this.isMoving) {
            this.readScroll();
        }
    }

    private waitUntilSettled(): void {
        clearTimeout(this.settled);
        this.settled = setTimeout(() => {
            this.isMoving = false;
            // A swipe may have interrupted the move.
            this.readScroll();
        }, SETTLED_MS);
    }

    private readScroll(): void {
        const index = slideAt(this.track.scrollLeft, this.track.clientWidth, this.images.length);
        if (this.track.clientWidth > 0 && index !== this.current) {
            this.current = index;
            this.update();
        }
    }

    private onKeyDown(event: KeyboardEvent): void {
        if ((event.key !== "ArrowLeft" && event.key !== "ArrowRight") || event.metaKey || event.ctrlKey || event.altKey) {
            return;
        }
        // Not the row's own scrolling, nor the next slide of a presentation, even at either end.
        event.preventDefault();
        event.stopPropagation();
        this.goTo(this.current + (event.key === "ArrowRight" ? 1 : -1));
    }
}
