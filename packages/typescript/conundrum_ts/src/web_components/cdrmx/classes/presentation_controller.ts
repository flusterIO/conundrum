/**
 * A presentation's place in its slides, and the keymap that moves it. No DOM here: the element
 * (`cdrmx_presentation.ts`) feeds it key presses and shows what it says.
 *
 * | Keys | Action |
 * | --- | --- |
 * | `→` `↓` `Space` `PageDown` `l` `j` | Next slide |
 * | `←` `↑` `Shift`+`Space` `PageUp` `h` `k` | Previous slide |
 * | `Home` / `End` | First / last slide |
 * | A number, then `Enter` | That slide |
 * | `Escape` | Forget a number being typed |
 */

/** The part of a `KeyboardEvent` the keymap reads. */
export interface SlideKey {
    key: string;
    shiftKey?: boolean;
    metaKey?: boolean;
    ctrlKey?: boolean;
    altKey?: boolean;
}

const NEXT_KEYS = new Set(["ArrowRight", "ArrowDown", "PageDown", "l", "j"]);
const PREVIOUS_KEYS = new Set(["ArrowLeft", "ArrowUp", "PageUp", "h", "k"]);

/** The most digits a slide number can have. */
const MAX_DIGITS = 4;

export class CDRMXPresentationController {
    /** The slide shown, from 0. */
    private _index = 0;
    private _count = 0;
    /** A slide number being typed, to go to on `Enter`. */
    private _digits = "";

    get index(): number {
        return this._index;
    }

    get count(): number {
        return this._count;
    }

    /** The slide number typed so far, or `""`. */
    get digits(): string {
        return this._digits;
    }

    get isFirst(): boolean {
        return this._index <= 0;
    }

    get isLast(): boolean {
        return this._index >= this._count - 1;
    }

    /** How far through the presentation the slide shown is: 1 on the last slide. */
    get progress(): number {
        return this._count <= 1 ? 1 : (this._index + 1) / this._count;
    }

    /** Sets the number of slides, keeping the index inside them. */
    setCount(count: number): void {
        this._count = Math.max(0, Math.floor(count));
        this._index = this.clamp(this._index);
    }

    /** Moves to slide `index` (from 0), kept inside the slides. True if the slide changed. */
    goTo(index: number): boolean {
        const next = this.clamp(index);
        const changed = next !== this._index;
        this._index = next;
        this._digits = "";
        return changed;
    }

    next(): boolean {
        return this.goTo(this._index + 1);
    }

    previous(): boolean {
        return this.goTo(this._index - 1);
    }

    /**
     * Acts on a key press. True if the key belongs to the keymap, so the caller can stop the page
     * from also acting on it (scrolling, for the arrows and `Space`), whether or not the slide
     * changed.
     */
    handleKey(event: SlideKey): boolean {
        if (event.metaKey || event.ctrlKey || event.altKey) {
            return false;
        }
        const { key } = event;
        if (/^[0-9]$/.test(key)) {
            this._digits = (this._digits + key).slice(-MAX_DIGITS);
            return true;
        }
        if (key === "Enter" && this._digits) {
            this.goTo(Number.parseInt(this._digits, 10) - 1);
            return true;
        }
        if (key === "Escape" && this._digits) {
            this._digits = "";
            return true;
        }
        if (key === "Backspace" && this._digits) {
            this._digits = this._digits.slice(0, -1);
            return true;
        }
        if (key === " " || key === "Spacebar") {
            if (event.shiftKey) {
                this.previous();
            } else {
                this.next();
            }
            return true;
        }
        if (NEXT_KEYS.has(key)) {
            this.next();
            return true;
        }
        if (PREVIOUS_KEYS.has(key)) {
            this.previous();
            return true;
        }
        if (key === "Home") {
            this.goTo(0);
            return true;
        }
        if (key === "End") {
            this.goTo(this._count - 1);
            return true;
        }
        return false;
    }

    private clamp(index: number): number {
        if (this._count === 0 || !Number.isFinite(index)) {
            return 0;
        }
        return Math.min(Math.max(Math.trunc(index), 0), this._count - 1);
    }
}
