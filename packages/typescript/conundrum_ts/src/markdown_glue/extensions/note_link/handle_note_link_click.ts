export const handleNoteLinkClick = (e: Event) => {
    // The link itself, even when the click landed on formatting inside it.
    const target = (e.currentTarget ?? e.target) as HTMLAnchorElement;
    const noteId = target.getAttribute("data-note-id-referencing");
    const domId = target.getAttribute("data-dom-id");
    window.dispatchEvent(
        new CustomEvent("cdrm-note-id-link-click", {
            detail: {
                noteId,
                domId,
            },
        }),
    );
};
