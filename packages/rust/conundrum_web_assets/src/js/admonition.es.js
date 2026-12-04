function handleConundrumAdmonitionHeight(container) {
  const bodyContainer = container.querySelector(".cdrm-admon-body-container");
  const body = container.querySelector(".cdrm-admon-body");
  body.style.height = "auto";
  body.style.transition = "max-height 500ms ease-in-out";
  const bodyHeight = body.getBoundingClientRect().height;
  bodyContainer.style.maxHeight = `${bodyHeight}px`;
}
function applyAdmonitionClickListeners() {
  let ems = document.getElementsByClassName("cdrm-admon-title-group");
  for (var i = 0; i < ems.length; i++) {
    const item = ems.item(i);
    item?.addEventListener("click", (e) => {
    });
  }
}
function handleConundrumAdmonitionResize() {
  const ems = document.getElementsByClassName("cdrm-admon");
  for (var i = 0; i < ems.length; i++) {
    const item = ems.item(i);
    if (item.getAttribute("data-cdrm-folded") === "false" && item.getAttribute("data-cdrm-foldable") === "true") {
      handleConundrumAdmonitionHeight(item);
    }
  }
}
function observeConundrumAdmonitionContent() {
  const ems = document.getElementsByClassName("cdrm-admon");
  for (var i = 0; i < ems.length; i++) {
    const item = ems.item(i);
    const body = item.querySelector(".cdrm-admon-body");
    if (!body) {
      continue;
    }
    observeContentHeight(body, () => {
      if (item.getAttribute("data-cdrm-folded") === "false" && item.getAttribute("data-cdrm-foldable") === "true") {
        const bodyContainer = item.querySelector(".cdrm-admon-body-container");
        if (bodyContainer) {
          withoutTransition(bodyContainer, () => handleConundrumAdmonitionHeight(item));
        }
      }
    });
  }
}
const observedAdmonitionBodies = /* @__PURE__ */ new WeakSet();
function observeContentHeight(target, onChange) {
  if (typeof ResizeObserver === "undefined" || observedAdmonitionBodies.has(target)) {
    return;
  }
  observedAdmonitionBodies.add(target);
  let frame;
  const observer = new ResizeObserver(() => {
    if (typeof frame !== "undefined") {
      return;
    }
    frame = requestAnimationFrame(() => {
      frame = void 0;
      if (!target.isConnected) {
        observer.disconnect();
        return;
      }
      onChange();
    });
  });
  observer.observe(target);
}
function withoutTransition(em, update) {
  const previous = em.style.transition;
  em.style.transition = "none";
  update();
  void em.offsetHeight;
  em.style.transition = previous;
}
(() => {
  applyAdmonitionClickListeners();
  observeConundrumAdmonitionContent();
  window.addEventListener("resize", handleConundrumAdmonitionResize);
  window.addEventListener("cdrm-manual-resize", handleConundrumAdmonitionResize);
  window.addEventListener("cdrm-content-loaded", applyAdmonitionClickListeners);
  window.addEventListener("cdrm-content-loaded", observeConundrumAdmonitionContent);
})();
//# sourceMappingURL=admonition.es.js.map
