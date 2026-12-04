const observedElements = new WeakSet<Element>();

/**
 * Calls `onChange` whenever `target`'s rendered size changes: content typed into the editor, math
 * finishing rendering, an image loading. Runs at most once per animation frame, so a burst of
 * updates from fast typing resizes once. Each element is only ever observed once, so calling this
 * again on every load is safe.
 */
export const observeContentHeight = (target: Element, onChange: () => void): void => {
    if (typeof ResizeObserver === "undefined" || observedElements.has(target)) {
        return;
    }
    observedElements.add(target);
    let frame: number | undefined;
    const observer = new ResizeObserver(() => {
        if (typeof frame !== "undefined") {
            return;
        }
        frame = requestAnimationFrame(() => {
            frame = undefined;
            if (!target.isConnected) {
                // Replaced by a newer render.
                observer.disconnect();
                return;
            }
            onChange();
        });
    });
    observer.observe(target);
};

/** Runs `update` with `em`'s CSS transitions off, so it lands this frame instead of animating. */
export const withoutTransition = (em: HTMLElement, update: () => void): void => {
    const previous = em.style.transition;
    em.style.transition = "none";
    update();
    // Apply the new size before transitions come back.
    void em.offsetHeight;
    em.style.transition = previous;
};
