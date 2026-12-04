import { readFileSync, statSync } from "node:fs";
import { DatabaseSync } from "node:sqlite";
import { type BlogConfig, type BlogFileSummary, type NextJsConundrumOutput } from "../code_gen/typeshare/conundrum";

/** The schema version `cdrm` writes (`PRAGMA user_version`). */
export const CONUNDRUM_DATABASE_VERSION = 1;

/**
 * What the server helpers need from a SQLite connection. Node's built-in `node:sqlite`
 * (`DatabaseSync`) and `better-sqlite3` both fit, so either can be passed in.
 */
export interface ConundrumDatabase {
    prepare(sql: string): {
        all(...params: (string | number | null)[]): unknown[];
        get(...params: (string | number | null)[]): unknown;
    };
}

const databases = new Map<string, { mtimeMs: number; db: ConundrumDatabase & { close?: () => void } }>();

/**
 * Opens a database written by `cdrm` read-only with Node's built-in SQLite (Node 22.13 or later).
 * The connection is kept and reused until `cdrm` replaces the file, so `cdrm watch-directory`
 * works with a running dev server. Throws if it was written with a different schema version.
 */
export const openConundrumDatabase = (path: string): ConundrumDatabase => {
    const { mtimeMs } = statSync(path);
    const open = databases.get(path);
    if (open?.mtimeMs === mtimeMs) {
        return open.db;
    }
    open?.db.close?.();
    const db = new DatabaseSync(path, { readOnly: true }) as unknown as ConundrumDatabase & { close(): void };
    const { user_version } = db.prepare("PRAGMA user_version").get() as { user_version: number };
    if (user_version !== CONUNDRUM_DATABASE_VERSION) {
        db.close();
        throw new Error(
            `${path} has schema version ${user_version}, but this version of @conundrum/ts reads version ${CONUNDRUM_DATABASE_VERSION}. Rebuild it with a matching cdrm.`,
        );
    }
    databases.set(path, { mtimeMs, db });
    return db;
};

/** The project's `blog` settings stored in the database. */
export const readBlogConfig = (db: ConundrumDatabase): Partial<BlogConfig> => {
    const row = db.prepare("SELECT value FROM meta WHERE key = 'blog'").get() as { value: string } | undefined;
    return row ? (JSON.parse(row.value) as Partial<BlogConfig>) : {};
};

interface NoteRow {
    relative_path: string;
    front_matter: string | null;
    tags: string;
    html: string;
}

const toFile = (row: NoteRow): BlogFileSummary => ({
    relative_path: row.relative_path,
    html: row.html,
    tags: JSON.parse(row.tags) as string[],
    front_matter: row.front_matter ? JSON.parse(row.front_matter) : undefined,
});

/** One compiled note by its relative path (e.g. `blog_posts/launch.cdrm`). */
export const getConundrumNote = (db: ConundrumDatabase, relativePath: string): BlogFileSummary | null => {
    const row = db
        .prepare("SELECT relative_path, front_matter, tags, html FROM notes WHERE relative_path = ?")
        .get(relativePath) as NoteRow | undefined;
    return row ? toFile(row) : null;
};

/** Every compiled note, sorted by relative path. */
export const listConundrumNotes = (db: ConundrumDatabase): BlogFileSummary[] =>
    (
        db.prepare("SELECT relative_path, front_matter, tags, html FROM notes ORDER BY relative_path").all() as NoteRow[]
    ).map(toFile);

const SQLITE_HEADER = "SQLite format 3\0";
const outputs = new Map<string, { mtimeMs: number; output: NextJsConundrumOutput }>();

/**
 * Reads `cdrm`'s output for a Next.js app, whichever `blog.storage` wrote it: a SQLite database or
 * a JSON file (told apart by the file's contents, not its name). The result is cached until the
 * file changes, and fits `createBlogModel` directly.
 */
export const loadConundrumOutput = (path: string): NextJsConundrumOutput => {
    const { mtimeMs } = statSync(path);
    const cached = outputs.get(path);
    if (cached && cached.mtimeMs === mtimeMs) {
        return cached.output;
    }
    const bytes = readFileSync(path);
    let output: NextJsConundrumOutput;
    if (bytes.subarray(0, SQLITE_HEADER.length).toString("latin1") === SQLITE_HEADER) {
        const db = openConundrumDatabase(path);
        output = { files: listConundrumNotes(db), blog: readBlogConfig(db) as BlogConfig };
    } else {
        output = JSON.parse(bytes.toString("utf8")) as NextJsConundrumOutput;
    }
    outputs.set(path, { mtimeMs, output });
    return output;
};
