/**
 * The elements around compiled `[text](destination)` links, one per kind, matching the templates
 * in `conundrum/src/lang/lib/ui/components/markdown/links`:
 *
 * ```html
 * <cdrm-note-link><a href="note:xyz">my note</a></cdrm-note-link>
 * ```
 *
 * The `<a>` comes compiled inside and stays in the light DOM, so the link works without these
 * being registered (hosts such as Fluster act on its `href`) and takes the page's link styles.
 * The elements are the place to add behavior for one kind of link.
 */

/** `HTMLElement`, or a stand-in where there's no DOM (server rendering), so importing is safe. */
const ElementBase: typeof HTMLElement =
    typeof HTMLElement === "undefined"
        ? (class {} as unknown as typeof HTMLElement)
        : HTMLElement;

export class ConundrumUrlLink extends ElementBase {
    static readonly elementName: string = "cdrm-link";

    /** The link itself. */
    get anchor(): HTMLAnchorElement | null {
        return this.querySelector(":scope > a");
    }
}

export class ConundrumDomIdLink extends ConundrumUrlLink {
    static override readonly elementName = "cdrm-link-by-dom-id";
}

export class ConundrumNoteLink extends ConundrumUrlLink {
    static override readonly elementName = "cdrm-note-link";
}

export class ConundrumSlideLink extends ConundrumUrlLink {
    static override readonly elementName = "cdrmx-slide-link";
}

export class ConundrumAudioLink extends ConundrumUrlLink {
    static override readonly elementName = "cdrm-audio-link";
}

export class ConundrumVideoLink extends ConundrumUrlLink {
    static override readonly elementName = "cdrm-video-link";
}

export const CONUNDRUM_LINK_ELEMENTS = [
    ConundrumUrlLink,
    ConundrumDomIdLink,
    ConundrumNoteLink,
    ConundrumSlideLink,
    ConundrumAudioLink,
    ConundrumVideoLink,
];
