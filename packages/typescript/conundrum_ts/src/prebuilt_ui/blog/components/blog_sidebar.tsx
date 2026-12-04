import React, { type ReactNode } from "react";
import { type BlogModel, NO_SUBJECT } from "../model/blog_model";
import { type BlogFilter, blogFilterUrl, isFiltering } from "../model/blog_filter";
import { SearchIcon, SubjectSwatch, classNames, subjectStyle } from "./shared";

export interface BlogSidebarProps {
    model: BlogModel;
    /** What the index is showing, to mark the current subject or tag. */
    filter?: BlogFilter;
    /** The relative path of the post being read, on post pages. Its subject opens to list its posts. */
    activePost?: string | null;
    /** Shown at the top, e.g. your logo linking home. */
    banner?: ReactNode;
    /** Prefix for element ids, so two copies of the sidebar can share a page. */
    idPrefix?: string;
    className?: string;
}

const current = (yes: boolean): "page" | undefined => (yes ? "page" : undefined);

/**
 * The blog's navigation: search, every subject with its post count, and tags. The subject being
 * read opens to list its posts. Plain links and a GET form, so it works without JavaScript.
 */
export const BlogSidebar = ({
    model,
    filter = {},
    activePost = null,
    banner,
    idPrefix = "cdrm-blog",
    className,
}: BlogSidebarProps): ReactNode => {
    const post = activePost ? model.posts.find((p) => p.relativePath === activePost) : undefined;
    const openSubject = post ? (post.subject ?? NO_SUBJECT) : (filter.subject ?? null);
    const onIndex = !activePost;
    const total = model.posts.length;

    return (
        <nav className={classNames("cdrm-blog", "cdrm-blog-sidebar", className)} aria-label="Blog">
            {banner ? <div className="cdrm-blog-sidebar-banner">{banner}</div> : null}

            <form className="cdrm-blog-search" role="search" action={model.baseUrl} method="get">
                <label htmlFor={`${idPrefix}-search`} className="cdrm-blog-visually-hidden">
                    Search posts
                </label>
                <SearchIcon />
                <input
                    id={`${idPrefix}-search`}
                    className="cdrm-blog-search-input"
                    type="search"
                    name="q"
                    placeholder="Search posts"
                    defaultValue={filter.query ?? ""}
                    autoComplete="off"
                />
            </form>

            <ul className="cdrm-blog-nav-list">
                <li>
                    <a
                        className="cdrm-blog-nav-link"
                        href={model.baseUrl}
                        aria-current={current(onIndex && !isFiltering(filter))}
                    >
                        <span className="cdrm-blog-nav-label">All posts</span>
                        <span className="cdrm-blog-count">{total}</span>
                    </a>
                </li>
            </ul>

            <h2 className="cdrm-blog-nav-heading" id={`${idPrefix}-subjects`}>
                Subjects
            </h2>
            <ul className="cdrm-blog-nav-list" aria-labelledby={`${idPrefix}-subjects`}>
                {model.subjects.map((subject) => {
                    const open = subject.name === openSubject;
                    return (
                        <li key={subject.name}>
                            <a
                                className="cdrm-blog-nav-link"
                                href={blogFilterUrl(model.baseUrl, { subject: subject.name })}
                                aria-current={current(
                                    onIndex && filter.subject === subject.name && !filter.topic && !filter.tag && !filter.query,
                                )}
                                data-open={open ? "" : undefined}
                            >
                                <SubjectSwatch color={subject.color} />
                                <span className="cdrm-blog-nav-label">{subject.name}</span>
                                <span className="cdrm-blog-count">{subject.posts.length}</span>
                            </a>
                            {open ? (
                                <ul className="cdrm-blog-nav-posts" style={subjectStyle(subject.color)}>
                                    {subject.posts.map((p) => (
                                        <li key={p.relativePath}>
                                            <a
                                                className="cdrm-blog-nav-post"
                                                href={p.url}
                                                aria-current={current(p.relativePath === activePost)}
                                            >
                                                {p.title}
                                            </a>
                                        </li>
                                    ))}
                                </ul>
                            ) : null}
                        </li>
                    );
                })}
            </ul>

            {model.tags.length > 0 ? (
                <>
                    <h2 className="cdrm-blog-nav-heading" id={`${idPrefix}-tags`}>
                        Tags
                    </h2>
                    <ul className="cdrm-blog-tags" aria-labelledby={`${idPrefix}-tags`}>
                        {model.tags.map((tag) => (
                            <li key={tag.name}>
                                <a
                                    className="cdrm-blog-tag"
                                    href={blogFilterUrl(model.baseUrl, { tag: tag.name })}
                                    aria-current={current(onIndex && filter.tag === tag.name)}
                                >
                                    {tag.name}
                                </a>
                            </li>
                        ))}
                    </ul>
                </>
            ) : null}
        </nav>
    );
};

BlogSidebar.displayName = "BlogSidebar";
