import { describe, expect, test } from "vitest";
import { largestThatFits } from "./largest_that_fits";

describe("largestThatFits", () => {
    test("finds the exact limit", () => {
        for (const limit of [64, 65, 200, 404, 405]) {
            expect(largestThatFits(64, 405, (size) => size <= limit)).toBe(limit);
        }
    });

    test("is the largest when everything fits", () => {
        expect(largestThatFits(64, 405, () => true)).toBe(405);
    });

    test("is null when nothing does, after one try", () => {
        let tries = 0;
        expect(largestThatFits(64, 405, () => { tries += 1; return false; })).toBeNull();
        expect(tries).toBe(1);
        expect(largestThatFits(10, 5, () => true)).toBeNull();
    });
});
