// This HEADING_MARKER must match the string applied in the Fluster package.

import {
    applyHeaderAndReplacers,
    applyReplacerDatas,
} from "../cleanup_utils/apply_header";
import { ReplacerData } from "../cleanup_utils/exec_replacer";

export const replacers: ReplacerData[] = [
    {
        header: `export type ConundrumInt = number;
export type GridColumnsMap = Map<SizableOption, number>;
export type CL = string;
export type JsonContent = string;
export type DateTime = string | number | Date;`,
        replacers: [
            {
                query: "DashMap<",
                dontPanicIfExists: ["Map<"],
                replaceWith: "Map<",
            },
        ],
    },
];

export const cleanupConundrumTSCodegen = (content: string): string => {
    return applyReplacerDatas(content, replacers);
};
