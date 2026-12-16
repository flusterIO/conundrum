/**
 * `<cdrmx-presentation>`: a slideshow of the `<cdrmx-slide>` elements inside it, on a 16:9 stage
 * that scales to fit, one slide at a time.
 *
 * ```html
 * <cdrmx-presentation id="talk" data-initial-index="0" data-slide-count="2">
 *   <cdrmx-slide data-slide-index="0" data-center>…</cdrmx-slide>
 *   <cdrmx-slide data-slide-index="1">…</cdrmx-slide>
 * </cdrmx-presentation>
 * ```
 *
 * Attributes, from the compiler (`templates/web_components/cdrmx/cdrmx_presentation.html`):
 * - `data-presentation-mode`: the presentation fills the window, and the keymap works without
 *   focusing it first. Set for `.cdrmx` files and notes with `presentationMode: true`.
 * - `data-initial-index`: the slide shown first, from 0.
 * - `data-overflow-x`, `data-overflow-y`: what slides without their own do with content that
 *   doesn't fit (see `<cdrmx-slide>`).
 *
 * In a note, click the presentation (or tab to it) and the keymap in `presentation_controller.ts`
 * moves through it; on a touch screen, swipe. With `data-cdrmx-controls="hidden"` on `<body>`
 * (Fluster's "Slide buttons" setting off) the buttons, counter and progress line are hidden.
 *
 * In presentation mode, `data-cdrmx-slide="3"` on `<body>` shows that slide (from 0): how
 * Fluster's presentation view follows the slide being edited.
 *
 * `goTo(index)`, `next()` and `previous()` move it from script, and it fires `cdrmx-slide-change`
 * (`{ index, count, id }`, bubbling out of shadow roots) whenever the slide shown changes.
 *
 * A link compiled from `[text](slide:my-slide)` goes to the slide with that `id`.
 *
 * The element carries the `cdrmx-presentation` class (the compiler writes it, and the element adds
 * it if it's missing), which `cdrmx_presentation.scss` scopes its rules for the slides' content to.
 */
import { CDRMXPresentationController } from "../../classes/presentation_controller";
import type { CDRMXSlide } from "../cdrmx_slide/cdrmx_slide";
import { PRESENTATION_CSS } from "./presentation_styles";

/** The width of the slides' canvas, in CSS pixels, before it's scaled to the stage. */
const CANVAS_WIDTH = 720;

/** How long the pointer rests, in full-window views, before the controls fade out. */
const IDLE_MS = 2400;

/** The least horizontal travel, in pixels, that counts as a swipe. */
const SWIPE_PX = 48;

/** The `<body>` attribute, and its value, that hides every presentation's controls. */
export const CONTROLS_ATTRIBUTE = "data-cdrmx-controls";
export const CONTROLS_HIDDEN = "hidden";

/**
 * The `<body>` attribute a host sets to a slide's index (from 0) to show that slide in the
 * presentation-mode presentation, such as the slide being edited beside an editor. A
 * presentation rendered again goes to it too, so it can be set before or after the content.
 */
export const SLIDE_ATTRIBUTE = "data-cdrmx-slide";

/** The class on every presentation, which the page's presentation-only styles are scoped to. */
export const PRESENTATION_CLASS = "cdrmx-presentation";

/** The event fired when the slide shown changes. */
export const SLIDE_CHANGE_EVENT = "cdrmx-slide-change";

export interface CDRMXSlideChangeDetail {
    /** The slide shown, from 0. */
    index: number;
    count: number;
    /** The slide's `id`, if it has one. */
    id: string | null;
}

const ICONS = {
    previous: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m15 18-6-6 6-6"/></svg>`,
    next: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="m9 18 6-6-6-6"/></svg>`,
    enterFullscreen: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 3H5a2 2 0 0 0-2 2v3"/><path d="M21 8V5a2 2 0 0 0-2-2h-3"/><path d="M3 16v3a2 2 0 0 0 2 2h3"/><path d="M16 21h3a2 2 0 0 0 2-2v-3"/></svg>`,
    exitFullscreen: `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M8 3v3a2 2 0 0 1-2 2H3"/><path d="M21 8h-3a2 2 0 0 1-2-2V3"/><path d="M3 16h3a2 2 0 0 1 2 2v3"/><path d="M16 21v-3a2 2 0 0 1 2-2h3"/></svg>`,
};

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
        sheet.replaceSync(PRESENTATION_CSS);
        sharedSheet = sheet;
    } catch {
        // No constructable stylesheets (older WebKit): a <style> element instead.
        sharedSheet = null;
    }
    return sharedSheet;
}

/**
 * The slide each presentation was on, by `id`, so a note that's compiled again as it's edited
 * comes back on the same slide rather than the first.
 */
const lastIndex = new Map<string, number>();

/** The presentations in the document, told when `<body>`'s controls attribute changes. */
const connected = new Set<CDRMXPresentation>();
let bodyObserver: MutationObserver | null = null;

/** The slide the host asks for with `data-cdrmx-slide`, or null. */
function hostSlide(): number | null {
    const value = Number.parseInt(document.body?.getAttribute(SLIDE_ATTRIBUTE) ?? "", 10);
    return Number.isFinite(value) ? value : null;
}

function controlsHidden(): boolean {
    return document.body?.getAttribute(CONTROLS_ATTRIBUTE) === CONTROLS_HIDDEN;
}

function watchBody(): void {
    if (bodyObserver || typeof MutationObserver === "undefined" || !document.body) {
        return;
    }
    bodyObserver = new MutationObserver(() => {
        for (const presentation of connected) {
            presentation.syncControls();
            presentation.syncHostSlide();
        }
    });
    bodyObserver.observe(document.body, { attributes: true, attributeFilter: [CONTROLS_ATTRIBUTE, SLIDE_ATTRIBUTE] });
}

let linksHandled = false;

/** Clicks on `[text](slide:id)` links go to that slide, in the presentation holding it. */
function handleSlideLinks(): void {
    if (linksHandled) {
        return;
    }
    linksHandled = true;
    document.addEventListener(
        "click",
        (event) => {
            const anchor = (event.target as Element | null)?.closest?.("cdrmx-slide-link a[href^='#']");
            const id = anchor?.getAttribute("href")?.slice(1);
            if (!id) {
                return;
            }
            const target = document.getElementById(decodeURIComponent(id));
            const slide = target?.closest("cdrmx-slide");
            const presentation = slide?.closest("cdrmx-presentation") as CDRMXPresentation | null | undefined;
            if (!slide || !presentation || typeof presentation.goTo !== "function") {
                return;
            }
            event.preventDefault();
            event.stopPropagation();
            presentation.goToSlide(slide as CDRMXSlide);
            if (anchor && !presentation.contains(anchor)) {
                presentation.scrollIntoView({ block: "nearest", behavior: "smooth" });
            }
            presentation.focus({ preventScroll: true });
        },
        true,
    );
}

/** True for a key press meant for a text field, not the presentation. */
function isTyping(event: KeyboardEvent): boolean {
    const target = event.composedPath()[0] as HTMLElement | undefined;
    if (!target || !(target instanceof HTMLElement)) {
        return false;
    }
    return target.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(target.tagName);
}

export class CDRMXPresentation extends ElementBase {
    static readonly elementName = "cdrmx-presentation";
    static readonly observedAttributes = ["data-presentation-mode"];

    private readonly controller = new CDRMXPresentationController();
    private readonly root: ShadowRoot;
    private readonly viewport: HTMLDivElement;
    private readonly canvas: HTMLDivElement;
    private readonly slideSlot: HTMLSlotElement;
    private readonly empty: HTMLDivElement;
    private readonly progress: HTMLDivElement;
    private readonly bar: HTMLDivElement;
    private readonly count: HTMLSpanElement;
    private readonly current: HTMLSpanElement;
    private readonly total: HTMLSpanElement;
    private readonly previousButton: HTMLButtonElement;
    private readonly nextButton: HTMLButtonElement;
    private readonly fullscreenButton: HTMLButtonElement;

    private slides: CDRMXSlide[] = [];
    private resizeObserver: ResizeObserver | null = null;
    private durationTimer = 0;
    private idleTimer = 0;
    private readyFrame = 0;
    private swipe: { id: number; x: number; y: number } | null = null;
    private hasRendered = false;

    constructor() {
        super();
        this.root = this.attachShadow({ mode: "open" });
        const sheet = styleSheet();
        if (sheet) {
            this.root.adoptedStyleSheets = [sheet];
        } else {
            const style = document.createElement("style");
            style.textContent = PRESENTATION_CSS;
            this.root.append(style);
        }

        this.viewport = this.el("div", "viewport");
        this.viewport.setAttribute("part", "stage");
        this.canvas = this.el("div", "canvas");
        this.slideSlot = document.createElement("slot");
        this.canvas.append(this.slideSlot);
        this.empty = this.el("div", "empty");
        this.empty.textContent = "This presentation has no slides yet.";
        this.empty.hidden = true;
        this.progress = this.el("div", "progress");
        this.viewport.append(this.canvas, this.empty, this.progress);

        this.bar = this.el("div", "bar");
        this.bar.setAttribute("part", "controls");
        this.previousButton = this.button("previous", "Previous slide", ICONS.previous);
        this.nextButton = this.button("next", "Next slide", ICONS.next);
        this.fullscreenButton = this.button("fullscreen", "Full screen", ICONS.enterFullscreen);
        this.count = this.el("span", "count");
        this.count.setAttribute("aria-live", "polite");
        this.current = this.el("span", "current");
        this.total = this.el("span", "total");
        this.count.append(this.current, " / ", this.total);
        this.bar.append(this.previousButton, this.count, this.nextButton, this.el("span", "spacer"), this.fullscreenButton);
        this.root.append(this.viewport, this.bar);

        this.slideSlot.addEventListener("slotchange", () => this.collectSlides());
        this.previousButton.addEventListener("click", () => this.previous());
        this.nextButton.addEventListener("click", () => this.next());
        this.fullscreenButton.addEventListener("click", () => void this.toggleFullscreen());
        this.addEventListener("keydown", (event) => this.onKeyDown(event));
        this.viewport.addEventListener("pointerdown", (event) => this.onPointerDown(event));
        this.viewport.addEventListener("pointerup", (event) => this.onPointerUp(event));
        this.viewport.addEventListener("pointercancel", () => (this.swipe = null));
        this.addEventListener("pointermove", () => this.wake());
    }

    // The slides ---------------------------------------------------------------------------

    /** The slide shown, from 0. Setting it moves there. */
    get index(): number {
        return this.controller.index;
    }

    set index(index: number) {
        this.goTo(index);
    }

    /** The number of slides. */
    get slideCount(): number {
        return this.controller.count;
    }

    /** Whether the presentation fills the window. */
    get presentationMode(): boolean {
        return this.hasAttribute("data-presentation-mode");
    }

    /** Shows slide `index` (from 0), kept inside the slides. */
    goTo(index: number): void {
        const previous = this.controller.index;
        this.controller.goTo(index);
        this.render(previous);
    }

    next(): void {
        this.goTo(this.controller.index + 1);
    }

    previous(): void {
        this.goTo(this.controller.index - 1);
    }

    /** Shows `slide`, if it's one of this presentation's. */
    goToSlide(slide: CDRMXSlide): void {
        const index = this.slides.indexOf(slide);
        if (index >= 0) {
            this.goTo(index);
        }
    }

    // Lifecycle ------------------------------------------------------------------------------

    connectedCallback(): void {
        this.classList.add(PRESENTATION_CLASS);
        if (!this.hasAttribute("tabindex")) {
            this.tabIndex = 0;
        }
        this.setAttribute("role", "region");
        this.setAttribute("aria-roledescription", "presentation");
        if (!this.hasAttribute("aria-label")) {
            this.setAttribute("aria-label", "Presentation");
        }

        connected.add(this);
        watchBody();
        handleSlideLinks();
        this.syncControls();
        this.syncFullscreenButton();

        this.resizeObserver ??= new ResizeObserver(() => this.fit());
        this.resizeObserver.observe(this.viewport);
        document.addEventListener("fullscreenchange", this.onFullscreenChange);
        document.addEventListener("webkitfullscreenchange", this.onFullscreenChange);
        window.addEventListener("keydown", this.onWindowKeyDown);

        this.collectSlides();
        this.fit();
        if (this.presentationMode) {
            this.wake();
        }
        // Show the first slide at once; fade between slides from then on.
        this.readyFrame = requestAnimationFrame(() => {
            this.readyFrame = requestAnimationFrame(() => this.setAttribute("data-ready", ""));
        });
    }

    disconnectedCallback(): void {
        connected.delete(this);
        this.resizeObserver?.disconnect();
        document.removeEventListener("fullscreenchange", this.onFullscreenChange);
        document.removeEventListener("webkitfullscreenchange", this.onFullscreenChange);
        window.removeEventListener("keydown", this.onWindowKeyDown);
        cancelAnimationFrame(this.readyFrame);
        clearTimeout(this.durationTimer);
        clearTimeout(this.idleTimer);
        this.removeAttribute("data-ready");
    }

    attributeChangedCallback(name: string): void {
        if (name === "data-presentation-mode") {
            if (this.presentationMode) {
                this.wake();
            } else {
                clearTimeout(this.idleTimer);
                this.removeAttribute("data-idle");
            }
        }
    }

    /** In presentation mode, shows the slide `<body>`'s `data-cdrmx-slide` asks for. */
    syncHostSlide(): void {
        const asked = hostSlide();
        if (this.presentationMode && asked !== null && asked !== this.controller.index) {
            this.goTo(asked);
        }
    }

    /** Hides or shows the controls, after `<body>`'s controls attribute. */
    syncControls(): void {
        this.toggleAttribute("data-controls-hidden", controlsHidden());
    }

    // Rendering ------------------------------------------------------------------------------

    private collectSlides(): void {
        const slides = this.slideSlot
            .assignedElements()
            .filter((el): el is CDRMXSlide => el.localName === "cdrmx-slide");
        this.slides = slides;
        this.controller.setCount(slides.length);
        const overflowX = this.hasAttribute("data-overflow-x");
        const overflowY = this.hasAttribute("data-overflow-y");
        slides.forEach((slide, i) => {
            slide.setAttribute("role", "group");
            slide.setAttribute("aria-roledescription", "slide");
            slide.setAttribute("aria-label", `${i + 1} of ${slides.length}`);
            if (overflowX && !slide.hasAttribute("data-overflow-x")) {
                slide.setAttribute("data-overflow-x", "");
            }
            if (overflowY && !slide.hasAttribute("data-overflow-y")) {
                slide.setAttribute("data-overflow-y", "");
            }
        });
        if (!this.hasRendered && slides.length > 0) {
            this.hasRendered = true;
            const asked = this.presentationMode ? hostSlide() : null;
            const remembered = this.id ? lastIndex.get(this.id) : undefined;
            const initial = Number.parseInt(this.dataset.initialIndex ?? "0", 10);
            this.controller.goTo(asked ?? remembered ?? (Number.isFinite(initial) ? initial : 0));
        }
        this.render(this.controller.index, false);
    }

    /** Shows the slide the controller is on. `previous` is the slide shown before. */
    private render(previous: number, announce = true): void {
        const { index, count, digits } = this.controller;
        this.slides.forEach((slide, i) => {
            const active = i === index;
            slide.toggleAttribute("data-active", active);
            slide.toggleAttribute("inert", !active);
            slide.setAttribute("aria-hidden", String(!active));
        });

        this.empty.hidden = count > 0;
        this.current.textContent = digits || String(count === 0 ? 0 : index + 1);
        this.total.textContent = String(count);
        this.count.toggleAttribute("data-pending", digits.length > 0);
        this.previousButton.disabled = this.controller.isFirst;
        this.nextButton.disabled = this.controller.isLast;
        this.progress.style.setProperty("--_progress", String(count === 0 ? 0 : this.controller.progress));

        if (this.id) {
            lastIndex.set(this.id, index);
        }
        this.scheduleDuration();
        if (announce && previous !== index) {
            this.dispatchEvent(
                new CustomEvent<CDRMXSlideChangeDetail>(SLIDE_CHANGE_EVENT, {
                    bubbles: true,
                    composed: true,
                    detail: { index, count, id: this.slides[index]?.id || null },
                }),
            );
        }
    }

    /** Scales the canvas to the stage. */
    private fit(): void {
        const width = this.viewport.clientWidth;
        if (width > 0) {
            this.canvas.style.setProperty("--_scale", String(width / CANVAS_WIDTH));
        }
    }

    /** Moves on by itself after the slide's `data-duration`, unless it's the last. */
    private scheduleDuration(): void {
        clearTimeout(this.durationTimer);
        const seconds = this.slides[this.controller.index]?.duration;
        if (!seconds || this.controller.isLast || !this.isConnected) {
            return;
        }
        this.durationTimer = window.setTimeout(() => this.next(), seconds * 1000);
    }

    // Input ----------------------------------------------------------------------------------

    private onKeyDown(event: KeyboardEvent): void {
        if (event.defaultPrevented || isTyping(event)) {
            return;
        }
        this.handleKey(event);
    }

    /** In presentation mode the keymap works wherever focus is on the page. */
    private readonly onWindowKeyDown = (event: KeyboardEvent): void => {
        if (!this.presentationMode || event.defaultPrevented || isTyping(event)) {
            return;
        }
        // Only the first presentation in presentation mode answers.
        const first = document.querySelector("cdrmx-presentation[data-presentation-mode]");
        if (first !== this) {
            return;
        }
        this.handleKey(event);
    };

    private handleKey(event: KeyboardEvent): void {
        const previous = this.controller.index;
        if (!this.controller.handleKey(event)) {
            return;
        }
        event.preventDefault();
        this.render(previous);
        // Someone presenting from the keyboard doesn't need the controls over their slide.
        if (this.isFullWindow()) {
            this.sleep();
        }
    }

    private onPointerDown(event: PointerEvent): void {
        if (event.pointerType === "mouse") {
            return;
        }
        this.swipe = { id: event.pointerId, x: event.clientX, y: event.clientY };
    }

    private onPointerUp(event: PointerEvent): void {
        const start = this.swipe;
        this.swipe = null;
        if (!start || start.id !== event.pointerId) {
            return;
        }
        const dx = event.clientX - start.x;
        const dy = event.clientY - start.y;
        if (Math.abs(dx) < SWIPE_PX || Math.abs(dx) < Math.abs(dy) * 1.5) {
            return;
        }
        if (dx < 0) {
            this.next();
        } else {
            this.previous();
        }
    }

    // Full window ----------------------------------------------------------------------------

    private isFullWindow(): boolean {
        return this.presentationMode || this.hasAttribute("data-fullscreen");
    }

    /** Shows the controls and the pointer, until the pointer rests again. */
    private wake(): void {
        if (!this.isFullWindow()) {
            return;
        }
        this.removeAttribute("data-idle");
        clearTimeout(this.idleTimer);
        this.idleTimer = window.setTimeout(() => {
            if (!this.bar.matches(":hover") && !this.bar.matches(":focus-within")) {
                this.sleep();
            } else {
                this.wake();
            }
        }, IDLE_MS);
    }

    private sleep(): void {
        clearTimeout(this.idleTimer);
        this.setAttribute("data-idle", "");
    }

    /** Enters or leaves fullscreen, where the browser allows it. */
    async toggleFullscreen(): Promise<void> {
        const doc = document as Document & {
            webkitFullscreenElement?: Element | null;
            webkitExitFullscreen?: () => void;
        };
        const el = this as HTMLElement & { webkitRequestFullscreen?: () => void };
        try {
            if ((doc.fullscreenElement ?? doc.webkitFullscreenElement) === this) {
                await (doc.exitFullscreen?.() ?? doc.webkitExitFullscreen?.());
            } else if (el.requestFullscreen) {
                await el.requestFullscreen();
            } else {
                el.webkitRequestFullscreen?.();
            }
        } catch {
            // Refused (no user gesture, or not allowed here): stay as we are.
        }
    }

    private readonly onFullscreenChange = (): void => {
        const doc = document as Document & { webkitFullscreenElement?: Element | null };
        const isFullscreen = (doc.fullscreenElement ?? doc.webkitFullscreenElement) === this;
        this.toggleAttribute("data-fullscreen", isFullscreen);
        this.fullscreenButton.innerHTML = isFullscreen ? ICONS.exitFullscreen : ICONS.enterFullscreen;
        this.fullscreenButton.setAttribute("aria-label", isFullscreen ? "Exit full screen" : "Full screen");
        this.fullscreenButton.title = this.fullscreenButton.getAttribute("aria-label") ?? "";
        if (isFullscreen) {
            this.wake();
        } else if (!this.presentationMode) {
            clearTimeout(this.idleTimer);
            this.removeAttribute("data-idle");
        }
        this.fit();
    };

    private syncFullscreenButton(): void {
        const doc = document as Document & { webkitFullscreenEnabled?: boolean };
        this.fullscreenButton.hidden = !(doc.fullscreenEnabled || doc.webkitFullscreenEnabled);
    }

    // DOM helpers ----------------------------------------------------------------------------

    private el<K extends keyof HTMLElementTagNameMap>(tag: K, className: string): HTMLElementTagNameMap[K] {
        const el = document.createElement(tag);
        el.className = className;
        return el;
    }

    private button(name: string, label: string, icon: string): HTMLButtonElement {
        const button = this.el("button", name);
        button.type = "button";
        button.innerHTML = icon;
        button.setAttribute("aria-label", label);
        button.title = label;
        // A click leaves focus on the presentation, so its keymap keeps working.
        button.addEventListener("mousedown", (event) => event.preventDefault());
        button.addEventListener("click", () => this.focus({ preventScroll: true }));
        return button;
    }
}
