import { LitElement, html } from "lit";
import { property } from "lit/decorators.js";
import { LitClass } from "../../../lit/lit_component";

export class CDRMXSlideLink extends LitClass {
    static elementName = "cdrmx-slide-link";
    @property({ type: String }) href = "";
    @property({ type: String, attribute: "data-slide-idx" }) index = "";
    protected render() {
        return html`
      <a class="cdrmx-slide-link">
        <slot></slot>
      </a>
    `;
    }

    private handleNavigation() { }
}
