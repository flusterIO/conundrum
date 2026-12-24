import { describe, expect, test } from "vitest";
import { clampIndex, drawnBox, isInWindow, slideAt, transformOnto } from "./image_geometry";

const box = (left: number, top: number, width: number, height: number) => ({ left, top, width, height });

describe("drawnBox", () => {
    test("centers a contained picture in the space left over", () => {
        expect(drawnBox(box(10, 0, 400, 100), 1)).toEqual(box(160, 0, 100, 100));
        expect(drawnBox(box(0, 0, 100, 400), 2)).toEqual(box(0, 175, 100, 50));
    });

    test("lets a covering picture past the edges", () => {
        expect(drawnBox(box(0, 0, 400, 100), 1, true)).toEqual(box(0, -150, 400, 400));
    });

    test("is null without a size", () => {
        expect(drawnBox(box(0, 0, 100, 100), Number.NaN)).toBeNull();
        expect(drawnBox(box(0, 0, 0, 0), 1)).toBeNull();
    });
});

test("transformOnto moves between centers and scales by width", () => {
    expect(transformOnto(box(0, 0, 100, 50), box(100, 100, 400, 200))).toBe("translate(-250px, -175px) scale(0.25)");
    expect(transformOnto(box(5, 5, 10, 10), box(5, 5, 10, 10))).toBe("translate(0px, 0px) scale(1)");
});

test("isInWindow counts a partly visible box", () => {
    expect(isInWindow(box(-50, 0, 100, 100), 800, 600)).toBe(true);
    expect(isInWindow(box(0, 600, 100, 100), 800, 600)).toBe(false);
    expect(isInWindow(box(0, -100, 100, 100), 800, 600)).toBe(false);
});

test("slideAt finds the nearest slide that exists", () => {
    expect(slideAt(0, 300, 3)).toBe(0);
    expect(slideAt(160, 300, 3)).toBe(1);
    expect(slideAt(900, 300, 3)).toBe(2);
    expect(slideAt(-40, 300, 3)).toBe(0);
    expect(slideAt(100, 0, 3)).toBe(0);
});

test("clampIndex stops at both ends", () => {
    expect([-1, 1, 3].map((index) => clampIndex(index, 3))).toEqual([0, 1, 2]);
});
