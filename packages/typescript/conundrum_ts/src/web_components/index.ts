import { ConundrumTable } from "../initialize_conundrum_web";
import { CDRMXPresentation } from "./cdrmx/components/cdrmx_presentation/cdrmx_presentation";
import { CDRMXSlide } from "./cdrmx/components/cdrmx_slide/cdrmx_slide";
import { CONUNDRUM_LINK_ELEMENTS } from "./links/cdrm_links";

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
    const elements = [CDRMXPresentation, CDRMXSlide, ...CONUNDRUM_LINK_ELEMENTS];
    for (const em of elements) {
        defineConundrumElement(em.elementName, em);
    }
}
