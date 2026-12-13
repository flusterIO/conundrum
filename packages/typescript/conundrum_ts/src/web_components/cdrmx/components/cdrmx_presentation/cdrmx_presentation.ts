import { LitElement, PropertyValues, html, unsafeCSS } from "lit";
import { property } from "lit/decorators.js";
import { CDRMXPresentationController } from "../../classes/presentation_controller";
import styles from "./presentation.scss?inline";
import { LitClass } from "../../../lit/lit_component";

export class CDRMXPresentation extends LitClass {
    static elementName = "cdrmx-presentation";
    @property({ type: Boolean, attribute: "data-slide-buttons" }) slideButtons =
        false;
    @property({ type: Boolean, attribute: "data-cdrmx-presentation-mode" })
    presentationMode = false;
    static styles = [unsafeCSS(styles)];

    private controller = new CDRMXPresentationController(this);

    constructor() {
        super();
    }
    protected render() {
        return html`
      <div
        id="${this.id}-rendered"
        class="cdrmx-presentation ${this._getContainerClasses()}"
        data-presentation-mode="true"
        data-slide-btns="${this.slideButtons}"
      >
        <button
          class="cdrmx-slide-btn decrement-btn"
          @click="${this.controller.decrement}"
        ></button>
        <slot></slot>
        <button
          class="cdrmx-slide-btn increment-btn"
          @click="${this.controller.increment}"
        ></button>
      </div>
    `;
    }

    private static hasOneOfChangedProps(
        props: PropertyValues<CDRMXPresentation>,
        query: (keyof CDRMXPresentation)[],
    ): boolean {
        for (const q of query) {
            if (props.has(q)) {
                return true;
            }
        }
        return false;
    }

    // updated(changedProps: PropertyValues<this>) {
    //     if (CDRMXPresentation.hasOneOfChangedProps(changedProps, [
    //         "index"
    //     ])) {
    //         this.
    //     }
    // }

    private _getContainerClasses() {
        let classes = [];
        if (this.presentationMode) {
            classes.push("absolute h-screen w-screen top-0 left-0 right-0 bottom-0");
        }
        return classes.join(" ");
    }
}
