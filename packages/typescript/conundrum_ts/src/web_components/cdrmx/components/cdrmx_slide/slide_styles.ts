/**
 * `<cdrmx-slide>`'s styles, scoped to its shadow root. The slide fills its presentation's stage, a
 * fixed 720 × 405 canvas the presentation scales to fit, so sizes here are in canvas pixels.
 *
 * The content flows as a document does, so a sidebar or a floated picture sits beside the text;
 * a centered slide (`data-center`) stacks its content in a centered column instead. The padding
 * comes from `--cdrmx-slide-padding-y` and `--cdrmx-slide-padding-x`, which
 * `cdrmx_presentation.scss` sets and measures slide-sized media against.
 *
 * Colors come from the theme variables (HSL triplets) on the slide itself, so a slide with
 * `class="dark"` or `class="light"` takes that scheme's colors through the page's own theme rules.
 */
export const SLIDE_CSS = /* css */ `
:host {
    position: absolute;
    inset: 0;
    display: block;
    box-sizing: border-box;
    overflow: hidden;
    background: hsl(var(--card, 0 0% 100%));
    color: hsl(var(--card-foreground, var(--foreground, 222.2 84% 4.9%)));
    opacity: 0;
    visibility: hidden;
    /* The presentation sets the fade to 0 for the first slide it shows. */
    transition:
        opacity var(--cdrmx-slide-fade, 220ms) cubic-bezier(0.2, 0, 0, 1),
        visibility 0s linear var(--cdrmx-slide-fade, 220ms);
}

:host([data-active]) {
    opacity: 1;
    visibility: visible;
    transition:
        opacity var(--cdrmx-slide-fade, 220ms) cubic-bezier(0.2, 0, 0, 1),
        visibility 0s;
}

:host([hidden]) {
    display: none;
}

.body {
    box-sizing: border-box;
    /* A block of its own, so floats stay inside it and margins don't leave it. */
    display: flow-root;
    min-height: 100%;
    padding: var(--cdrmx-slide-padding-y, 40px) var(--cdrmx-slide-padding-x, 52px);
}

:host([data-overflow-y]) {
    overflow-y: auto;
}

:host([data-overflow-x]) {
    overflow-x: auto;
}

:host([data-center]) .body {
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    text-align: center;
}

/* The page's prose rules space blocks for a document; on a slide, the frame does that. */
::slotted(:first-child) {
    margin-top: 0 !important;
}

::slotted(:last-child) {
    margin-bottom: 0 !important;
}

@media (prefers-reduced-motion: reduce) {
    :host,
    :host([data-active]) {
        transition: none;
    }
}
`;
