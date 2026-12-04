import React, { type ReactNode } from "react";
import { type BlogModel, type BlogPost } from "../model/blog_model";
import { type BlogFilter, blogFilterUrl, filterBlogPosts, isFiltering } from "../model/blog_filter";
import { PostMeta, SubjectSwatch, classNames } from "./shared";

export interface BlogIndexProps {
    model: BlogModel;
    /** What to show, usually from the URL: see `blogFilterFromSearchParams`. */
    filter?: BlogFilter;
    className?: string;
}

/** The lead featured post: large, with its cover beside it. */
export const BlogLeadPost = ({ post }: { post: BlogPost }): ReactNode => (
    <article className="cdrm-blog-lead" data-has-cover={post.cover ? "" : undefined}>
        <div className="cdrm-blog-lead-text">
            <PostMeta post={post} />
            <h2 className="cdrm-blog-lead-title">
                <a className="cdrm-blog-stretched-link" href={post.url}>
                    {post.title}
                </a>
            </h2>
            <p className="cdrm-blog-lead-summary">{post.summary}</p>
        </div>
        {post.cover ? (
            <div className="cdrm-blog-lead-cover">
                <img src={post.cover.src} alt={post.cover.alt} decoding="async" />
            </div>
        ) : null}
    </article>
);

BlogLeadPost.displayName = "BlogLeadPost";

/** One post in a list: title, summary, details, and its cover as a thumbnail. */
export const BlogPostEntry = ({
    post,
    showSubject = true,
}: {
    post: BlogPost;
    showSubject?: boolean;
}): ReactNode => (
    <article className="cdrm-blog-entry" data-has-cover={post.cover ? "" : undefined}>
        <div className="cdrm-blog-entry-text">
            <h3 className="cdrm-blog-entry-title">
                <a className="cdrm-blog-stretched-link" href={post.url}>
                    {post.title}
                </a>
            </h3>
            <p className="cdrm-blog-entry-summary">{post.summary}</p>
            <PostMeta post={post} showSubject={showSubject} />
        </div>
        {post.cover ? (
            <div className="cdrm-blog-entry-cover">
                <img src={post.cover.src} alt="" loading="lazy" decoding="async" />
            </div>
        ) : null}
    </article>
);

BlogPostEntry.displayName = "BlogPostEntry";

const slugify = (s: string): string =>
    s.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "");

const plural = (n: number, word: string): string => `${n} ${word}${n === 1 ? "" : "s"}`;

/** The heading of a filtered index: where you are, how many posts match, and the subject's topics. */
const FilterHeader = ({
    model,
    filter,
    count,
}: {
    model: BlogModel;
    filter: BlogFilter;
    count: number;
}): ReactNode => {
    const subject = filter.subject
        ? model.subjects.find((s) => s.name === filter.subject)
        : undefined;
    const heading = filter.query
        ? "Search"
        : filter.tag
          ? filter.tag
          : (filter.topic ?? filter.subject ?? model.title);
    const summary = filter.query
        ? `${plural(count, "post")} ${count === 1 ? "matches" : "match"} “${filter.query}”`
        : plural(count, "post");
    // Topics are only worth filtering by when at least one groups several posts.
    const topics =
        subject && !filter.query && subject.topics.some((t) => t.count > 1) ? subject.topics : [];

    return (
        <header className="cdrm-blog-header">
            <nav className="cdrm-blog-breadcrumb" aria-label="Breadcrumb">
                <ol>
                    <li>
                        <a href={model.baseUrl}>{model.title}</a>
                    </li>
                    {filter.topic && filter.subject ? (
                        <li>
                            <a href={blogFilterUrl(model.baseUrl, { subject: filter.subject })}>
                                {filter.subject}
                            </a>
                        </li>
                    ) : null}
                </ol>
            </nav>
            <h1 className="cdrm-blog-title">
                {subject && !filter.topic && !filter.query ? <SubjectSwatch color={subject.color} /> : null}
                {heading}
            </h1>
            <p className="cdrm-blog-description">{summary}</p>
            {topics.length > 0 ? (
                <ul className="cdrm-blog-topics" aria-label={`Topics in ${subject!.name}`}>
                    <li>
                        <a
                            className="cdrm-blog-topic"
                            href={blogFilterUrl(model.baseUrl, { subject: subject!.name })}
                            aria-current={!filter.topic ? "page" : undefined}
                        >
                            All
                        </a>
                    </li>
                    {topics.map((t) => (
                        <li key={t.name}>
                            <a
                                className="cdrm-blog-topic"
                                href={blogFilterUrl(model.baseUrl, { subject: subject!.name, topic: t.name })}
                                aria-current={filter.topic === t.name ? "page" : undefined}
                            >
                                {t.name}
                                <span className="cdrm-blog-count">{t.count}</span>
                            </a>
                        </li>
                    ))}
                </ul>
            ) : null}
        </header>
    );
};

/**
 * The blog's index: the title, the featured posts, then each subject's other posts (up to
 * `posts_per_subject`, with a link to the rest). With a filter, it shows the matching posts
 * instead, with a breadcrumb back and the subject's topics.
 */
export const BlogIndex = ({ model, filter = {}, className }: BlogIndexProps): ReactNode => {
    const filtering = isFiltering(filter);
    const [lead, ...moreFeatured] = filtering ? [] : model.featured;
    const featuredPaths = new Set(filtering ? [] : model.featured.map((p) => p.relativePath));
    const posts = filtering ? filterBlogPosts(model, filter) : [];
    // Inside one subject, every post shares it, so entries leave it out.
    const showSubject = !filter.subject;

    return (
        <div className={classNames("cdrm-blog", "cdrm-blog-index", className)}>
            {filtering ? (
                <FilterHeader model={model} filter={filter} count={posts.length} />
            ) : (
                <header className="cdrm-blog-header">
                    <h1 className="cdrm-blog-title">{model.title}</h1>
                    {model.description ? <p className="cdrm-blog-description">{model.description}</p> : null}
                </header>
            )}

            {lead ? <BlogLeadPost post={lead} /> : null}

            {moreFeatured.length > 0 ? (
                <ul className="cdrm-blog-featured-list" aria-label="More featured posts">
                    {moreFeatured.map((p) => (
                        <li key={p.relativePath}>
                            <BlogPostEntry post={p} />
                        </li>
                    ))}
                </ul>
            ) : null}

            {filtering ? (
                posts.length > 0 ? (
                    <section className="cdrm-blog-list-section" aria-label="Posts">
                        <ul className="cdrm-blog-list">
                            {posts.map((p) => (
                                <li key={p.relativePath}>
                                    <BlogPostEntry post={p} showSubject={showSubject} />
                                </li>
                            ))}
                        </ul>
                    </section>
                ) : (
                    <p className="cdrm-blog-empty">
                        {filter.query ? "Try fewer or different words, or " : "Nothing here yet. "}
                        <a href={model.baseUrl}>{filter.query ? "browse every post" : "show every post"}</a>.
                    </p>
                )
            ) : (
                model.subjects.map((subject) => {
                    const rest = subject.posts.filter((p) => !featuredPaths.has(p.relativePath));
                    if (rest.length === 0) {
                        return null;
                    }
                    const shown = rest.slice(0, model.postsPerSubject);
                    const id = `cdrm-blog-subject-${slugify(subject.name)}`;
                    return (
                        <section key={subject.name} className="cdrm-blog-group" aria-labelledby={id}>
                            <div className="cdrm-blog-group-header">
                                <h2 className="cdrm-blog-group-title" id={id}>
                                    <SubjectSwatch color={subject.color} />
                                    {subject.name}
                                </h2>
                                {shown.length < rest.length ? (
                                    <a
                                        className="cdrm-blog-group-more"
                                        href={blogFilterUrl(model.baseUrl, { subject: subject.name })}
                                    >
                                        All {subject.posts.length} posts
                                    </a>
                                ) : null}
                            </div>
                            <ul className="cdrm-blog-list">
                                {shown.map((p) => (
                                    <li key={p.relativePath}>
                                        <BlogPostEntry post={p} showSubject={false} />
                                    </li>
                                ))}
                            </ul>
                        </section>
                    );
                })
            )}
        </div>
    );
};

BlogIndex.displayName = "BlogIndex";
