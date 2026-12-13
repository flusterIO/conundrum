import { ConundrumTable } from "../initialize_conundrum_web";
import { CDRMXPresentation } from "./cdrmx/components/cdrmx_presentation/cdrmx_presentation";
import { CDRMXSlide } from "./cdrmx/components/cdrmx_slide/cdrmx_slide";
import { CDRMXSlideLink } from "./cdrmx/components/cdrmx_slide_link/cdrmx_slide_link";

export { ConundrumTable } from "./table/cdrm_table";
export type {
    CsvTable,
    ParseCsvOptions,
    SortDirection,
    SortState,
} from "./table/table_data";

/** Registers `<cdrm-table>`. Safe to call more than once, and does nothing without a DOM. */
export function defineConundrumElement(
    tagName: string,
    em: CustomElementConstructor,
): void {
    if (typeof customElements === "undefined" || customElements.get(tagName)) {
        return;
    }
    customElements.define(tagName, em);
}

/** Registers every Conundrum web component. Safe to call more than once, and without a DOM. */
export function defineConundrumWebComponents(): void {
    defineConundrumElement(ConundrumTable.elementName, ConundrumTable);
    const litEms = [CDRMXPresentation, CDRMXSlide, CDRMXSlideLink];
    for (const em of litEms) {
        defineConundrumElement(em.elementName, em);
    }
}
