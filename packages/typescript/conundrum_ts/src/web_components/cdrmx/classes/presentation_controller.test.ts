import { describe, expect, it } from "vitest";
import { CDRMXPresentationController } from "./presentation_controller";

function controller(count: number): CDRMXPresentationController {
    const c = new CDRMXPresentationController();
    c.setCount(count);
    return c;
}

describe("CDRMXPresentationController", () => {
    it("moves between slides and stops at the ends", () => {
        const c = controller(3);
        expect(c.previous()).toBe(false);
        expect(c.next()).toBe(true);
        expect(c.next()).toBe(true);
        expect(c.next()).toBe(false);
        expect(c.index).toBe(2);
        expect(c.isLast).toBe(true);
    });

    it("follows the keymap", () => {
        const c = controller(5);
        for (const key of ["ArrowRight", "ArrowDown", "PageDown", "l", "j", " "]) {
            c.goTo(2);
            expect(c.handleKey({ key })).toBe(true);
            expect(c.index).toBe(3);
        }
        for (const key of ["ArrowLeft", "ArrowUp", "PageUp", "h", "k"]) {
            c.goTo(2);
            expect(c.handleKey({ key })).toBe(true);
            expect(c.index).toBe(1);
        }
        c.goTo(2);
        c.handleKey({ key: " ", shiftKey: true });
        expect(c.index).toBe(1);
        c.handleKey({ key: "End" });
        expect(c.index).toBe(4);
        c.handleKey({ key: "Home" });
        expect(c.index).toBe(0);
    });

    it("goes to a typed slide number on Enter", () => {
        const c = controller(12);
        c.handleKey({ key: "1" });
        c.handleKey({ key: "1" });
        expect(c.digits).toBe("11");
        expect(c.index).toBe(0);
        c.handleKey({ key: "Enter" });
        expect(c.index).toBe(10);
        expect(c.digits).toBe("");
        c.handleKey({ key: "9" });
        c.handleKey({ key: "9" });
        c.handleKey({ key: "Enter" });
        expect(c.index).toBe(11);
    });

    it("forgets a typed number on Escape", () => {
        const c = controller(4);
        c.handleKey({ key: "3" });
        expect(c.handleKey({ key: "Escape" })).toBe(true);
        expect(c.handleKey({ key: "Enter" })).toBe(false);
        expect(c.index).toBe(0);
    });

    it("leaves shortcuts with modifiers and other keys alone", () => {
        const c = controller(4);
        expect(c.handleKey({ key: "ArrowRight", metaKey: true })).toBe(false);
        expect(c.handleKey({ key: "l", ctrlKey: true })).toBe(false);
        expect(c.handleKey({ key: "a" })).toBe(false);
        expect(c.handleKey({ key: "Escape" })).toBe(false);
        expect(c.index).toBe(0);
    });

    it("keeps the index inside the slides when their number changes", () => {
        const c = controller(6);
        c.goTo(5);
        c.setCount(3);
        expect(c.index).toBe(2);
        c.setCount(0);
        expect(c.index).toBe(0);
        expect(c.next()).toBe(false);
    });

    it("reports progress through the slides", () => {
        const c = controller(4);
        expect(c.progress).toBe(0.25);
        c.goTo(3);
        expect(c.progress).toBe(1);
        expect(controller(1).progress).toBe(1);
    });
});
