// This logic was duplicated in the conundrum/ts crate. Delete this and import things directly from there.
export function handleConundrumAdmonitionHeight(container: HTMLDivElement) {
    const bodyContainer = container.querySelector(".cdrm-admon-body-container") as HTMLDivElement;
    const body = container.querySelector(".cdrm-admon-body") as HTMLDivElement;
    body.style.height = 'auto';
    body.style.transition = 'max-height 500ms ease-in-out';
    const bodyHeight = body.getBoundingClientRect().height;
    bodyContainer.style.maxHeight = `${bodyHeight}px`
}

export function applyAdmonitionClickListeners() {

    let ems = document.getElementsByClassName("cdrm-admon-title-group") as HTMLCollectionOf<HTMLDivElement>;
    for (var i = 0; i < ems.length; i++) {
        const item = ems.item(i);
        item?.addEventListener("click", (e) => {

        })
    }
}


export function handleConundrumAdmonitionResize() {
    const ems = document.getElementsByClassName("cdrm-admon");
    for (var i = 0; i < ems.length; i++) {
        const item = ems.item(i) as HTMLDivElement;
        if (item.getAttribute("data-cdrm-folded") === "false" && item.getAttribute("data-cdrm-foldable") === "true") {
            handleConundrumAdmonitionHeight(item)
        }
    }
}

/// Keeps open foldable admonitions sized to their content as it changes (typing, math rendering,
/// images loading), immediately rather than through the max-height transition.
export function observeConundrumAdmonitionContent() {
    const ems = document.getElementsByClassName("cdrm-admon");
    for (var i = 0; i < ems.length; i++) {
        const item = ems.item(i) as HTMLDivElement;
        const body = item.querySelector(".cdrm-admon-body");
        if (!body) {
            continue;
        }
        observeContentHeight(body, () => {
            if (item.getAttribute("data-cdrm-folded") === "false" && item.getAttribute("data-cdrm-foldable") === "true") {
                const bodyContainer = item.querySelector(".cdrm-admon-body-container") as HTMLDivElement | null;
                if (bodyContainer) {
                    withoutTransition(bodyContainer, () => handleConundrumAdmonitionHeight(item));
                }
            }
        });
    }
}

// Self-contained copies of conundrum_ts's observeContentHeight/withoutTransition: this glue is built
// on its own and can't rely on that package's build being newer than this one.
const observedAdmonitionBodies = new WeakSet<Element>();

function observeContentHeight(target: Element, onChange: () => void) {
    if (typeof ResizeObserver === "undefined" || observedAdmonitionBodies.has(target)) {
        return;
    }
    observedAdmonitionBodies.add(target);
    let frame: number | undefined;
    const observer = new ResizeObserver(() => {
        if (typeof frame !== "undefined") {
            return;
        }
        frame = requestAnimationFrame(() => {
            frame = undefined;
            if (!target.isConnected) {
                observer.disconnect();
                return;
            }
            onChange();
        });
    });
    observer.observe(target);
}

function withoutTransition(em: HTMLElement, update: () => void) {
    const previous = em.style.transition;
    em.style.transition = "none";
    update();
    void em.offsetHeight;
    em.style.transition = previous;
}
