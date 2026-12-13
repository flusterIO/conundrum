import { html } from "lit";
import { property } from "lit/decorators.js";
import { LitClass } from "../../../lit/lit_component";

export class CDRMXSlide extends LitClass {
    static elementName: string = "cdrmx-slide";
    @property({ type: Number }) count = 0;
    protected render() {
        return html`
      <p><button @click="${this._increment}">Click Me!</button></p>
      <p>Click count: ${this.count}</p>
    `;
    }
    private _increment(e: Event) {
        this.count++;
    }
}
