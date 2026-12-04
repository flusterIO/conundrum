import { type BlogModel, type BlogPost, NO_SUBJECT } from "./blog_model";

/** What the blog index is showing. Every field narrows the posts; none shows them all. */
export interface BlogFilter {
    subject?: string | null;
    topic?: string | null;
    tag?: string | null;
    /** Words to search for in titles, summaries, subjects, topics, tags and post text. */
    query?: string | null;
}

type SearchParamValue = string | string[] | undefined | null;

const firstValue = (value: SearchParamValue): string | null => {
    const v = Array.isArray(value) ? value[0] : value;
    return v && v.trim() ? v.trim() : null;
};

/**
 * Reads a filter from URL search parameters: `subject`, `topic`, `tag` (or `tagAnyOf`) and `q`.
 * Works with Next.js's `searchParams` and with `URLSearchParams`.
 */
export const blogFilterFromSearchParams = (
    params: Record<string, SearchParamValue> | URLSearchParams | null | undefined,
): BlogFilter => {
    const get = (key: string): string | null =>
        params instanceof URLSearchParams
            ? firstValue(params.get(key))
            : firstValue(params?.[key]);
    return {
        subject: get("subject"),
        topic: get("topic"),
        tag: get("tag") ?? get("tagAnyOf"),
        query: get("q"),
    };
};

/** True when the filter narrows the posts at all. */
export const isFiltering = (filter: BlogFilter): boolean =>
    Boolean(filter.subject || filter.topic || filter.tag || filter.query);

/** The URL of the blog index showing `filter`. */
export const blogFilterUrl = (baseUrl: string, filter: BlogFilter = {}): string => {
    const params = new URLSearchParams();
    if (filter.subject) params.set("subject", filter.subject);
    if (filter.topic) params.set("topic", filter.topic);
    if (filter.tag) params.set("tag", filter.tag);
    if (filter.query) params.set("q", filter.query);
    const query = params.toString();
    return query ? `${baseUrl}?${query}` : baseUrl;
};

/**
 * The posts matching `filter`. Searches rank matches in titles first, then summaries, subjects,
 * topics and tags, then the text of the post; every word has to match somewhere.
 */
export const filterBlogPosts = (model: BlogModel, filter: BlogFilter): BlogPost[] => {
    const narrowed = model.posts.filter(
        (p) =>
            (!filter.subject || (p.subject ?? NO_SUBJECT) === filter.subject) &&
            (!filter.topic || p.topic === filter.topic) &&
            (!filter.tag || p.tags.includes(filter.tag)),
    );
    const words = (filter.query ?? "").toLowerCase().split(/\s+/).filter(Boolean);
    if (words.length === 0) {
        return narrowed;
    }
    const scored = narrowed
        .map((post, index) => {
            const title = post.title.toLowerCase();
            const meta = [post.summary, post.subject ?? "", post.topic ?? "", ...post.tags]
                .join(" ")
                .toLowerCase();
            const body = post.plainText.toLowerCase();
            let score = 0;
            for (const word of words) {
                if (title.includes(word)) score += 4;
                else if (meta.includes(word)) score += 2;
                else if (body.includes(word)) score += 1;
                else return null;
            }
            return { post, score, index };
        })
        .filter((s): s is { post: BlogPost; score: number; index: number } => s !== null);
    scored.sort((a, b) => b.score - a.score || a.index - b.index);
    return scored.map((s) => s.post);
};
