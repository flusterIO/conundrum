import { execReplacers, Replacer, ReplacerData } from "./exec_replacer";

// This HEADING_MARKER must match the string applied in the Fluster package.
export const HEADING_MARKER =
    "// This note has been modified by the build script. All work done here will be lost.";

export const applyHeader = (content: string, header: string) => {
    return `${HEADING_MARKER}
${header}

${content}`;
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
