import { GLASS_CSS } from "./glass_styles";

/** `<cdrm-image-popover>`'s styles, scoped to its shadow root. */
export const IMAGE_POPOVER_CSS = /* css */ `
${GLASS_CSS}
:host {
    display: contents;
}

dialog {
    position: fixed;
    inset: 0;
    box-sizing: border-box;
    width: 100%;
    height: 100%;
    max-width: none;
    max-height: none;
    margin: 0;
    padding: max(1.5rem, env(safe-area-inset-top)) 1.5rem max(1.5rem, env(safe-area-inset-bottom));
    border: 0;
    overflow: hidden;
    background: transparent;
    color: hsl(var(--foreground, 222.2 84% 4.9%));
}

dialog[open] {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 0.75rem;
}

dialog::backdrop {
    background: rgb(0 0 0 / 0.72);
    -webkit-backdrop-filter: blur(6px);
    backdrop-filter: blur(6px);
}

img {
    display: block;
    min-height: 0;
    max-width: 100%;
    max-height: 100%;
    object-fit: contain;
    border-radius: 0.5rem;
    /* Behind pictures with a transparent background, as in the note. */
    background: hsl(var(--background, 0 0% 100%));
}

.caption {
    flex: none;
    box-sizing: border-box;
    max-width: min(100%, 48rem);
    max-height: 30%;
    overflow: auto;
    padding: 0.5rem 0.75rem;
    border-radius: 0.5rem;
    background: hsl(var(--background, 0 0% 100%));
    font-size: 0.875rem;
    text-align: center;
}

.caption[hidden] {
    display: none;
}

.close {
    position: absolute;
    top: max(1rem, env(safe-area-inset-top));
    right: 1rem;
    z-index: 1;
}

/* The picture itself is animated by the component, from its place in the note. */
@media (prefers-reduced-motion: no-preference) {
    dialog[open]::backdrop,
    .caption,
    .round {
        animation: appear 240ms ease-out;
    }

    dialog.closing::backdrop,
    .closing .caption,
    .closing .round {
        animation: disappear 200ms ease-in forwards;
    }
}

@keyframes appear {
    from {
        opacity: 0;
    }
}

@keyframes disappear {
    to {
        opacity: 0;
    }
}
`;
