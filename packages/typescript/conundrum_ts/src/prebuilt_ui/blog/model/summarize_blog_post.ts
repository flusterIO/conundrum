import { relativePathToBlogUrl } from "../../../path__utils/relative_path_to_url";
import { type BlogFileSummary } from "../../../code_gen/typeshare/conundrum";
import { type WithNullableOptionals } from "../../../types/general";

/** Words per minute used for reading times. */
const WORDS_PER_MINUTE = 230;

export type AnyBlogFile = BlogFileSummary | WithNullableOptionals<BlogFileSummary>;

/** One post, as the blog components show it. */
export interface BlogPostSummary {
    relativePath: string;
    url: string;
    title: string;
    summary: string;
    subject: string | null;
    topic: string | null;
    tags: string[];
    /** `blog_priority` in the front matter: larger numbers are listed first. */
    priority: number | null;
    /** The first image in the post, used as its cover. */
    cover: { src: string; alt: string } | null;
    readingMinutes: number;
    /** The post's visible text, for search. */
    plainText: string;
}

/** The first `<img>` in compiled HTML. */
export const firstImage = (html: string): { src: string; alt: string } | null => {
    const tag = /<img\b[^>]*>/i.exec(html)?.[0];
    if (!tag) {
        return null;
    }
    const src = /\bsrc\s*=\s*"([^"]+)"/i.exec(tag)?.[1];
    if (!src) {
        return null;
    }
    const alt = /\balt\s*=\s*"([^"]*)"/i.exec(tag)?.[1] ?? "";
    return { src, alt };
};

/** The visible text of compiled HTML, without math markup, scripts or styles. */
export const htmlToPlainText = (html: string): string =>
    html
        .replace(/<(script|style|math|annotation|svg)\b[\s\S]*?<\/\1>/gi, " ")
        .replace(/<[^>]+>/g, " ")
        .replace(/&nbsp;/gi, " ")
        .replace(/&amp;/gi, "&")
        .replace(/&[a-z#0-9]+;/gi, " ")
        .replace(/\s+/g, " ")
        .trim();

/** Minutes to read some text, at least one. */
export const readingMinutes = (text: string): number => {
    const words = text.split(" ").filter((w) => /[\p{L}\p{N}]/u.test(w)).length;
    return Math.max(1, Math.round(words / WORDS_PER_MINUTE));
};

/**
 * A compiled note as a post, or `null` for notes that aren't posts: ones without a `title` and
 * `summary` in their front matter.
 */
export const summarizeBlogPost = (
    file: AnyBlogFile,
    toUrl: (relativePath: string) => string = relativePathToBlogUrl,
): BlogPostSummary | null => {
    const fm = file.front_matter;
    if (!fm?.title || !fm.summary) {
        return null;
    }
    const plainText = htmlToPlainText(file.html);
    return {
        relativePath: file.relative_path,
        url: toUrl(file.relative_path),
        title: fm.title,
        summary: fm.summary,
        subject: fm.subject ?? null,
        topic: fm.topic ?? null,
        tags: file.tags,
        priority: fm.blog_priority ?? null,
        cover: firstImage(file.html),
        readingMinutes: readingMinutes(plainText),
        plainText,
    };
};
