export const onIconDocsInputChange = (e: Event) => {
    const target = e.currentTarget as HTMLInputElement | undefined;
    if (!target) {
        console.error("Could not locate source of docs input change.");
        return;
    }

    if (window.conundrum.searchConundrumIconsAndAppendToContainer) {
        window.conundrum.searchConundrumIconsAndAppendToContainer(target.value);
    } else {
        console.error(
            "Tried to call window.conundrum.searchConundrumIconsAndAppendToContainer but the function doesn't exist.",
        );
    }
};
