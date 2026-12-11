/**
 * Conundrum's web components: self-contained custom elements that replace the `component_glue`
 * handlers one component at a time. Each element owns its markup, styles (in a shadow root) and
 * behavior, so the compiler only has to emit the tag and its attributes.
 */
import { defineConundrumTable } from "./table/cdrm_table";

export { ConundrumTable, defineConundrumTable } from "./table/cdrm_table";
export type { CsvTable, ParseCsvOptions, SortDirection, SortState } from "./table/table_data";

/** Registers every Conundrum web component. Safe to call more than once, and without a DOM. */
export function defineConundrumWebComponents(): void {
    defineConundrumTable();
}
