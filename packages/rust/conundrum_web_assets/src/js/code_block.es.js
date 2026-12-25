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
function f$1(s) {
  if (s === null || typeof s != "object")
    return false;
  const t = Object.getPrototypeOf(s);
  return t !== null && t !== Object.prototype && Object.getPrototypeOf(t) !== null || Symbol.iterator in s ? false : Symbol.toStringTag in s ? Object.prototype.toString.call(s) === "[object Module]" : true;
}
function g$1(s, t, e = ".", r) {
  if (!f$1(t))
    return g$1(s, {}, e);
  const o = Object.assign({}, t);
  for (const n in s) {
    if (n === "__proto__" || n === "constructor")
      continue;
    const p2 = s[n];
    p2 != null && (Array.isArray(p2) && Array.isArray(o[n]) ? o[n] = [...p2, ...o[n]] : f$1(p2) && f$1(o[n]) ? o[n] = g$1(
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
    t.reduce((e, r) => g$1(e, r, ""), {})
  );
}
const w$1 = m();
function v$1(s) {
  return Object.prototype.toString.call(s) === "[object Object]";
}
function L$1(s) {
  return !(!v$1(s) || !s.message && !s.args || s.stack);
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
const S2 = (t) => {
  const o = t.getAttribute("data-cdrm-group");
  if (o)
    return [o, t];
  const e = t.parentElement;
  if (e)
    return S2(e);
}, P = (t) => {
  const o = t.getAttribute("data-cdrm-idx");
  if (typeof o < "u" && o !== null)
    return parseInt(o);
}, J = (t) => {
  const o = t.currentTarget, e = P(o);
  if (typeof e > "u") {
    console.error("Could not find tab index.");
    return;
  }
  const n = S2(o);
  if (!n) {
    console.error("Could not find proper parent element.");
    return;
  }
  const [r, s] = n, l2 = s.getAttribute("data-cdrm-focused-idx");
  if (typeof l2 > "u") {
    console.error("Could not found TabGroup focused index.");
    return;
  }
  const i2 = parseInt(l2), a = s.querySelectorAll(".cdrm-tab-subtle-border");
  for (let c = 0; c < a.length; c++) {
    const d2 = a.item(c), I = d2.classList.values().toArray().filter((m2) => m2.startsWith("bg-"));
    for (const m2 of I)
      d2.classList.remove(m2);
    if (c === e) {
      const m2 = o.querySelector(
        ".cdrm-tab-subtle-border"
      );
      if (m2) {
        m2.style.transformOrigin = i2 < e ? "left" : "right", m2.classList.remove("bg-transparent"), m2.classList.remove("scale-x-0");
        const k = s.getAttribute("data-cdrm-emphasis");
        k && m2.classList.add(`bg-emphasis-${k}`);
      }
    } else
      d2.style.transformOrigin = i2 > e ? "left" : "right", d2.classList.add("bg-transparent"), d2.classList.add("scale-x-0");
  }
  s.setAttribute("data-cdrm-focused-idx", `${e}`);
  const u2 = s.getElementsByClassName("cdrm-tab-group-item");
  for (let c = 0; c < u2.length; c++) {
    const d2 = u2.item(c);
    d2.getAttribute("data-cdrm-group") === r && (d2.classList.remove("relative"), d2.classList.add("absolute"), d2.classList.remove("overflow-y-hidden"), c === e ? d2.style.opacity = "1" : d2.style.opacity = "0");
  }
}, X = (t) => {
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
}, K = () => {
  F$1.info("Toggle copy icon here.");
};
function N(t) {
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
const Q = (t) => {
  function o(i2) {
    i2.setAttribute("data-cdrm-folded", "false"), N(i2);
  }
  function e(i2) {
    const a = i2.querySelector(
      ".cdrm-admon-body-container"
    );
    a && (a.style.maxHeight = "0px", i2.setAttribute("data-cdrm-folded", "true"));
  }
  const n = t.currentTarget.parentElement, r = n.getAttribute("data-cdrm-folded") === "true", s = n.getAttribute("data-cdrm-foldable") === "true";
  if (!n.querySelector(".cdrm-admon-body-container")) {
    console.error("Could not find admonition body");
    return;
  }
  s && (r ? o(n) : e(n));
}, E = /* @__PURE__ */ new WeakSet(), $ = (t, o) => {
  if (typeof ResizeObserver > "u" || E.has(t))
    return;
  E.add(t);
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
}, U = (t, o) => {
  const e = t.style.transition;
  t.style.transition = "none", o(), t.offsetHeight, t.style.transition = e;
};
function h(t, o = true) {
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
  for (let u2 = 0; u2 < s.length; u2++) {
    const c = s.item(u2);
    c.style.transition = "transform 0.3s ease-in-out", c.style.transform = `translateX(-${n === 0 ? 0 : n / s.length}%)`;
  }
  const l2 = t.getAttribute("data-cdrm-group");
  if (!l2) {
    console.error("Could not locate tab group id. Can't continue.");
    return;
  }
  const i2 = r.querySelector(`#tab-${l2}-${e}`);
  if (!i2) {
    console.error("Cold not locate focused tab. Cannot continue with transition.");
    return;
  }
  const a = Math.min(i2.getBoundingClientRect().height, 450);
  r.style.transition = o ? "height 0.3s ease-in-out" : "none", r.style.overflowY = a === 450 ? "auto" : "hidden", r.style.height = `${a}px`;
}
const Z = () => {
  const t = document.getElementsByClassName("cdrm-tab-group");
  for (let o = 0; o < t.length; o++) {
    const e = t.item(o);
    e && h(e);
  }
}, tt = () => {
  const t = document.getElementsByClassName("cdrm-tab-group");
  for (let o = 0; o < t.length; o++) {
    const e = t.item(o);
    h(e), new MutationObserver(() => {
      h(e);
    }).observe(e, {
      attributes: true,
      attributeFilter: ["data-cdrm-focused-idx"]
    });
    const r = e.getElementsByClassName("cdrm-tab-group-item");
    for (let s = 0; s < r.length; s++) {
      const l2 = r.item(s);
      l2 && $(l2, () => h(e, false));
    }
  }
}, q = (t) => {
  const o = t.currentTarget, e = document.querySelector(`a[data-cdrm-for="${o.id}"]`);
  if (!e) {
    console.error("Could not find footer for footnote anchor");
    return;
  }
  e.scrollIntoView({
    behavior: "smooth"
  });
}, O = (t) => {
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
}, et = () => {
  const t = document.getElementsByClassName("cdrm-footnote");
  for (let e = 0; e < t.length; e++) {
    const n = t.item(e);
    n && n.addEventListener("click", O);
  }
  const o = document.getElementsByClassName("cdrm-footnote-anchor");
  for (let e = 0; e < o.length; e++) {
    const n = o.item(e);
    n && n.addEventListener("click", q);
  }
}, y = "rgba(0, 0, 0, 0)";
function g(t) {
  return typeof t == "object" && t !== null && !Array.isArray(t);
}
function f(t, o) {
  for (const [e, n] of Object.entries(o)) {
    const r = t[e];
    g(r) && g(n) ? f(r, n) : r === void 0 && (t[e] = n);
  }
  return t;
}
function v(t, o) {
  const e = t.match(/[\d.]+/g);
  return !e || e.length < 3 ? t : `rgba(${e[0]}, ${e[1]}, ${e[2]}, ${o})`;
}
function R(t, o) {
  const e = t.findIndex(([c]) => c >= o);
  if (e <= 0)
    return t[e === 0 ? 0 : t.length - 1]?.[1] ?? "gray";
  const [n, r] = [t[e - 1], t[e]], s = (o - n[0]) / (r[0] - n[0]), l2 = [n[1], r[1]].map((c) => /^rgba?\(/.test(c) ? c.match(/[\d.]+/g)?.map(Number) : void 0), [i2, a] = l2;
  return !i2 || !a || i2.length < 3 || a.length < 3 ? s < 0.5 ? n[1] : r[1] : `rgb(${[0, 1, 2].map((c) => Math.round(i2[c] + (a[c] - i2[c]) * s)).join(", ")})`;
}
function w(t, o) {
  return g(t[o]) || (t[o] = {}), t[o];
}
const _ = /* @__PURE__ */ new Set(["surface", "heatmap", "contour", "volume", "contourcarpet"]);
function j(t, o) {
  const { colorscale: e, colorway: n } = o;
  _.has(t.type) && !t.colorscale && (t.colorscale = e);
  for (const r of ["marker", "line"]) {
    const s = t[r];
    g(s) && Array.isArray(s.color) && !s.colorscale && (s.colorscale = e);
  }
  if (typeof t.cdrmColor == "number") {
    const r = R(e, t.cdrmColor);
    t.type === "cone" ? t.colorscale = [
      [0, r],
      [1, r]
    ] : (w(t, "line").color = r, w(t, "marker").color = r);
  }
  if (typeof t.cdrmSeries == "number" && n.length > 0) {
    const r = n[t.cdrmSeries % n.length];
    f(t, { marker: { color: r } }), t.type !== "histogram" && f(t, { line: { color: r }, fillcolor: v(r, 0.35) });
  }
  if (t.type === "carpet") {
    const r = { color: o.text, gridcolor: v(o.text, 0.35), linecolor: o.text };
    f(t, { aaxis: r, baxis: { ...r }, color: o.text });
  }
  for (const r of ["error_x", "error_y", "error_z"]) {
    const s = t[r];
    if (g(s))
      for (const l2 of ["array", "arrayminus"]) {
        const i2 = s[l2];
        Array.isArray(i2) && (s[l2] = i2.map((a) => a ?? Number.NaN));
      }
  }
  if (t.type === "bar")
    for (const r of ["error_x", "error_y"]) {
      const s = t[r];
      g(s) && f(s, { color: o.text });
    }
  return delete t.cdrmColor, delete t.cdrmSeries, delete t.cdrmArrows, t;
}
function F(t, o, e, n) {
  const { text: r, grid: s, colorway: l2 } = o, i2 = { gridcolor: s, linecolor: s, zerolinecolor: s, color: r };
  if (f(t, {
    paper_bgcolor: y,
    plot_bgcolor: y,
    font: { color: r, family: e },
    colorway: l2
  }), g(t.polar)) {
    const a = { gridcolor: s, linecolor: s, color: r };
    return f(t.polar, { bgcolor: y, radialaxis: a, angularaxis: { ...a } }), t;
  }
  if (f(t, { xaxis: i2, yaxis: { ...i2 } }), g(t.yaxis2) && f(t.yaxis2, i2), n) {
    const a = { ...i2, backgroundcolor: y };
    f(w(t, "scene"), {
      bgcolor: y,
      xaxis: a,
      yaxis: { ...a },
      zaxis: { ...a }
    });
  }
  return t;
}
function H(t) {
  return {
    responsive: true,
    displaylogo: false,
    // toImage is removed: the "download plot as png" button does not work inside the app webviews.
    modeBarButtonsToRemove: ["lasso2d", "select2d", "toImage"],
    ...t.hideButtons ? { displayModeBar: false } : {}
  };
}
const z = "https://cdn.plot.ly/plotly-3.4.0.min.js", B = () => window;
let b = null;
const A = /* @__PURE__ */ new WeakMap(), p = /* @__PURE__ */ new WeakMap();
let C = null;
function M() {
  const t = B();
  if (t.Plotly)
    return Promise.resolve(t.Plotly);
  if (b)
    return b;
  const o = t.cdrmLoadPlotly ? t.cdrmLoadPlotly().then(() => t.Plotly) : new Promise((e, n) => {
    const r = document.createElement("script");
    r.src = z, r.async = true, r.onload = () => e(t.Plotly), r.onerror = () => n(new Error("plotly.js couldn't be loaded.")), document.head.appendChild(r);
  });
  return b = o, o.catch(() => {
    b === o && (b = null);
  }), o;
}
function G() {
  return document.body.classList.contains("dark") || document.documentElement.classList.contains("dark");
}
function T(t, o) {
  return o.style.color = "", o.style.color = t, getComputedStyle(o).color || t;
}
function W(t, o) {
  const e = G() ? t.themes.dark : t.themes.light, n = document.createElement("span");
  n.style.display = "none", o.appendChild(n);
  const r = e.colorway.map((c) => T(c, n)), s = e.colorscale.map((c) => [c.position, T(c.color, n)]);
  n.remove();
  const l2 = getComputedStyle(o), i2 = { text: l2.color, grid: v(l2.color, 0.15), colorway: r, colorscale: s }, a = t.data.map((c) => j(structuredClone(c), i2)), u2 = structuredClone(t.layout);
  return o.closest(".cdrmx-presentation") && delete u2.height, F(u2, i2, l2.fontFamily, t.is3d), { data: a, layout: u2 };
}
function L(t, o) {
  t.textContent = o, t.style.display = "flex", t.style.alignItems = "center", t.style.justifyContent = "center", t.style.opacity = "0.7";
}
async function D(t, o) {
  const e = t.getAttribute("data-cdrm-plot");
  if (!e || p.get(t) === e || !o && A.get(t) === e)
    return;
  let n;
  try {
    n = JSON.parse(e);
  } catch {
    return L(t, "This plot's data couldn't be read.");
  }
  p.set(t, e);
  try {
    const r = await M();
    if (!t.isConnected)
      return;
    const { data: s, layout: l2 } = W(n, t);
    await r.react(t, s, l2, H(n)), A.set(t, e);
  } catch (r) {
    console.error("Conundrum couldn't draw a plot:", r), L(t, "Plots need plotly.js, which couldn't be loaded. Check your connection and reload.");
  } finally {
    p.get(t) === e && p.delete(t);
  }
}
const Y = (t = false) => {
  const o = document.getElementsByClassName("cdrm-plot-canvas");
  for (let e = 0; e < o.length; e++)
    D(o.item(e), t);
}, ot = () => {
  const t = B().Plotly;
  if (!t)
    return;
  const o = document.getElementsByClassName("cdrm-plot-canvas");
  for (let e = 0; e < o.length; e++) {
    const n = o.item(e);
    A.has(n) && t.Plots.resize(n);
  }
}, nt = () => {
  if (!C) {
    C = new MutationObserver(() => Y(true));
    for (const t of [document.documentElement, document.body])
      C.observe(t, { attributes: true, attributeFilter: ["class", "data-cdrm-theme"] });
  }
};
const methods = /* @__PURE__ */ Object.freeze(/* @__PURE__ */ Object.defineProperty({
  __proto__: null,
  handleConundrumAdmonitionHeight: N,
  handleConundrumTabClick: J,
  isDark: G,
  observeContentHeight: $,
  observePlotTheme: nt,
  onAdmonitionHeadingClick: Q,
  onCodeBlockContainerClick: K,
  onCopyCodeBlockClick: X,
  onFootnotesLoad: et,
  onPlotLoad: Y,
  onPlotResize: ot,
  onTabLoad: tt,
  onTabResize: Z,
  resolveColor: T,
  withAlpha: v,
  withoutTransition: U
}, Symbol.toStringTag, { value: "Module" }));
export {
  applyCopyConundrumCodeBlockListeners
};
//# sourceMappingURL=code_block.es.js.map
