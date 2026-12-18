/**
 * The largest whole number from `smallest` to `largest` that `fits`, or null when none does.
 * Whatever fits, everything smaller must too.
 */
export function largestThatFits(
    smallest: number,
    largest: number,
    fits: (size: number) => boolean,
): number | null {
    let best: number | null = null;
    let low = Math.ceil(smallest);
    let high = Math.floor(largest);
    // Usually there's some size that fits. When there isn't, find out in one step.
    if (low > high || !fits(low)) {
        return null;
    }
    while (low <= high) {
        const middle = Math.floor((low + high) / 2);
        if (fits(middle)) {
            best = middle;
            low = middle + 1;
        } else {
            high = middle - 1;
        }
    }
    return best;
}
