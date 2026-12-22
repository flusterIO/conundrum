/** `<cdrm-image-popover>`'s styles, scoped to its shadow root. */
export const IMAGE_POPOVER_CSS = /* css */ `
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
    background: rgb(0 0 0 / 0.7);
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

button {
    position: absolute;
    top: max(0.75rem, env(safe-area-inset-top));
    right: 0.75rem;
    display: grid;
    place-items: center;
    width: 2.25rem;
    height: 2.25rem;
    padding: 0;
    border: 1px solid color-mix(in srgb, currentColor 16%, transparent);
    border-radius: 0.375rem;
    background: hsl(var(--background, 0 0% 100%));
    color: inherit;
    cursor: pointer;
}

button:focus-visible {
    outline: 2px solid hsl(var(--ring, 221.2 83.2% 53.3%));
    outline-offset: 2px;
}

svg {
    width: 1rem;
    height: 1rem;
}

@media (prefers-reduced-motion: no-preference) {
    dialog[open],
    dialog[open]::backdrop {
        animation: appear 140ms ease-out;
    }
}

@keyframes appear {
    from {
        opacity: 0;
    }
}
`;
