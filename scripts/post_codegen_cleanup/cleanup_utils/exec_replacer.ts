export interface Replacer {
    query: string;
    dontPanicIfExists?: string[];
    replaceWith: string;
}

export interface ReplacerData {
    header: string;
    replacers: Replacer[];
}

export const oneOfExists = (content: string, items: string[]): boolean => {
    for (const k of items) {
        if (content.includes(k)) {
            return true;
        }
    }
    return false;
};

export const execReplacer = (content: string, r: Replacer): string => {
    if (r.dontPanicIfExists && oneOfExists(content, r.dontPanicIfExists)) {
        return content;
    }
    return content.replaceAll(r.query, r.replaceWith);
};

export const execReplacers = (
    content: string,
    replacers: Replacer[],
): string => {
    let c = content;
    for (const k of replacers) {
        c = execReplacer(c, k);
    }
    return c;
};
