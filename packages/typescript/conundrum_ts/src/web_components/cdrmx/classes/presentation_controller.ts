import { ReactiveController, ReactiveControllerHost } from "lit";

export class CDRMXPresentationController implements ReactiveController {
    host: ReactiveControllerHost;
    value = new Date();
    timeout: number | undefined = undefined;
    index = 0;
    slideCount = 0;
    constructor(host: ReactiveControllerHost) {
        (this.host = host).addController(this);
    }
    hostConnected() { }
    hostDisconnected() { }

    decrement() {
        if (this.index > 0) {
            this.index--;
        }
    }
    increment() {
        if (this.index < this.slideCount - 1) {
            this.index++;
        }
    }
}
