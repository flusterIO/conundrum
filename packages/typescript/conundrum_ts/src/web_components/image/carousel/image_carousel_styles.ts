import { GLASS_CSS } from "../glass_styles";

/**
 * `<cdrm-image-carousel>`'s styles, scoped to its shadow root. Rules for the pictures are
 * `!important` because the note's own styles for images win over `::slotted` otherwise.
 */
export const IMAGE_CAROUSEL_CSS = /* css */ `
${GLASS_CSS}
:host {
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
    box-sizing: border-box;
    width: 100%;
    max-width: 100%;
    margin-block: 1rem;
}

:host([hidden]) {
    display: none;
}

/* Floating at full width would leave no room for the text beside it. */
:host(.cdrm-float-left),
:host(.cdrm-float-right) {
    width: min(100%, 24rem);
}

/*
 * One height for every picture. A slide's variables, which only a presentation sets, keep it within
 * the slide.
 */
.frame {
    position: relative;
    flex: 0 1 auto;
    min-height: 0;
    height: min(
        var(--cdrm-carousel-height, min(432px, 70vh)),
        var(--cdrmx-media-max-height, 100000px),
        var(--cdrmx-fit-height, 100000px)
    );
    border-radius: 0.5rem;
    overflow: hidden;
}

.track {
    display: flex;
    direction: ltr;
    width: 100%;
    height: 100%;
    overflow-x: auto;
    overflow-y: hidden;
    overscroll-behavior-x: contain;
    scroll-snap-type: x mandatory;
    scrollbar-width: none;
}

.track::-webkit-scrollbar {
    display: none;
}

::slotted(img) {
    display: block !important;
    flex: 0 0 100% !important;
    box-sizing: border-box !important;
    width: 100% !important;
    min-width: 0 !important;
    max-width: none !important;
    height: 100% !important;
    max-height: none !important;
    margin: 0 !important;
    object-fit: contain !important;
    scroll-snap-align: center;
    scroll-snap-stop: always;
}

:host([data-cover]) ::slotted(img) {
    object-fit: cover !important;
}

::slotted(img:focus-visible) {
    outline: 2px solid hsl(var(--ring, 221.2 83.2% 53.3%)) !important;
    outline-offset: -2px !important;
}

/* Every caption is in the same place, so the tallest makes the room and the page doesn't move. */
.captions {
    display: grid;
    flex: none;
}

::slotted([slot="caption"]) {
    grid-area: 1 / 1;
    visibility: hidden;
}

::slotted([slot="caption"][data-active]) {
    visibility: visible;
}

.dots {
    position: absolute;
    bottom: 0.75rem;
    left: 50%;
    z-index: 1;
    display: flex;
    translate: -50% 0;
}

/* The dot is small, and the space around it can be clicked too. */
.dot {
    padding: 0.5rem 0.25rem;
    border: 0;
    background: none;
    cursor: pointer;
}

.dot:focus-visible {
    outline: 2px solid hsl(var(--ring, 221.2 83.2% 53.3%));
    border-radius: 0.25rem;
}

.dot > span {
    display: block;
    width: 0.5rem;
    height: 0.5rem;
    border-radius: 999px;
    transition: width 200ms ease, background 200ms ease;
}

.dot[aria-current="true"] > span {
    width: 2rem;
    background: rgb(255 255 255 / 0.85);
    /* An edge, for light pictures. */
    box-shadow: 0 0 0 1px rgb(0 0 0 / 0.25), 0 1px 4px rgb(0 0 0 / 0.35);
}

.count {
    padding: 0.125rem 0.625rem;
    border-radius: 999px;
    font-size: 0.75rem;
    font-variant-numeric: tabular-nums;
    cursor: default;
}

@media (prefers-reduced-motion: reduce) {
    .dot > span {
        transition: none;
    }
}

/* Paper can't be swiped, so every picture is printed. */
@media print {
    .frame,
    .track {
        height: auto;
        overflow: visible;
    }

    .track {
        flex-direction: column;
        gap: 1rem;
    }

    .captions {
        display: block;
    }

    ::slotted([slot="caption"]) {
        visibility: visible;
    }

    ::slotted(img) {
        height: auto !important;
    }

    .arrow,
    .dots {
        display: none;
    }
}
`;
