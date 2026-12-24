import { type BlogConfig } from "../../../code_gen/typeshare/conundrum";
import { relativePathToBlogUrl } from "../../../path__utils/relative_path_to_url";
import { type AnyBlogFile, type BlogPostSummary, summarizeBlogPost } from "./summarize_blog_post";

/** A post with its subject's color. */
export interface BlogPost extends BlogPostSummary {
    /** The subject's CSS color. */
    color: string;
}

export interface BlogSubject {
    name: string;
    color: string;
    /** The subject's posts, by priority. */
    posts: BlogPost[];
    /** The subject's topics, in the order they first appear. */
    topics: { name: string; count: number }[];
}

/** Everything the blog components show, built once per request by {@link createBlogModel}. */
export interface BlogModel {
    title: string;
    description: string | null;
    /** The blog's URL, e.g. `/blog`. */
    baseUrl: string;
    /** Every listed post, by priority: see {@link sortByPriority}. */
    posts: BlogPost[];
    /** The featured posts, lead first. */
    featured: BlogPost[];
    /** Subjects with at least one listed post, in display order. */
    subjects: BlogSubject[];
    /** Tags with their post counts: featured tags first, then by count. */
    tags: { name: string; count: number }[];
    /** How many posts each subject shows on the front page. */
    postsPerSubject: number;
}

export interface BlogModelOptions {
    /** The blog's URL. Default: `/blog`. */
    baseUrl?: string;
    /** A post's URL. Default: `/blog/by_path/<relative path without extension>`. */
    postUrl?: (relativePath: string) => string;
    /** Settings that replace the output's `blog` settings, field by field. */
    config?: Partial<BlogConfig>;
}

/** The builder output, or anything with its `files` (and optionally `blog`). */
export interface BlogSource {
    files: AnyBlogFile[];
    blog?: Partial<BlogConfig> | null;
}

/** Posts without a subject are listed under this name. */
export const NO_SUBJECT = "Other";

/** A color for a subject without one configured, derived from its name so it never changes. */
export const subjectColorFromName = (subject: string): string => {
    let hash = 0;
    for (const ch of subject) {
        hash = (hash * 31 + ch.codePointAt(0)!) % 360;
    }
    return `oklch(0.74 0.13 ${hash})`;
};

/**
 * The posts with the largest `blog_priority` first. Posts without one follow, and those and ties
 * keep the order they came in.
 */
export const sortByPriority = <T extends { priority: number | null }>(posts: T[]): T[] => {
    const withPriority = posts.filter((p) => p.priority !== null);
    const others = posts.filter((p) => p.priority === null);
    return [...withPriority.sort((a, b) => b.priority! - a.priority!), ...others];
};

/**
 * Builds the blog from compiled notes and the project's `blog` settings: which posts are listed,
 * the featured posts, the subjects with their colors and topics, and the tags.
 */
export const createBlogModel = (source: BlogSource, options: BlogModelOptions = {}): BlogModel => {
    const config = { ...(source.blog ?? {}), ...(options.config ?? {}) };
    const hiddenPaths = config.hidden_paths ?? [];
    const hiddenSubjects = config.hidden_subjects ?? [];
    const colors = new Map((config.subject_colors ?? []).map((c) => [c.subject, c.color]));
    const colorOf = (subject: string | null): string =>
        colors.get(subject ?? NO_SUBJECT) ?? subjectColorFromName(subject ?? NO_SUBJECT);

    const posts: BlogPost[] = source.files
        .filter((f) => !hiddenPaths.some((prefix) => f.relative_path.startsWith(prefix)))
        .map((f) => summarizeBlogPost(f, options.postUrl ?? relativePathToBlogUrl))
        .filter((p): p is BlogPostSummary => p !== null)
        .filter((p) => !p.subject || !hiddenSubjects.includes(p.subject))
        .map((p) => ({ ...p, color: colorOf(p.subject) }));

    const bySubject = new Map<string, BlogPost[]>();
    for (const name of config.subject_order ?? []) {
        bySubject.set(name, []);
    }
    for (const post of posts) {
        const key = post.subject ?? NO_SUBJECT;
        bySubject.set(key, [...(bySubject.get(key) ?? []), post]);
    }
    const subjects: BlogSubject[] = [...bySubject.entries()]
        .filter(([, list]) => list.length > 0)
        .map(([name, list]) => {
            const topics = new Map<string, number>();
            for (const p of list) {
                if (p.topic) {
                    topics.set(p.topic, (topics.get(p.topic) ?? 0) + 1);
                }
            }
            return {
                name,
                color: colorOf(name === NO_SUBJECT ? null : name),
                posts: sortByPriority(list),
                topics: [...topics.entries()].map(([topic, count]) => ({ name: topic, count })),
            };
        });

    const tagCounts = new Map<string, number>();
    for (const post of posts) {
        for (const tag of post.tags) {
            tagCounts.set(tag, (tagCounts.get(tag) ?? 0) + 1);
        }
    }
    const featuredTags = (config.featured_tags ?? []).filter((t) => tagCounts.has(t));
    const tags = [
        ...featuredTags,
        ...[...tagCounts.keys()]
            .filter((t) => !featuredTags.includes(t))
            .sort((a, b) => tagCounts.get(b)! - tagCounts.get(a)! || a.localeCompare(b)),
    ].map((name) => ({ name, count: tagCounts.get(name)! }));

    const featured = (config.featured ?? [])
        .map((path) => posts.find((p) => p.relativePath === path))
        .filter((p): p is BlogPost => p !== undefined);

    return {
        title: config.title ?? "Blog",
        description: config.description ?? null,
        baseUrl: options.baseUrl ?? "/blog",
        posts: sortByPriority(posts),
        featured,
        subjects,
        tags,
        postsPerSubject: Math.max(1, config.posts_per_subject ?? 5),
    };
};
