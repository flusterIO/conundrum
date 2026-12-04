import { type ConundrumDatabase, openConundrumDatabase } from "./conundrum_database";
import { searchConundrum } from "./search_conundrum";

export interface SearchRouteOptions {
    /** The database's path, or a function returning an open database. */
    database: string | (() => ConundrumDatabase);
    /** A note's URL. Default: `/blog/by_path/<relative path without extension>`. */
    postUrl?: (relativePath: string) => string;
    /** Results per request when `limit` isn't given. Default: 10. */
    defaultLimit?: number;
    /** The most results one request may ask for. Default: 50. */
    maxLimit?: number;
    /** The response's `Cache-Control`. The database only changes on deploy, so CDNs may cache. */
    cacheControl?: string;
}

const toInt = (value: string | null, fallback: number, max: number): number => {
    const n = Number.parseInt(value ?? "", 10);
    return Number.isFinite(n) && n >= 0 ? Math.min(n, max) : fallback;
};

/**
 * A search endpoint over `cdrm`'s SQLite output, for a Next.js route handler:
 *
 * ```ts
 * // app/api/blog/search/route.ts
 * export const { GET } = createSearchRoute({ database: path.join(process.cwd(), "cdrm.db") });
 * ```
 *
 * `GET ?q=…&subject=…&topic=…&tag=…&limit=…&offset=…` answers with a
 * {@link ConundrumSearchResponse} as JSON.
 */
export const createSearchRoute = (options: SearchRouteOptions) => {
    const getDatabase =
        typeof options.database === "string"
            ? () => openConundrumDatabase(options.database as string)
            : options.database;
    const maxLimit = options.maxLimit ?? 50;
    const cacheControl = options.cacheControl ?? "public, max-age=60, s-maxage=3600, stale-while-revalidate=86400";

    const GET = (request: Request): Response => {
        const params = new URL(request.url).searchParams;
        const body = searchConundrum(getDatabase(), {
            query: params.get("q") ?? "",
            subject: params.get("subject"),
            topic: params.get("topic"),
            tag: params.get("tag"),
            limit: toInt(params.get("limit"), options.defaultLimit ?? 10, maxLimit),
            offset: toInt(params.get("offset"), 0, Number.MAX_SAFE_INTEGER),
            postUrl: options.postUrl,
        });
        return Response.json(body, { headers: { "Cache-Control": cacheControl } });
    };
    return { GET };
};
