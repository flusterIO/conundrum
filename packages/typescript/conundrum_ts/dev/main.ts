import "@conundrum/main/conundrum.css";
import "../../src/architecture/katex_css_without_fonts.css";
import sandbox from "../../../../docs/test_conundrum_content/sandbox.cdrm?raw";
import {
    attachConundrumWasm,
    initializeConundrumWeb,
} from "../../src/initialize_conundrum_web";
import {
    ConundrumModifier,
    type MdxParsingResult,
    type UIParams,
} from "../../src/code_gen";

const status = document.querySelector<HTMLParagraphElement>("#status")!;
const content = document.querySelector<HTMLDivElement>("#content")!;

initializeConundrumWeb();
attachConundrumWasm(() => {
    try {
        const result = window.conundrum.compileConundrum!(
            sandbox,
            {
                dark_mode: false,
                font_scalar: 1,
                math_font_scalar: 1,
            } satisfies UIParams,
            [] satisfies ConundrumModifier[],
            true,
        ) as MdxParsingResult;

        content.innerHTML = result.content;
        status.textContent = result.warnings.length
            ? result.warnings.map((warning) => warning.msg).join("\n")
            : "Rendered docs/test_conundrum_content/sandbox.cdrm";
        status.hidden = result.warnings.length === 0;
    } catch (error) {
        status.textContent = "Failed to render sandbox.cdrm: " + String(error);
    }
});
