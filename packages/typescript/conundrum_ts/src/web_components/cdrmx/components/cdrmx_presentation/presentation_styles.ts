/**
 * `<cdrmx-presentation>`'s styles, scoped to its shadow root.
 *
 * In a note the presentation is a framed 16:9 stage with a quiet row of controls under it. In
 * presentation mode (`data-presentation-mode`) or fullscreen it fills the window: the stage is
 * as large as fits, letterboxed on the page's background, and the controls float over its foot
 * and fade out while the pointer rests.
 *
 * Colors come from the page's theme variables (HSL triplets), with Conundrum's light theme as the
 * fallback. Rules are mixed from the foreground into the card color, like `<cdrm-table>`'s, so
 * they show in dark themes whose `--border` matches their `--card`.
 */
export const PRESENTATION_CSS = /* css */ `
:host {
    --_bg: hsl(var(--background, 0 0% 100%));
    --_card: hsl(var(--card, 0 0% 100%));
    --_fg: hsl(var(--foreground, 222.2 84% 4.9%));
    --_muted-fg: hsl(var(--muted-foreground, 215.4 16.3% 46.9%));
    --_primary: hsl(var(--primary, 222.2 47.4% 11.2%));
    --_ring: hsl(var(--ring, 221.2 83.2% 53.3%));
    --_radius: var(--radius-lg, 0.5rem);
    --_line: color-mix(in srgb, var(--_fg) 11%, var(--_card));
    --_line-strong: color-mix(in srgb, var(--_fg) 24%, var(--_card));
    --_hover: color-mix(in srgb, var(--_fg) 7%, transparent);
    --_ease: cubic-bezier(0.2, 0, 0, 1);

    display: block;
    margin-block: 1.5rem;
    color: var(--_fg);
    font: inherit;
    outline: none;
    -webkit-tap-highlight-color: transparent;
}

/* The first slide appears at once; slides fade into one another after that. */
:host(:not([data-ready])) {
    --cdrmx-slide-fade: 0ms;
}

:host([hidden]),
[hidden] {
    display: none !important;
}

* {
    box-sizing: border-box;
}

/* The stage ---------------------------------------------------------------------------- */

.viewport {
    position: relative;
    width: 100%;
    aspect-ratio: 16 / 9;
    overflow: hidden;
    isolation: isolate;
    border: 1px solid var(--_line);
    border-radius: calc(var(--_radius) + 0.25rem);
    background: var(--_card);
    transition: border-color 160ms var(--_ease);
}

/* After a click the keymap works; the frame darkens to say so. */
:host(:focus-within) .viewport {
    border-color: var(--_line-strong);
}

:host(:focus-visible) .viewport {
    outline: 2px solid var(--_ring);
    outline-offset: 3px;
}

/* The slides' canvas: a fixed size, scaled to the viewport, so a slide looks the same at any size. */
.canvas {
    position: absolute;
    top: 0;
    left: 0;
    width: 720px;
    height: 405px;
    transform-origin: 0 0;
    transform: scale(var(--_scale, 1));
}

.progress {
    position: absolute;
    inset: auto 0 0 0;
    z-index: 1;
    height: 2px;
    background: var(--_primary);
    opacity: 0.85;
    transform-origin: left center;
    transform: scaleX(var(--_progress, 0));
    transition: transform 320ms var(--_ease);
    pointer-events: none;
}

.empty {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    color: var(--_muted-fg);
    font-size: 0.875rem;
}

/* The controls -------------------------------------------------------------------------- */

.bar {
    display: flex;
    align-items: center;
    gap: 0.125rem;
    margin-top: 0.5rem;
    color: var(--_muted-fg);
    font-size: 0.8125rem;
    line-height: 1;
    user-select: none;
    -webkit-user-select: none;
}

.spacer {
    flex: 1;
}

button {
    appearance: none;
    display: inline-grid;
    place-items: center;
    width: 2rem;
    height: 2rem;
    padding: 0;
    border: 0;
    border-radius: 0.5rem;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
    transition:
        background-color 120ms var(--_ease),
        color 120ms var(--_ease);
}

button:hover:not(:disabled) {
    background: var(--_hover);
    color: var(--_fg);
}

button:active:not(:disabled) {
    background: color-mix(in srgb, var(--_fg) 11%, transparent);
}

button:disabled {
    opacity: 0.35;
    cursor: default;
}

button:focus-visible {
    outline: 2px solid var(--_ring);
    outline-offset: 1px;
}

button svg {
    width: 1rem;
    height: 1rem;
}

.count {
    min-width: 3.5rem;
    padding-inline: 0.375rem;
    text-align: center;
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
}

.current {
    color: var(--_fg);
    font-weight: 550;
}

/* A slide number being typed, before Enter. */
.count[data-pending] .current {
    color: var(--_ring);
    text-decoration: underline 1.5px;
    text-underline-offset: 3px;
}

/* Buttons off (Fluster's "Slide buttons" setting): the keymap and swipes only. */
:host([data-controls-hidden]) .bar,
:host([data-controls-hidden]) .progress {
    display: none;
}

/* Presentation mode and fullscreen: the window is the stage --------------------------------- */

:host([data-presentation-mode]),
:host([data-fullscreen]) {
    position: fixed;
    inset: 0;
    z-index: 2147483000;
    margin: 0;
    display: grid;
    place-items: center;
    background: var(--_bg);
}

:host([data-fullscreen]) {
    /* The element itself fills the screen; drop the browser's own backdrop color. */
    width: 100%;
    height: 100%;
}

:host([data-presentation-mode]) .viewport,
:host([data-fullscreen]) .viewport {
    width: min(100vw, calc(100vh * 16 / 9));
    max-height: 100vh;
    border: 0;
    border-radius: 0;
}

:host([data-presentation-mode]:focus-within) .viewport,
:host([data-fullscreen]:focus-within) .viewport {
    border: 0;
}

:host([data-presentation-mode]:focus-visible) .viewport,
:host([data-fullscreen]:focus-visible) .viewport {
    outline: none;
}

:host([data-presentation-mode]) .bar,
:host([data-fullscreen]) .bar {
    position: fixed;
    left: 50%;
    bottom: max(1.25rem, env(safe-area-inset-bottom));
    z-index: 2;
    margin: 0;
    padding: 0.25rem;
    gap: 0.125rem;
    border: 1px solid var(--_line);
    border-radius: 999px;
    background: color-mix(in srgb, var(--_card) 84%, transparent);
    -webkit-backdrop-filter: blur(14px) saturate(1.4);
    backdrop-filter: blur(14px) saturate(1.4);
    transform: translateX(-50%);
    transition:
        opacity 260ms var(--_ease),
        transform 260ms var(--_ease);
}

:host([data-presentation-mode]) button,
:host([data-fullscreen]) button {
    border-radius: 999px;
}

:host([data-presentation-mode]) .spacer,
:host([data-fullscreen]) .spacer {
    flex: 0 0 1px;
    align-self: stretch;
    margin: 0.375rem 0.25rem;
    background: var(--_line);
}

/* While the pointer rests, the controls and the pointer step aside. */
:host([data-idle]) {
    cursor: none;
}

:host([data-idle]) .bar {
    opacity: 0;
    transform: translate(-50%, 0.5rem);
    pointer-events: none;
}

@media (prefers-reduced-motion: reduce) {
    .viewport,
    .progress,
    .bar,
    button {
        transition: none !important;
    }
}
`;
