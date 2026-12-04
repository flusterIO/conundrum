import { relativePathToBlogUrl } from "../path__utils/relative_path_to_url";
import { type ConundrumDatabase, readBlogConfig } from "./conundrum_database";

export interface ConundrumSearchOptions {
    /** What the reader typed. Every word must match the start of a word in the note. */
    query: string;
    subject?: string | null;
    topic?: string | null;
    tag?: string | null;
    /** Default: 10. */
    limit?: number;
    /** Default: 0. */
    offset?: number;
    /**
     * Only notes the blog lists (with a `title` and `summary`, not hidden by the `blog`
     * settings). Default: `true`.
     */
    listedOnly?: boolean;
    /** A note's URL. Default: `/blog/by_path/<relative path without extension>`. */
    postUrl?: (relativePath: string) => string;
}

export interface ConundrumSearchResult {
    relativePath: string;
    url: string;
    title: string | null;
    summary: string | null;
    subject: string | null;
    topic: string | null;
    tags: string[];
    /** A short passage around the match, as plain text. */
    snippet: string;
    /** The same passage as HTML, with the matched words in `<mark>`. Safe to render. */
    snippetHtml: string;
}

export interface ConundrumSearchResponse {
    query: string;
    /** Matches in all, for paging. */
    total: number;
    results: ConundrumSearchResult[];
}

const MARK_OPEN = "\u0002";
const MARK_CLOSE = "\u0003";

const escapeHtml = (s: string): string =>
    s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

/**
 * Turns what the reader typed into an FTS5 query that can't fail to parse: every word quoted and
 * matched as a prefix, so "relativ" finds "relativity" and results update while typing.
 */
export const toFtsQuery = (query: string): string =>
    query
        .split(/\s+/)
        .map((w) => w.replace(/"/g, ""))
        .filter((w) => w.length > 0)
        .map((w) => `"${w}"*`)
        .join(" ");

/** Searches the notes in a database written by `cdrm`, best matches first. */
export const searchConundrum = (db: ConundrumDatabase, options: ConundrumSearchOptions): ConundrumSearchResponse => {
    const match = toFtsQuery(options.query);
    if (!match) {
        return { query: options.query, total: 0, results: [] };
    }
    const where = ["notes_search MATCH ?"];
    const params: (string | number)[] = [match];
    if (options.listedOnly ?? true) {
        const blog = readBlogConfig(db);
        where.push("n.title IS NOT NULL", "n.summary IS NOT NULL");
        for (const prefix of blog.hidden_paths ?? []) {
            where.push("substr(n.relative_path, 1, ?) != ?");
            params.push(prefix.length, prefix);
        }
        const hidden = blog.hidden_subjects ?? [];
        if (hidden.length > 0) {
            where.push(`(n.subject IS NULL OR n.subject NOT IN (${hidden.map(() => "?").join(", ")}))`);
            params.push(...hidden);
        }
    }
    if (options.subject) {
        where.push("n.subject = ?");
        params.push(options.subject);
    }
    if (options.topic) {
        where.push("n.topic = ?");
        params.push(options.topic);
    }
    if (options.tag) {
        where.push("EXISTS (SELECT 1 FROM note_tags t WHERE t.relative_path = n.relative_path AND t.tag = ?)");
        params.push(options.tag);
    }
    const from = `FROM notes_search JOIN notes n ON n.relative_path = notes_search.relative_path WHERE ${where.join(" AND ")}`;

    const { total } = db.prepare(`SELECT count(*) AS total ${from}`).get(...params) as { total: number };
    const rows = db
        .prepare(
            // Column weights: title, summary, subject, topic, tags, body.
            `SELECT n.relative_path, n.title, n.summary, n.subject, n.topic, n.tags,
                    snippet(notes_search, 6, char(2), char(3), '…', 24) AS snippet
             ${from}
             ORDER BY bm25(notes_search, 0, 10, 5, 2, 2, 3, 1)
             LIMIT ? OFFSET ?`,
        )
        .all(...params, options.limit ?? 10, options.offset ?? 0) as {
        relative_path: string;
        title: string | null;
        summary: string | null;
        subject: string | null;
        topic: string | null;
        tags: string;
        snippet: string;
    }[];

    const postUrl = options.postUrl ?? relativePathToBlogUrl;
    return {
        query: options.query,
        total,
        results: rows.map((r) => ({
            relativePath: r.relative_path,
            url: postUrl(r.relative_path),
            title: r.title,
            summary: r.summary,
            subject: r.subject,
            topic: r.topic,
            tags: JSON.parse(r.tags) as string[],
            snippet: r.snippet.replaceAll(MARK_OPEN, "").replaceAll(MARK_CLOSE, ""),
            snippetHtml: escapeHtml(r.snippet).replaceAll(MARK_OPEN, "<mark>").replaceAll(MARK_CLOSE, "</mark>"),
        })),
    };
};
