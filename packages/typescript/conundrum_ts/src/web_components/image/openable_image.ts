/** Things that already do something when clicked, like a link or a Kanban card, keep doing that. */
const CLICKABLE_SELECTOR = "a[href], button, summary, [role='button']";

/** Whether a component's pictures can open: not when they're part of something clickable. */
export function canOpenImages(component: HTMLElement): boolean {
    return !component.parentElement?.closest(CLICKABLE_SELECTOR);
}

/** Makes a picture open when it's clicked, or on Enter or Space. Returns what undoes it. */
export function makeOpenable(image: HTMLImageElement, open: () => void): () => void {
    image.style.cursor = "zoom-in";
    image.tabIndex = 0;
    image.setAttribute("role", "button");
    image.setAttribute("aria-label", image.alt ? `Open image: ${image.alt}` : "Open image");

    const openIfLoaded = (): void => {
        // One that didn't load has nothing to show.
        if (!(image.complete && image.naturalWidth === 0)) {
            open();
        }
    };
    const onClick = (event: MouseEvent): void => {
        if (!event.metaKey && !event.ctrlKey && !event.shiftKey) {
            openIfLoaded();
        }
    };
    const onKeyDown = (event: KeyboardEvent): void => {
        if (event.key !== "Enter" && event.key !== " ") {
            return;
        }
        // Space would scroll the page, or move a presentation on.
        event.preventDefault();
        openIfLoaded();
    };
    image.addEventListener("click", onClick);
    image.addEventListener("keydown", onKeyDown);
    return () => {
        image.removeEventListener("click", onClick);
        image.removeEventListener("keydown", onKeyDown);
    };
}
