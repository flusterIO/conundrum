import { describe, expect, it } from "vitest";
import { type BlogFileSummary } from "../../../code_gen/typeshare/conundrum";
import { filterBlogPosts } from "./blog_filter";
import { createBlogModel } from "./blog_model";

const note = (name: string, subject: string, blog_priority?: number): BlogFileSummary => ({
    relative_path: `${name}.cdrm`,
    html: `<p>${name}</p>`,
    tags: [],
    front_matter: { ignored_parsers: [], title: name, summary: "About it", subject, topic: name, blog_priority },
});

const titles = (posts: { title: string }[]): string[] => posts.map((p) => p.title);

describe("blog_priority", () => {
    it("lists the largest first, then posts without one in their usual order", () => {
        const model = createBlogModel({
            files: [note("a", "X"), note("b", "X", -1), note("c", "X", 10), note("d", "X"), note("e", "X", 2.5), note("f", "X", 0)],
        });
        expect(titles(model.posts)).toEqual(["c", "e", "f", "b", "a", "d"]);
        expect(titles(model.subjects[0]!.posts)).toEqual(["c", "e", "f", "b", "a", "d"]);
        expect(titles(filterBlogPosts(model, { subject: "X" }))).toEqual(["c", "e", "f", "b", "a", "d"]);
    });

    it("changes nothing when no post sets it", () => {
        const model = createBlogModel({ files: [note("b", "X"), note("a", "Y"), note("c", "X")] });
        expect(titles(model.posts)).toEqual(["b", "a", "c"]);
    });

    it("doesn't reorder subjects or topics", () => {
        const model = createBlogModel({ files: [note("a", "X"), note("b", "Y", 5), note("c", "X", 9)] });
        expect(model.subjects.map((s) => s.name)).toEqual(["X", "Y"]);
        expect(model.subjects[0]!.topics.map((t) => t.name)).toEqual(["a", "c"]);
        expect(titles(model.subjects[0]!.posts)).toEqual(["c", "a"]);
    });
});
