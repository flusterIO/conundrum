import React, { type CSSProperties, type ReactNode } from "react";
import { type BlogPost } from "../model/blog_model";

/** Sets `--cdrm-subject` for a subject's marker. */
export const subjectStyle = (color: string): CSSProperties =>
    ({ "--cdrm-subject": color }) as CSSProperties;

export const SubjectSwatch = ({ color }: { color: string }): ReactNode => (
    <span className="cdrm-blog-swatch" style={subjectStyle(color)} aria-hidden="true" />
);

SubjectSwatch.displayName = "SubjectSwatch";

export const readingTime = (minutes: number): string => `${minutes} min read`;

/** A post's subject, topic and reading time. */
export const PostMeta = ({
    post,
    showSubject = true,
}: {
    post: BlogPost;
    showSubject?: boolean;
}): ReactNode => (
    <p className="cdrm-blog-meta">
        {showSubject && post.subject ? (
            <span className="cdrm-blog-meta-subject">
                <SubjectSwatch color={post.color} />
                {post.subject}
            </span>
        ) : null}
        {post.topic ? <span>{post.topic}</span> : null}
        <span>{readingTime(post.readingMinutes)}</span>
    </p>
);

PostMeta.displayName = "PostMeta";

export const SearchIcon = (): ReactNode => (
    <svg
        className="cdrm-blog-search-icon"
        viewBox="0 0 24 24"
        width="16"
        height="16"
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinecap="round"
        strokeLinejoin="round"
        aria-hidden="true"
    >
        <circle cx="11" cy="11" r="7" />
        <path d="m20 20-3.5-3.5" />
    </svg>
);

SearchIcon.displayName = "SearchIcon";

export const classNames = (...names: (string | false | null | undefined)[]): string =>
    names.filter(Boolean).join(" ");
