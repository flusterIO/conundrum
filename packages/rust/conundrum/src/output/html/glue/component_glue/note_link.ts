const handleNoteLinkClick = (e: Event) => {
    // `e.target` can be an element nested inside the link (`[**bold**](note:x)`), so walk up to it.
    const link = (e.target as Element | null)?.closest("[data-note-id-referencing]");
    const noteId = link?.getAttribute("data-note-id-referencing");
    if (!noteId) {
        return;
    }
    e.preventDefault();
    window.dispatchEvent(new CustomEvent("cdrm-note-id-link-click", {
        detail: {
            noteId
        }
    }))
}
