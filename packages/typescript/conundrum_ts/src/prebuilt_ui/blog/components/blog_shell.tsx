import React, { type ReactNode } from "react";
import { BlogSidebar, type BlogSidebarProps } from "./blog_sidebar";
import { classNames } from "./shared";

export interface BlogShellProps extends Omit<BlogSidebarProps, "idPrefix" | "className"> {
    children: ReactNode;
    className?: string;
}

/**
 * The blog's page layout: the sidebar beside the content on wide screens, and a "Browse" menu
 * above it on narrow ones. Both are in the server-rendered HTML and CSS picks one, so nothing
 * moves once the page has loaded. The page scrolls normally; the sidebar stays in place.
 */
export const BlogShell = ({ children, className, banner, ...sidebar }: BlogShellProps): ReactNode => (
    <div className={classNames("cdrm-blog", "cdrm-blog-shell", className)}>
        <aside className="cdrm-blog-shell-sidebar">
            <BlogSidebar {...sidebar} banner={banner} idPrefix="cdrm-blog-sidebar" />
        </aside>
        <div className="cdrm-blog-shell-content">
            <div className="cdrm-blog-mobile-bar">
                {banner ? <div className="cdrm-blog-mobile-banner">{banner}</div> : null}
                <details className="cdrm-blog-mobile-menu">
                    <summary className="cdrm-blog-mobile-toggle">Browse</summary>
                    <div className="cdrm-blog-mobile-panel">
                        <BlogSidebar {...sidebar} idPrefix="cdrm-blog-mobile" />
                    </div>
                </details>
            </div>
            <main className="cdrm-blog-main">{children}</main>
        </div>
    </div>
);

BlogShell.displayName = "BlogShell";
