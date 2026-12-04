const PLOTLY_CDN = "https://cdn.plot.ly/plotly-3.4.0.min.js";
(() => {
  const win = window;
  if (win.__cdrmPlotGlue) {
    return;
  }
  win.__cdrmPlotGlue = true;
  let loading = null;
  const drawn = /* @__PURE__ */ new WeakMap();
  function loadPlotly() {
    if (win.Plotly) {
      return Promise.resolve(win.Plotly);
    }
    if (!loading) {
      if (win.cdrmLoadPlotly) {
        loading = win.cdrmLoadPlotly().then(() => win.Plotly);
      } else {
        loading = new Promise((resolve, reject) => {
          const script = document.createElement("script");
          script.src = PLOTLY_CDN;
          script.async = true;
          script.onload = () => resolve(win.Plotly);
          script.onerror = () => reject(new Error("plotly.js couldn't be loaded."));
          document.head.appendChild(script);
        });
      }
    }
    return loading;
  }
  function isDark() {
    return document.body.classList.contains("dark") || document.documentElement.classList.contains("dark");
  }
  function isObject(value) {
    return typeof value === "object" && value !== null && !Array.isArray(value);
  }
  function merge(base, patch) {
    for (const [key, value] of Object.entries(patch)) {
      const current = base[key];
      if (isObject(current) && isObject(value)) {
        merge(current, value);
      } else if (current === void 0) {
        base[key] = value;
      }
    }
    return base;
  }
  function resolveColor(color, probe) {
    probe.style.color = "";
    probe.style.color = color;
    return getComputedStyle(probe).color || color;
  }
  function withAlpha(color, alpha) {
    const parts = color.match(/[\d.]+/g);
    if (!parts || parts.length < 3) {
      return color;
    }
    return `rgba(${parts[0]}, ${parts[1]}, ${parts[2]}, ${alpha})`;
  }
  function applyColorscale(trace, colorscale) {
    const type = trace.type;
    if ((type === "surface" || type === "heatmap" || type === "contour") && !trace.colorscale) {
      trace.colorscale = colorscale;
    }
    for (const key of ["marker", "line"]) {
      const part = trace[key];
      if (isObject(part) && Array.isArray(part.color) && !part.colorscale) {
        part.colorscale = colorscale;
      }
    }
  }
  function themed(spec, el) {
    const theme = isDark() ? spec.themes.dark : spec.themes.light;
    const probe = document.createElement("span");
    probe.style.display = "none";
    el.appendChild(probe);
    const colorway = theme.colorway.map((c) => resolveColor(c, probe));
    const colorscale = theme.colorscale.map((stop) => [stop.position, resolveColor(stop.color, probe)]);
    probe.remove();
    const style = getComputedStyle(el);
    const text = style.color;
    const grid = withAlpha(text, 0.15);
    const transparent = "rgba(0, 0, 0, 0)";
    const axis = { gridcolor: grid, linecolor: grid, zerolinecolor: grid, color: text };
    const data = spec.data.map((trace) => {
      const copy = structuredClone(trace);
      applyColorscale(copy, colorscale);
      return copy;
    });
    const layout = merge(structuredClone(spec.layout), {
      paper_bgcolor: transparent,
      plot_bgcolor: transparent,
      font: { color: text, family: style.fontFamily },
      colorway,
      xaxis: axis,
      yaxis: axis
    });
    if (spec.is3d) {
      const sceneAxis = { ...axis, backgroundcolor: transparent };
      layout.scene = merge(isObject(layout.scene) ? layout.scene : {}, {
        bgcolor: transparent,
        xaxis: sceneAxis,
        yaxis: sceneAxis,
        zaxis: sceneAxis
      });
    }
    return { data, layout };
  }
  const config = {
    responsive: true,
    displaylogo: false,
    modeBarButtonsToRemove: ["lasso2d", "select2d"],
    toImageButtonOptions: { format: "png", scale: 2 }
  };
  function showError(el, message) {
    el.textContent = message;
    el.style.display = "flex";
    el.style.alignItems = "center";
    el.style.justifyContent = "center";
    el.style.opacity = "0.7";
  }
  async function draw(el, force) {
    const raw = el.getAttribute("data-cdrm-plot");
    if (!raw || !force && drawn.get(el) === raw) {
      return;
    }
    let spec;
    try {
      spec = JSON.parse(raw);
    } catch {
      return showError(el, "This plot's data couldn't be read.");
    }
    try {
      const plotly = await loadPlotly();
      const { data, layout } = themed(spec, el);
      await plotly.react(el, data, layout, config);
      drawn.set(el, raw);
    } catch (e) {
      console.error("Conundrum couldn't draw a plot:", e);
      showError(el, "Plots need plotly.js, which couldn't be loaded. Check your connection and reload.");
    }
  }
  function drawAll(force = false) {
    const plots = document.getElementsByClassName("cdrm-plot-canvas");
    for (let i = 0; i < plots.length; i++) {
      void draw(plots.item(i), force);
    }
  }
  function resizeAll() {
    if (!win.Plotly) {
      return;
    }
    const plots = document.getElementsByClassName("cdrm-plot-canvas");
    for (let i = 0; i < plots.length; i++) {
      const el = plots.item(i);
      if (drawn.has(el)) {
        win.Plotly.Plots.resize(el);
      }
    }
  }
  const themeObserver = new MutationObserver(() => drawAll(true));
  for (const el of [document.documentElement, document.body]) {
    themeObserver.observe(el, { attributes: true, attributeFilter: ["class", "data-cdrm-theme"] });
  }
  drawAll();
  window.addEventListener("cdrm-content-loaded", () => setTimeout(() => drawAll(), 0));
  window.addEventListener("cdrm-manual-resize", resizeAll);
})();
//# sourceMappingURL=plot.es.js.map
