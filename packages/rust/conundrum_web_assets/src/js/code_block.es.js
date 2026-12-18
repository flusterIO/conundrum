const applyCopyConundrumCodeBlockListeners = () => {
  const ems = document.getElementsByClassName("cdrm-codeblock");
  for (var i2 = 0; i2 < ems.length; i2++) {
    const item = ems.item(i2);
    item.addEventListener("mouseenter", (e) => {
      e.target.classList.add("hovered");
    });
    item.addEventListener("mouseleave", (e) => {
      e.target.classList.add("hovered");
    });
  }
  const icons = document.getElementsByClassName("cdrm-codeblock-icon");
  for (var i2 = 0; i2 < icons.length; i2++) {
    const item = icons.item(i2);
    item.addEventListener("click", async (e) => {
      Promise.resolve().then(() => methods).then((a) => a.onCopyCodeBlockClick(e));
    });
  }
};
(() => {
  applyCopyConundrumCodeBlockListeners();
  window.addEventListener("cdrm-content-loaded", applyCopyConundrumCodeBlockListeners);
})();
const l = {
  fatal: 0,
  error: 0,
  warn: 1,
  log: 2,
  info: 3,
  success: 3,
  fail: 3,
  debug: 4,
  trace: 5,
  verbose: Number.POSITIVE_INFINITY
}, d = {
  // Silent
  silent: {
    level: -1
  },
  // Level 0
  fatal: {
    level: l.fatal
  },
  error: {
    level: l.error
  },
  // Level 1
  warn: {
    level: l.warn
  },
  // Level 2
  log: {
    level: l.log
  },
  // Level 3
  info: {
    level: l.info
  },
  success: {
    level: l.success
  },
  fail: {
    level: l.fail
  },
  ready: {
    level: l.info
  },
  start: {
    level: l.info
  },
  box: {
    level: l.info
  },
  // Level 4
  debug: {
    level: l.debug
  },
  // Level 5
  trace: {
    level: l.trace
  },
  // Verbose
  verbose: {
    level: l.verbose
  }
};
function f(s) {
  if (s === null || typeof s != "object")
    return false;
  const t = Object.getPrototypeOf(s);
  return t !== null && t !== Object.prototype && Object.getPrototypeOf(t) !== null || Symbol.iterator in s ? false : Symbol.toStringTag in s ? Object.prototype.toString.call(s) === "[object Module]" : true;
}
function g(s, t, e = ".", r) {
  if (!f(t))
    return g(s, {}, e);
  const o = Object.assign({}, t);
  for (const n in s) {
    if (n === "__proto__" || n === "constructor")
      continue;
    const p2 = s[n];
    p2 != null && (Array.isArray(p2) && Array.isArray(o[n]) ? o[n] = [...p2, ...o[n]] : f(p2) && f(o[n]) ? o[n] = g(
      p2,
      o[n],
      (e ? `${e}.` : "") + n.toString()
    ) : o[n] = p2);
  }
  return o;
}
function m(s) {
  return (...t) => (
    // eslint-disable-next-line unicorn/no-array-reduce
    t.reduce((e, r) => g(e, r, ""), {})
  );
}
const w$1 = m();
function v(s) {
  return Object.prototype.toString.call(s) === "[object Object]";
}
function L$1(s) {
  return !(!v(s) || !s.message && !s.args || s.stack);
}
let h$1 = false;
const y$1 = [];
class i {
  options;
  _lastLog;
  _mockFn;
  /**
   * Creates an instance of Consola with specified options or defaults.
   *
   * @param {Partial<ConsolaOptions>} [options={}] - Configuration options for the Consola instance.
   */
  constructor(t = {}) {
    const e = t.types || d;
    this.options = w$1(
      {
        ...t,
        defaults: { ...t.defaults },
        level: u(t.level, e),
        reporters: [...t.reporters || []]
      },
      {
        types: d,
        throttle: 1e3,
        throttleMin: 5,
        formatOptions: {
          date: true,
          colors: false,
          compact: true
        }
      }
    );
    for (const r in e) {
      const o = {
        type: r,
        ...this.options.defaults,
        ...e[r]
      };
      this[r] = this._wrapLogFn(o), this[r].raw = this._wrapLogFn(
        o,
        true
      );
    }
    this.options.mockFn && this.mockTypes(), this._lastLog = {};
  }
  /**
   * Gets the current log level of the Consola instance.
   *
   * @returns {number} The current log level.
   */
  get level() {
    return this.options.level;
  }
  /**
   * Sets the minimum log level that will be output by the instance.
   *
   * @param {number} level - The new log level to set.
   */
  set level(t) {
    this.options.level = u(
      t,
      this.options.types,
      this.options.level
    );
  }
  /**
   * Displays a prompt to the user and returns the response.
   * Throw an error if `prompt` is not supported by the current configuration.
   *
   * @template T
   * @param {string} message - The message to display in the prompt.
   * @param {T} [opts] - Optional options for the prompt. See {@link PromptOptions}.
   * @returns {promise<T>} A promise that infer with the prompt options. See {@link PromptOptions}.
   */
  prompt(t, e) {
    if (!this.options.prompt)
      throw new Error("prompt is not supported!");
    return this.options.prompt(t, e);
  }
  /**
   * Creates a new instance of Consola, inheriting options from the current instance, with possible overrides.
   *
   * @param {Partial<ConsolaOptions>} options - Optional overrides for the new instance. See {@link ConsolaOptions}.
   * @returns {ConsolaInstance} A new Consola instance. See {@link ConsolaInstance}.
   */
  create(t) {
    const e = new i({
      ...this.options,
      ...t
    });
    return this._mockFn && e.mockTypes(this._mockFn), e;
  }
  /**
   * Creates a new Consola instance with the specified default log object properties.
   *
   * @param {InputLogObject} defaults - Default properties to include in any log from the new instance. See {@link InputLogObject}.
   * @returns {ConsolaInstance} A new Consola instance. See {@link ConsolaInstance}.
   */
  withDefaults(t) {
    return this.create({
      ...this.options,
      defaults: {
        ...this.options.defaults,
        ...t
      }
    });
  }
  /**
   * Creates a new Consola instance with a specified tag, which will be included in every log.
   *
   * @param {string} tag - The tag to include in each log of the new instance.
   * @returns {ConsolaInstance} A new Consola instance. See {@link ConsolaInstance}.
   */
  withTag(t) {
    return this.withDefaults({
      tag: this.options.defaults.tag ? this.options.defaults.tag + ":" + t : t
    });
  }
  /**
   * Adds a custom reporter to the Consola instance.
   * Reporters will be called for each log message, depending on their implementation and log level.
   *
   * @param {ConsolaReporter} reporter - The reporter to add. See {@link ConsolaReporter}.
   * @returns {Consola} The current Consola instance.
   */
  addReporter(t) {
    return this.options.reporters.push(t), this;
  }
  /**
   * Removes a custom reporter from the Consola instance.
   * If no reporter is specified, all reporters will be removed.
   *
   * @param {ConsolaReporter} reporter - The reporter to remove. See {@link ConsolaReporter}.
   * @returns {Consola} The current Consola instance.
   */
  removeReporter(t) {
    if (t) {
      const e = this.options.reporters.indexOf(t);
      if (e !== -1)
        return this.options.reporters.splice(e, 1);
    } else
      this.options.reporters.splice(0);
    return this;
  }
  /**
   * Replaces all reporters of the Consola instance with the specified array of reporters.
   *
   * @param {ConsolaReporter[]} reporters - The new reporters to set. See {@link ConsolaReporter}.
   * @returns {Consola} The current Consola instance.
   */
  setReporters(t) {
    return this.options.reporters = Array.isArray(t) ? t : [t], this;
  }
  wrapAll() {
    this.wrapConsole(), this.wrapStd();
  }
  restoreAll() {
    this.restoreConsole(), this.restoreStd();
  }
  /**
   * Overrides console methods with Consola logging methods for consistent logging.
   */
  wrapConsole() {
    for (const t in this.options.types)
      console["__" + t] || (console["__" + t] = console[t]), console[t] = this[t].raw;
  }
  /**
   * Restores the original console methods, removing Consola overrides.
   */
  restoreConsole() {
    for (const t in this.options.types)
      console["__" + t] && (console[t] = console["__" + t], delete console["__" + t]);
  }
  /**
   * Overrides standard output and error streams to redirect them through Consola.
   */
  wrapStd() {
    this._wrapStream(this.options.stdout, "log"), this._wrapStream(this.options.stderr, "log");
  }
  _wrapStream(t, e) {
    t && (t.__write || (t.__write = t.write), t.write = (r) => {
      this[e].raw(String(r).trim());
    });
  }
  /**
   * Restores the original standard output and error streams, removing the Consola redirection.
   */
  restoreStd() {
    this._restoreStream(this.options.stdout), this._restoreStream(this.options.stderr);
  }
  _restoreStream(t) {
    t && t.__write && (t.write = t.__write, delete t.__write);
  }
  /**
   * Pauses logging, queues incoming logs until resumed.
   */
  pauseLogs() {
    h$1 = true;
  }
  /**
   * Resumes logging, processing any queued logs.
   */
  resumeLogs() {
    h$1 = false;
    const t = y$1.splice(0);
    for (const e of t)
      e[0]._logFn(e[1], e[2]);
  }
  /**
   * Replaces logging methods with mocks if a mock function is provided.
   *
   * @param {ConsolaOptions["mockFn"]} mockFn - The function to use for mocking logging methods. See {@link ConsolaOptions["mockFn"]}.
   */
  mockTypes(t) {
    const e = t || this.options.mockFn;
    if (this._mockFn = e, typeof e == "function")
      for (const r in this.options.types)
        this[r] = e(r, this.options.types[r]) || this[r], this[r].raw = this[r];
  }
  _wrapLogFn(t, e) {
    return (...r) => {
      if (h$1) {
        y$1.push([this, t, r, e]);
        return;
      }
      return this._logFn(t, r, e);
    };
  }
  _logFn(t, e, r) {
    if ((t.level || 0) > this.level)
      return false;
    const o = {
      date: /* @__PURE__ */ new Date(),
      args: [],
      ...t,
      level: u(t.level, this.options.types)
    };
    !r && e.length === 1 && L$1(e[0]) ? Object.assign(o, e[0]) : o.args = [...e], o.message && (o.args.unshift(o.message), delete o.message), o.additional && (Array.isArray(o.additional) || (o.additional = o.additional.split(`
`)), o.args.push(`
` + o.additional.join(`
`)), delete o.additional), o.type = typeof o.type == "string" ? o.type.toLowerCase() : "log", o.tag = typeof o.tag == "string" ? o.tag : "";
    const n = (a = false) => {
      const c = (this._lastLog.count || 0) - this.options.throttleMin;
      if (this._lastLog.object && c > 0) {
        const _2 = [...this._lastLog.object.args];
        c > 1 && _2.push(`(repeated ${c} times)`), this._log({ ...this._lastLog.object, args: _2 }), this._lastLog.count = 1;
      }
      a && (this._lastLog.object = o, this._log(o));
    };
    clearTimeout(this._lastLog.timeout);
    const p2 = this._lastLog.time && o.date ? o.date.getTime() - this._lastLog.time.getTime() : 0;
    if (this._lastLog.time = o.date, p2 < this.options.throttle)
      try {
        const a = JSON.stringify([
          o.type,
          o.tag,
          o.args
        ]), c = this._lastLog.serialized === a;
        if (this._lastLog.serialized = a, c && (this._lastLog.count = (this._lastLog.count || 0) + 1, this._lastLog.count > this.options.throttleMin)) {
          this._lastLog.timeout = setTimeout(
            n,
            this.options.throttle
          );
          return;
        }
      } catch {
      }
    n(true);
  }
  _log(t) {
    for (const e of this.options.reporters)
      e.log(t, {
        options: this.options
      });
  }
}
function u(s, t = {}, e = 3) {
  return s === void 0 ? e : typeof s == "number" ? s : t[s] && t[s].level !== void 0 ? t[s].level : e;
}
i.prototype.add = i.prototype.addReporter;
i.prototype.remove = i.prototype.removeReporter;
i.prototype.clear = i.prototype.removeReporter;
i.prototype.withScope = i.prototype.withTag;
i.prototype.mock = i.prototype.mockTypes;
i.prototype.pause = i.prototype.pauseLogs;
i.prototype.resume = i.prototype.resumeLogs;
function b$1(s = {}) {
  return new i(s);
}
let S$1 = class S {
  options;
  defaultColor;
  levelColorMap;
  typeColorMap;
  constructor(t) {
    this.options = { ...t }, this.defaultColor = "#7f8c8d", this.levelColorMap = {
      0: "#c0392b",
      // Red
      1: "#f39c12",
      // Yellow
      3: "#00BCD4"
      // Cyan
    }, this.typeColorMap = {
      success: "#2ecc71"
      // Green
    };
  }
  _getLogFn(t) {
    return t < 1 ? console.__error || console.error : t === 1 ? console.__warn || console.warn : console.__log || console.log;
  }
  log(t) {
    const e = this._getLogFn(t.level), r = t.type === "log" ? "" : t.type, o = t.tag || "", p2 = `
      background: ${this.typeColorMap[t.type] || this.levelColorMap[t.level] || this.defaultColor};
      border-radius: 0.5em;
      color: white;
      font-weight: bold;
      padding: 2px 0.5em;
    `, a = `%c${[o, r].filter(Boolean).join(":")}`;
    typeof t.args[0] == "string" ? e(
      `${a}%c ${t.args[0]}`,
      p2,
      // Empty string as style resets to default console style
      "",
      ...t.args.slice(1)
    ) : e(a, p2, ...t.args);
  }
};
function C$1(s = {}) {
  return b$1({
    reporters: s.reporters || [new S$1({})],
    prompt(e, r = {}) {
      return r.type === "confirm" ? Promise.resolve(confirm(e)) : Promise.resolve(prompt(e));
    },
    ...s
  });
}
const F$1 = C$1();
const I = (t) => {
  const o = t.getAttribute("data-cdrm-group");
  if (o)
    return [o, t];
  const e = t.parentElement;
  if (e)
    return I(e);
}, B = (t) => {
  const o = t.getAttribute("data-cdrm-idx");
  if (typeof o < "u" && o !== null)
    return parseInt(o);
}, _ = (t) => {
  const o = t.currentTarget, e = B(o);
  if (typeof e > "u") {
    console.error("Could not find tab index.");
    return;
  }
  const n = I(o);
  if (!n) {
    console.error("Could not find proper parent element.");
    return;
  }
  const [r, s] = n, i2 = s.getAttribute("data-cdrm-focused-idx");
  if (typeof i2 > "u") {
    console.error("Could not found TabGroup focused index.");
    return;
  }
  const a = parseInt(i2), m2 = s.querySelectorAll(".cdrm-tab-subtle-border");
  for (let c = 0; c < m2.length; c++) {
    const l2 = m2.item(c), g2 = l2.classList.values().toArray().filter((d2) => d2.startsWith("bg-"));
    for (const d2 of g2)
      l2.classList.remove(d2);
    if (c === e) {
      const d2 = o.querySelector(
        ".cdrm-tab-subtle-border"
      );
      if (d2) {
        d2.style.transformOrigin = a < e ? "left" : "right", d2.classList.remove("bg-transparent"), d2.classList.remove("scale-x-0");
        const u2 = s.getAttribute("data-cdrm-emphasis");
        u2 && d2.classList.add(`bg-emphasis-${u2}`);
      }
    } else
      l2.style.transformOrigin = a > e ? "left" : "right", l2.classList.add("bg-transparent"), l2.classList.add("scale-x-0");
  }
  s.setAttribute("data-cdrm-focused-idx", `${e}`);
  const f2 = s.getElementsByClassName("cdrm-tab-group-item");
  for (let c = 0; c < f2.length; c++) {
    const l2 = f2.item(c);
    l2.getAttribute("data-cdrm-group") === r && (l2.classList.remove("relative"), l2.classList.add("absolute"), l2.classList.remove("overflow-y-hidden"), c === e ? l2.style.opacity = "1" : l2.style.opacity = "0");
  }
}, D = (t) => {
  const e = t.currentTarget.getAttribute("data-cdrm-copy-for");
  if (!e) {
    F$1.error(
      "Failed to find a valid targetID on the code block.",
      t.currentTarget
    );
    return;
  }
  const n = document.getElementById(e);
  if (!n)
    return;
  window.navigator.clipboard.writeText(n.querySelector("pre")?.innerText ?? "").catch((s) => {
    F$1.error("Copy error: ", s);
  });
  const r = document.querySelector(
    `div[data-cdrm-codeblock="${e}"]`
  );
  if (r) {
    const s = r.getAttribute("data-cdrm-lang");
    window.dispatchEvent(
      new CustomEvent("cdrm-codeblock-copy", {
        detail: {
          lang: s
        }
      })
    );
  }
}, V = () => {
  F$1.info("Toggle copy icon here.");
};
function P(t) {
  const o = t.querySelector(
    ".cdrm-admon-body-container"
  );
  if (!o)
    return;
  const e = t.querySelector(".cdrm-admon-body");
  if (!e)
    return;
  e.style.transition = "max-height 500ms ease-in-out, height 500ms ease-in-out", e.style.height = "auto";
  const n = e.getBoundingClientRect().height;
  o.style.maxHeight = `${n}px`;
}
const Y = (t) => {
  function o(a) {
    a.setAttribute("data-cdrm-folded", "false"), P(a);
  }
  function e(a) {
    const m2 = a.querySelector(
      ".cdrm-admon-body-container"
    );
    m2 && (m2.style.maxHeight = "0px", a.setAttribute("data-cdrm-folded", "true"));
  }
  const n = t.currentTarget.parentElement, r = n.getAttribute("data-cdrm-folded") === "true", s = n.getAttribute("data-cdrm-foldable") === "true";
  if (!n.querySelector(".cdrm-admon-body-container")) {
    console.error("Could not find admonition body");
    return;
  }
  s && (r ? o(n) : e(n));
}, k = /* @__PURE__ */ new WeakSet(), S2 = (t, o) => {
  if (typeof ResizeObserver > "u" || k.has(t))
    return;
  k.add(t);
  let e;
  const n = new ResizeObserver(() => {
    typeof e < "u" || (e = requestAnimationFrame(() => {
      if (e = void 0, !t.isConnected) {
        n.disconnect();
        return;
      }
      o();
    }));
  });
  n.observe(t);
}, J = (t, o) => {
  const e = t.style.transition;
  t.style.transition = "none", o(), t.offsetHeight, t.style.transition = e;
};
function p(t, o = true) {
  const e = t.getAttribute("data-cdrm-focused-idx");
  if (typeof e > "u" || e === null) {
    console.error("No focused index found for the specified tab group.");
    return;
  }
  const n = parseInt(e), r = t.querySelector(".cdrm-tab-group-body-container");
  if (!r) {
    console.error("Could not locate tab group body container.");
    return;
  }
  const s = r.getElementsByClassName("cdrm-tab-group-item");
  for (let f2 = 0; f2 < s.length; f2++) {
    const c = s.item(f2);
    c.style.transition = "transform 0.3s ease-in-out", c.style.transform = `translateX(-${n === 0 ? 0 : n / s.length}%)`;
  }
  const i2 = t.getAttribute("data-cdrm-group");
  if (!i2) {
    console.error("Could not locate tab group id. Can't continue.");
    return;
  }
  const a = r.querySelector(`#tab-${i2}-${e}`);
  if (!a) {
    console.error("Cold not locate focused tab. Cannot continue with transition.");
    return;
  }
  const m2 = Math.min(a.getBoundingClientRect().height, 450);
  r.style.transition = o ? "height 0.3s ease-in-out" : "none", r.style.overflowY = m2 === 450 ? "auto" : "hidden", r.style.height = `${m2}px`;
}
const X = () => {
  const t = document.getElementsByClassName("cdrm-tab-group");
  for (let o = 0; o < t.length; o++) {
    const e = t.item(o);
    e && p(e);
  }
}, K = () => {
  const t = document.getElementsByClassName("cdrm-tab-group");
  for (let o = 0; o < t.length; o++) {
    const e = t.item(o);
    p(e), new MutationObserver(() => {
      p(e);
    }).observe(e, {
      attributes: true,
      attributeFilter: ["data-cdrm-focused-idx"]
    });
    const r = e.getElementsByClassName("cdrm-tab-group-item");
    for (let s = 0; s < r.length; s++) {
      const i2 = r.item(s);
      i2 && S2(i2, () => p(e, false));
    }
  }
}, $ = (t) => {
  const o = t.currentTarget, e = document.querySelector(`a[data-cdrm-for="${o.id}"]`);
  if (!e) {
    console.error("Could not find footer for footnote anchor");
    return;
  }
  e.scrollIntoView({
    behavior: "smooth"
  });
}, q = (t) => {
  const e = t.currentTarget.getAttribute("data-cdrm-for");
  if (!e) {
    console.error("Could not find anchor id.");
    return;
  }
  const n = document.getElementById(e);
  if (!n) {
    console.error("Could not find an assocated anchor the footnote footer.");
    return;
  }
  n.scrollIntoView({
    behavior: "smooth"
  });
}, Q = () => {
  const t = document.getElementsByClassName("cdrm-footnote");
  for (let e = 0; e < t.length; e++) {
    const n = t.item(e);
    n && n.addEventListener("click", q);
  }
  const o = document.getElementsByClassName("cdrm-footnote-anchor");
  for (let e = 0; e < o.length; e++) {
    const n = o.item(e);
    n && n.addEventListener("click", $);
  }
}, N = "https://cdn.plot.ly/plotly-3.4.0.min.js", L = () => window;
let y = null;
const x = /* @__PURE__ */ new WeakMap(), b = /* @__PURE__ */ new WeakMap();
let C = null;
function O() {
  const t = L();
  if (t.Plotly)
    return Promise.resolve(t.Plotly);
  if (y)
    return y;
  const o = t.cdrmLoadPlotly ? t.cdrmLoadPlotly().then(() => t.Plotly) : new Promise((e, n) => {
    const r = document.createElement("script");
    r.src = N, r.async = true, r.onload = () => e(t.Plotly), r.onerror = () => n(new Error("plotly.js couldn't be loaded.")), document.head.appendChild(r);
  });
  return y = o, o.catch(() => {
    y === o && (y = null);
  }), o;
}
function F() {
  return document.body.classList.contains("dark") || document.documentElement.classList.contains("dark");
}
function h(t) {
  return typeof t == "object" && t !== null && !Array.isArray(t);
}
function w(t, o) {
  for (const [e, n] of Object.entries(o)) {
    const r = t[e];
    h(r) && h(n) ? w(r, n) : r === void 0 && (t[e] = n);
  }
  return t;
}
function E(t, o) {
  return o.style.color = "", o.style.color = t, getComputedStyle(o).color || t;
}
function H(t, o) {
  const e = t.match(/[\d.]+/g);
  return !e || e.length < 3 ? t : `rgba(${e[0]}, ${e[1]}, ${e[2]}, ${o})`;
}
function R(t, o) {
  const e = t.type;
  (e === "surface" || e === "heatmap" || e === "contour") && !t.colorscale && (t.colorscale = o);
  for (const n of ["marker", "line"]) {
    const r = t[n];
    h(r) && Array.isArray(r.color) && !r.colorscale && (r.colorscale = o);
  }
}
function j(t, o) {
  const e = F() ? t.themes.dark : t.themes.light, n = document.createElement("span");
  n.style.display = "none", o.appendChild(n);
  const r = e.colorway.map((u2) => E(u2, n)), s = e.colorscale.map((u2) => [u2.position, E(u2.color, n)]);
  n.remove();
  const i2 = getComputedStyle(o), a = i2.color, m2 = H(a, 0.15), f2 = "rgba(0, 0, 0, 0)", c = { gridcolor: m2, linecolor: m2, zerolinecolor: m2, color: a }, l2 = t.data.map((u2) => {
    const A = structuredClone(u2);
    return R(A, s), A;
  }), g2 = structuredClone(t.layout);
  o.closest(".cdrmx-presentation") && delete g2.height;
  const d2 = w(g2, {
    paper_bgcolor: f2,
    plot_bgcolor: f2,
    font: { color: a, family: i2.fontFamily },
    colorway: r,
    xaxis: c,
    yaxis: c
  });
  if (t.is3d) {
    const u2 = { ...c, backgroundcolor: f2 };
    d2.scene = w(h(d2.scene) ? d2.scene : {}, {
      bgcolor: f2,
      xaxis: u2,
      yaxis: u2,
      zaxis: u2
    });
  }
  return { data: l2, layout: d2 };
}
const z = {
  responsive: true,
  displaylogo: false,
  // toImage is removed: the "download plot as png" button does not work inside the app webviews.
  modeBarButtonsToRemove: ["lasso2d", "select2d", "toImage"]
};
function T(t, o) {
  t.textContent = o, t.style.display = "flex", t.style.alignItems = "center", t.style.justifyContent = "center", t.style.opacity = "0.7";
}
async function G(t, o) {
  const e = t.getAttribute("data-cdrm-plot");
  if (!e || b.get(t) === e || !o && x.get(t) === e)
    return;
  let n;
  try {
    n = JSON.parse(e);
  } catch {
    return T(t, "This plot's data couldn't be read.");
  }
  b.set(t, e);
  try {
    const r = await O();
    if (!t.isConnected)
      return;
    const { data: s, layout: i2 } = j(n, t);
    await r.react(t, s, i2, z), x.set(t, e);
  } catch (r) {
    console.error("Conundrum couldn't draw a plot:", r), T(t, "Plots need plotly.js, which couldn't be loaded. Check your connection and reload.");
  } finally {
    b.get(t) === e && b.delete(t);
  }
}
const M = (t = false) => {
  const o = document.getElementsByClassName("cdrm-plot-canvas");
  for (let e = 0; e < o.length; e++)
    G(o.item(e), t);
}, U = () => {
  const t = L().Plotly;
  if (!t)
    return;
  const o = document.getElementsByClassName("cdrm-plot-canvas");
  for (let e = 0; e < o.length; e++) {
    const n = o.item(e);
    x.has(n) && t.Plots.resize(n);
  }
}, Z = () => {
  if (!C) {
    C = new MutationObserver(() => M(true));
    for (const t of [document.documentElement, document.body])
      C.observe(t, { attributes: true, attributeFilter: ["class", "data-cdrm-theme"] });
  }
};
const methods = /* @__PURE__ */ Object.freeze(/* @__PURE__ */ Object.defineProperty({
  __proto__: null,
  handleConundrumAdmonitionHeight: P,
  handleConundrumTabClick: _,
  observeContentHeight: S2,
  observePlotTheme: Z,
  onAdmonitionHeadingClick: Y,
  onCodeBlockContainerClick: V,
  onCopyCodeBlockClick: D,
  onFootnotesLoad: Q,
  onPlotLoad: M,
  onPlotResize: U,
  onTabLoad: K,
  onTabResize: X,
  withoutTransition: J
}, Symbol.toStringTag, { value: "Module" }));
export {
  applyCopyConundrumCodeBlockListeners
};
//# sourceMappingURL=code_block.es.js.map
