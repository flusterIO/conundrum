/**
 * `<cdrm-table>`'s icons (Lucide's), as CSS masks: each takes the color of the text beside it, and
 * the same rule works in the shadow root and for a Markdown table's headings outside it.
 */
function mask(paths: string[]): string {
    const svg = paths.map((d) => `%3Cpath d='${d}'/%3E`).join("");
    return `url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 24 24' fill='none' stroke='black' stroke-width='2' stroke-linecap='round' stroke-linejoin='round'%3E${svg}%3C/svg%3E")`;
}

export const ICONS = {
    unsorted: mask(["m21 16-4 4-4-4", "M17 20V4", "m3 8 4-4 4 4", "M7 4v16"]),
    ascending: mask(["m5 12 7-7 7 7", "M12 19V5"]),
    descending: mask(["M12 5v14", "m19 12-7 7-7-7"]),
    check: mask(["M20 6 9 17l-5-5"]),
    chevron: mask(["m6 9 6 6 6-6"]),
} as const;

/** The declarations that draw an icon as an element's whole background. */
export function iconStyle(icon: keyof typeof ICONS): string {
    return `-webkit-mask: ${ICONS[icon]} center / contain no-repeat; mask: ${ICONS[icon]} center / contain no-repeat;`;
}
