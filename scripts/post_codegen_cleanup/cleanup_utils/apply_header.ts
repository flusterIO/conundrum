import { execReplacers, Replacer, ReplacerData } from "./exec_replacer";

// This HEADING_MARKER must match the string applied in the Fluster package.
export const HEADING_MARKER =
    "// This note has been modified by the build script. All work done here will be lost.";

/** Prepends the header, replacing any copies an earlier run left, so running twice is harmless. */
export const applyHeader = (content: string, header: string) => {
    const block = `${HEADING_MARKER}
${header}

`;
    return `${block}${content.split(block).join("")}`;
};

export const applyHeaderAndReplacers = (
    content: string,
    header: string,
    replacers: Replacer[],
): string => {
    return applyHeader(execReplacers(content, replacers), header);
};

export const applyReplacerDatas = (
    content: string,
    replacerData: ReplacerData[],
): string => {
    let c = content;
    for (const k of replacerData) {
        c = applyHeaderAndReplacers(c, k.header, k.replacers);
    }
    return c;
};
