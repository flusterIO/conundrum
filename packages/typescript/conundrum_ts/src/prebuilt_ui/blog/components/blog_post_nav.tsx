import React, { type ReactNode } from "react";
import { type BlogModel, NO_SUBJECT } from "../model/blog_model";
import { blogFilterUrl } from "../model/blog_filter";
import { classNames } from "./shared";

export interface BlogPostNavProps {
    model: BlogModel;
    /** The relative path of the post being read. */
    relativePath: string;
    className?: string;
}

/** The posts before and after this one in its subject, in sidebar order. */
const neighbours = (model: BlogModel, relativePath: string) => {
    const post = model.posts.find((p) => p.relativePath === relativePath);
    const list = post
        ? (model.subjects.find((s) => s.name === (post.subject ?? NO_SUBJECT))?.posts ?? [])
        : [];
    const index = list.findIndex((p) => p.relativePath === relativePath);
    return {
        post,
        previous: index > 0 ? list[index - 1] : undefined,
        next: index >= 0 && index < list.length - 1 ? list[index + 1] : undefined,
    };
};

/** Where a post sits: the blog, then its subject. Put it above the post. */
export const BlogBreadcrumb = ({ model, relativePath, className }: BlogPostNavProps): ReactNode => {
    const { post } = neighbours(model, relativePath);
    return (
        <nav className={classNames("cdrm-blog", "cdrm-blog-breadcrumb", className)} aria-label="Breadcrumb">
            <ol>
                <li>
                    <a href={model.baseUrl}>{model.title}</a>
                </li>
                {post?.subject ? (
                    <li>
                        <a href={blogFilterUrl(model.baseUrl, { subject: post.subject })}>{post.subject}</a>
                    </li>
                ) : null}
            </ol>
        </nav>
    );
};

BlogBreadcrumb.displayName = "BlogBreadcrumb";

/** Links to the previous and next posts in the same subject. Put it below the post. */
export const BlogPostNav = ({ model, relativePath, className }: BlogPostNavProps): ReactNode => {
    const { previous, next } = neighbours(model, relativePath);
    if (!previous && !next) {
        return null;
    }
    return (
        <nav className={classNames("cdrm-blog", "cdrm-blog-post-nav", className)} aria-label="More in this subject">
            {previous ? (
                <a className="cdrm-blog-post-nav-link" href={previous.url} rel="prev" data-direction="previous">
                    <span className="cdrm-blog-post-nav-label">Previous</span>
                    <span className="cdrm-blog-post-nav-title">{previous.title}</span>
                </a>
            ) : null}
            {next ? (
                <a className="cdrm-blog-post-nav-link" href={next.url} rel="next" data-direction="next">
                    <span className="cdrm-blog-post-nav-label">Next</span>
                    <span className="cdrm-blog-post-nav-title">{next.title}</span>
                </a>
            ) : null}
        </nav>
    );
};

BlogPostNav.displayName = "BlogPostNav";
