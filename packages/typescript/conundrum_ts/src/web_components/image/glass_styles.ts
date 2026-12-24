/** The glass controls of the carousel and the popover, after the carousel on flusterapp.com. */
export const GLASS_CSS = /* css */ `
.glass {
    box-sizing: border-box;
    border: 0;
    padding: 0;
    /* Dark enough for white icons to show over a white picture. */
    background: rgb(0 0 0 / 0.32);
    color: rgb(255 255 255 / 0.92);
    -webkit-backdrop-filter: blur(16px) saturate(1.4);
    backdrop-filter: blur(16px) saturate(1.4);
    box-shadow:
        inset 1.5px 1.5px 2px rgb(255 255 255 / 0.35),
        inset -1.5px -1.5px 2px rgb(255 255 255 / 0.35),
        0 4px 4px rgb(0 0 0 / 0.15),
        0 0 12px rgb(0 0 0 / 0.08);
    cursor: pointer;
}

.glass:focus-visible {
    outline: 2px solid hsl(var(--ring, 221.2 83.2% 53.3%));
    outline-offset: 2px;
}

.round {
    display: grid;
    place-items: center;
    width: 2.5rem;
    height: 2.5rem;
    border-radius: 999px;
    opacity: 0.8;
    transition: transform 160ms ease, opacity 160ms ease;
}

.round svg {
    width: 1.25rem;
    height: 1.25rem;
}

.arrow {
    position: absolute;
    top: 50%;
    z-index: 1;
    translate: 0 -50%;
}

.previous {
    left: 1rem;
}

.next {
    right: 1rem;
}

.round[aria-disabled="true"] {
    opacity: 0.3;
    cursor: default;
}

@media (hover: hover) {
    .round:not([aria-disabled="true"]):hover {
        opacity: 1;
        transform: scale(1.1);
    }
}

@media (prefers-reduced-motion: reduce) {
    .round {
        transition: none;
    }
}
`;

const icon = (path: string) =>
    `<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">${path}</svg>`;

export const CLOSE_ICON = icon(`<path d="M18 6 6 18"/><path d="m6 6 12 12"/>`);

/**
 * The arrows. At either end one is `aria-disabled` and not `disabled`, which would lose the focus,
 * and the arrow keys with it.
 */
export const ARROWS_HTML = `
<button type="button" class="glass round arrow previous" aria-label="Previous image">${icon(`<path d="m15 18-6-6 6-6"/>`)}</button>
<button type="button" class="glass round arrow next" aria-label="Next image">${icon(`<path d="m9 18 6-6-6-6"/>`)}</button>`;

/** Dims the arrow that has nowhere to go. */
export function updateArrows(root: ParentNode, index: number, count: number): void {
    root.querySelector(".previous")?.setAttribute("aria-disabled", String(index <= 0));
    root.querySelector(".next")?.setAttribute("aria-disabled", String(index >= count - 1));
}

export function prefersReducedMotion(): boolean {
    return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}
