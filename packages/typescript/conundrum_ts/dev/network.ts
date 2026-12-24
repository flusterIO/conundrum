/** Works on `<cdrm-network>` with made-up notes: no Rust, no wasm, no app. */
import { ConundrumWebEvents } from "../src/code_gen/typeshare/conundrum";
import { type ConundrumNetwork, NETWORK_GROUP_CLICK } from "../src/web_components/network/cdrm_network";
import { ALL_NOTES, NETWORK_STRATEGIES } from "../src/web_components/network/network_data";
import { installMockHost, MOCK_BASE, NOTES } from "./network_mock_host";

installMockHost();

const form = document.querySelector<HTMLFormElement>("#controls")!;
const network = document.querySelector<ConundrumNetwork>("cdrm-network")!;

const origins = form.querySelector("select")!;
origins.append(new Option("(missing note)", "missing"), new Option("(no origin)", ""));
origins.prepend(...NOTES.map((note) => new Option(note.title, note.id)));
origins.selectedIndex = 0;

for (const name of [...NETWORK_STRATEGIES, ALL_NOTES]) {
    const label = document.createElement("label");
    const box = document.createElement("input");
    box.type = "checkbox";
    box.name = "strategy";
    box.value = name;
    box.checked = name === "link";
    label.append(box, ` ${name} `);
    form.querySelector("#strategies")!.append(label);
}
window.addEventListener(NETWORK_GROUP_CLICK, ({ detail }) => {
    document.querySelector("#selected")!.textContent = `${detail.kind}: ${detail.title}`;
});

const update = () => {
    const values = new FormData(form);
    document.documentElement.classList.toggle("dark", values.has("dark"));
    network.setAttribute("zoom", String(values.get("zoom")));
    network.setAttribute("strategies", values.getAll("strategy").join(" "));
    network.setAttribute("href", MOCK_BASE + String(values.get("origin")));
};
form.addEventListener("change", update);
window.addEventListener(ConundrumWebEvents.NoteLinkClick, (event) => {
    document.querySelector("#selected")!.textContent = JSON.stringify((event as CustomEvent).detail, null, 2);
});
update();
customElements.define(ConundrumNetwork.elementName, ConundrumNetwork);
