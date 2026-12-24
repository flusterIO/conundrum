/** Where pictures are and where they move to. Needs no page, so it can be tested without one. */

export interface Box {
    left: number;
    top: number;
    width: number;
    height: number;
}

/**
 * The picture itself inside its element's box, centered: `object-fit: contain` leaves space around
 * it, and `cover` lets it reach past the edges. `ratio` is its width over its height. Null when
 * either isn't known, like a picture that didn't load.
 */
export function drawnBox(box: Box, ratio: number, cover = false): Box | null {
    if (!(ratio > 0) || !Number.isFinite(ratio) || !(box.width > 0) || !(box.height > 0)) {
        return null;
    }
    const pick = cover ? Math.max : Math.min;
    const width = pick(box.width, box.height * ratio);
    const height = width / ratio;
    return {
        left: box.left + (box.width - width) / 2,
        top: box.top + (box.height - height) / 2,
        width,
        height,
    };
}

/** The transform, about its center, that puts something at `to` over `from`. */
export function transformOnto(from: Box, to: Box): string {
    const x = from.left + from.width / 2 - (to.left + to.width / 2);
    const y = from.top + from.height / 2 - (to.top + to.height / 2);
    return `translate(${round(x)}px, ${round(y)}px) scale(${round(from.width / to.width)})`;
}

/** Whether any of a box is in a window of this size. */
export function isInWindow(box: Box, width: number, height: number): boolean {
    return box.left < width && box.top < height && box.left + box.width > 0 && box.top + box.height > 0;
}

/** The nearest slide that exists. */
export function clampIndex(index: number, count: number): number {
    return Math.max(0, Math.min(count - 1, index));
}

/** The slide a row of slides, each `width` wide, is scrolled to. */
export function slideAt(scrollLeft: number, width: number, count: number): number {
    return width > 0 ? clampIndex(Math.round(scrollLeft / width), count) : 0;
}

function round(value: number): number {
    return Math.round(value * 1000) / 1000;
}
