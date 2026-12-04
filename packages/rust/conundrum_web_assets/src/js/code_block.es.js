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
    const p = s[n];
    p != null && (Array.isArray(p) && Array.isArray(o[n]) ? o[n] = [...p, ...o[n]] : f(p) && f(o[n]) ? o[n] = g(
      p,
      o[n],
      (e ? `${e}.` : "") + n.toString()
    ) : o[n] = p);
  }
  return o;
}
function m$1(s) {
  return (...t) => (
    // eslint-disable-next-line unicorn/no-array-reduce
    t.reduce((e, r) => g(e, r, ""), {})
  );
}
const w$1 = m$1();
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
        const _ = [...this._lastLog.object.args];
        c > 1 && _.push(`(repeated ${c} times)`), this._log({ ...this._lastLog.object, args: _ }), this._lastLog.count = 1;
      }
      a && (this._lastLog.object = o, this._log(o));
    };
    clearTimeout(this._lastLog.timeout);
    const p = this._lastLog.time && o.date ? o.date.getTime() - this._lastLog.time.getTime() : 0;
    if (this._lastLog.time = o.date, p < this.options.throttle)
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
function b(s = {}) {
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
    const e = this._getLogFn(t.level), r = t.type === "log" ? "" : t.type, o = t.tag || "", p = `
      background: ${this.typeColorMap[t.type] || this.levelColorMap[t.level] || this.defaultColor};
      border-radius: 0.5em;
      color: white;
      font-weight: bold;
      padding: 2px 0.5em;
    `, a = `%c${[o, r].filter(Boolean).join(":")}`;
    typeof t.args[0] == "string" ? e(
      `${a}%c ${t.args[0]}`,
      p,
      // Empty string as style resets to default console style
      "",
      ...t.args.slice(1)
    ) : e(a, p, ...t.args);
  }
};
function C$1(s = {}) {
  return b({
    reporters: s.reporters || [new S$1({})],
    prompt(e, r = {}) {
      return r.type === "confirm" ? Promise.resolve(confirm(e)) : Promise.resolve(prompt(e));
    },
    ...s
  });
}
const F = C$1();
const h = (e) => {
  const o = e.getAttribute("data-cdrm-group");
  if (o)
    return [o, e];
  const t = e.parentElement;
  if (t)
    return h(t);
}, C = (e) => {
  const o = e.getAttribute("data-cdrm-idx");
  if (typeof o < "u" && o !== null)
    return parseInt(o);
}, E = (e) => {
  const o = e.currentTarget, t = C(o);
  if (typeof t > "u") {
    console.error("Could not find tab index.");
    return;
  }
  const n = h(o);
  if (!n) {
    console.error("Could not find proper parent element.");
    return;
  }
  const [s, r] = n, d2 = r.getAttribute("data-cdrm-focused-idx");
  if (typeof d2 > "u") {
    console.error("Could not found TabGroup focused index.");
    return;
  }
  const a = parseInt(d2), u2 = r.querySelectorAll(".cdrm-tab-subtle-border");
  for (let i2 = 0; i2 < u2.length; i2++) {
    const c = u2.item(i2), p = c.classList.values().toArray().filter((l2) => l2.startsWith("bg-"));
    for (const l2 of p)
      c.classList.remove(l2);
    if (i2 === t) {
      const l2 = o.querySelector(
        ".cdrm-tab-subtle-border"
      );
      if (l2) {
        l2.style.transformOrigin = a < t ? "left" : "right", l2.classList.remove("bg-transparent"), l2.classList.remove("scale-x-0");
        const b2 = r.getAttribute("data-cdrm-emphasis");
        b2 && l2.classList.add(`bg-emphasis-${b2}`);
      }
    } else
      c.style.transformOrigin = a > t ? "left" : "right", c.classList.add("bg-transparent"), c.classList.add("scale-x-0");
  }
  r.setAttribute("data-cdrm-focused-idx", `${t}`);
  const f2 = r.getElementsByClassName("cdrm-tab-group-item");
  for (let i2 = 0; i2 < f2.length; i2++) {
    const c = f2.item(i2);
    c.getAttribute("data-cdrm-group") === s && (c.classList.remove("relative"), c.classList.add("absolute"), c.classList.remove("overflow-y-hidden"), i2 === t ? c.style.opacity = "1" : c.style.opacity = "0");
  }
}, k = (e) => {
  const t = e.currentTarget.getAttribute("data-cdrm-copy-for");
  if (!t) {
    F.error(
      "Failed to find a valid targetID on the code block.",
      e.currentTarget
    );
    return;
  }
  const n = document.getElementById(t);
  if (!n)
    return;
  window.navigator.clipboard.writeText(n.querySelector("pre")?.innerText ?? "").catch((r) => {
    F.error("Copy error: ", r);
  });
  const s = document.querySelector(
    `div[data-cdrm-codeblock="${t}"]`
  );
  if (s) {
    const r = s.getAttribute("data-cdrm-lang");
    window.dispatchEvent(
      new CustomEvent("cdrm-codeblock-copy", {
        detail: {
          lang: r
        }
      })
    );
  }
}, w = () => {
  F.info("Toggle copy icon here.");
};
function v(e) {
  const o = e.querySelector(
    ".cdrm-admon-body-container"
  );
  if (!o)
    return;
  const t = e.querySelector(".cdrm-admon-body");
  if (!t)
    return;
  t.style.transition = "max-height 500ms ease-in-out, height 500ms ease-in-out", t.style.height = "auto";
  const n = t.getBoundingClientRect().height;
  o.style.maxHeight = `${n}px`;
}
const B = (e) => {
  function o(a) {
    a.setAttribute("data-cdrm-folded", "false"), v(a);
  }
  function t(a) {
    const u2 = a.querySelector(
      ".cdrm-admon-body-container"
    );
    u2 && (u2.style.maxHeight = "0px", a.setAttribute("data-cdrm-folded", "true"));
  }
  const n = e.currentTarget.parentElement, s = n.getAttribute("data-cdrm-folded") === "true", r = n.getAttribute("data-cdrm-foldable") === "true";
  if (!n.querySelector(".cdrm-admon-body-container")) {
    console.error("Could not find admonition body");
    return;
  }
  r && (s ? o(n) : t(n));
}, y = /* @__PURE__ */ new WeakSet(), x = (e, o) => {
  if (typeof ResizeObserver > "u" || y.has(e))
    return;
  y.add(e);
  let t;
  const n = new ResizeObserver(() => {
    typeof t < "u" || (t = requestAnimationFrame(() => {
      if (t = void 0, !e.isConnected) {
        n.disconnect();
        return;
      }
      o();
    }));
  });
  n.observe(e);
}, L = (e, o) => {
  const t = e.style.transition;
  e.style.transition = "none", o(), e.offsetHeight, e.style.transition = t;
};
function m(e, o = true) {
  const t = e.getAttribute("data-cdrm-focused-idx");
  if (typeof t > "u" || t === null) {
    console.error("No focused index found for the specified tab group.");
    return;
  }
  const n = parseInt(t), s = e.querySelector(".cdrm-tab-group-body-container");
  if (!s) {
    console.error("Could not locate tab group body container.");
    return;
  }
  const r = s.getElementsByClassName("cdrm-tab-group-item");
  for (let f2 = 0; f2 < r.length; f2++) {
    const i2 = r.item(f2);
    i2.style.transition = "transform 0.3s ease-in-out", i2.style.transform = `translateX(-${n === 0 ? 0 : n / r.length}%)`;
  }
  const d2 = e.getAttribute("data-cdrm-group");
  if (!d2) {
    console.error("Could not locate tab group id. Can't continue.");
    return;
  }
  const a = s.querySelector(`#tab-${d2}-${t}`);
  if (!a) {
    console.error("Cold not locate focused tab. Cannot continue with transition.");
    return;
  }
  const u2 = Math.min(a.getBoundingClientRect().height, 450);
  s.style.transition = o ? "height 0.3s ease-in-out" : "none", s.style.overflowY = u2 === 450 ? "auto" : "hidden", s.style.height = `${u2}px`;
}
const S2 = () => {
  const e = document.getElementsByClassName("cdrm-tab-group");
  for (let o = 0; o < e.length; o++) {
    const t = e.item(o);
    t && m(t);
  }
}, q = () => {
  const e = document.getElementsByClassName("cdrm-tab-group");
  for (let o = 0; o < e.length; o++) {
    const t = e.item(o);
    m(t), new MutationObserver(() => {
      m(t);
    }).observe(t, {
      attributes: true,
      attributeFilter: ["data-cdrm-focused-idx"]
    });
    const s = t.getElementsByClassName("cdrm-tab-group-item");
    for (let r = 0; r < s.length; r++) {
      const d2 = s.item(r);
      d2 && x(d2, () => m(t, false));
    }
  }
}, A = (e) => {
  const o = e.currentTarget, t = document.querySelector(`a[data-cdrm-for="${o.id}"]`);
  if (!t) {
    console.error("Could not find footer for footnote anchor");
    return;
  }
  t.scrollIntoView({
    behavior: "smooth"
  });
}, T = (e) => {
  const t = e.currentTarget.getAttribute("data-cdrm-for");
  if (!t) {
    console.error("Could not find anchor id.");
    return;
  }
  const n = document.getElementById(t);
  if (!n) {
    console.error("Could not find an assocated anchor the footnote footer.");
    return;
  }
  n.scrollIntoView({
    behavior: "smooth"
  });
}, H = () => {
  const e = document.getElementsByClassName("cdrm-footnote");
  for (let t = 0; t < e.length; t++) {
    const n = e.item(t);
    n && n.addEventListener("click", T);
  }
  const o = document.getElementsByClassName("cdrm-footnote-anchor");
  for (let t = 0; t < o.length; t++) {
    const n = o.item(t);
    n && n.addEventListener("click", A);
  }
};
const methods = /* @__PURE__ */ Object.freeze(/* @__PURE__ */ Object.defineProperty({
  __proto__: null,
  handleConundrumAdmonitionHeight: v,
  handleConundrumTabClick: E,
  observeContentHeight: x,
  onAdmonitionHeadingClick: B,
  onCodeBlockContainerClick: w,
  onCopyCodeBlockClick: k,
  onFootnotesLoad: H,
  onTabLoad: q,
  onTabResize: S2,
  withoutTransition: L
}, Symbol.toStringTag, { value: "Module" }));
export {
  applyCopyConundrumCodeBlockListeners
};
//# sourceMappingURL=code_block.es.js.map
