const applyCopyConundrumCodeBlockListeners = () => {
  const ems = document.getElementsByClassName("cdrm-codeblock");
  for (var i = 0; i < ems.length; i++) {
    const item = ems.item(i);
    item.addEventListener("mouseenter", (e) => {
      e.target.classList.add("hovered");
    });
    item.addEventListener("mouseleave", (e) => {
      e.target.classList.add("hovered");
    });
  }
  const icons = document.getElementsByClassName("cdrm-codeblock-icon");
  for (var i = 0; i < icons.length; i++) {
    const item = icons.item(i);
    item.addEventListener("click", async (e) => {
      Promise.resolve().then(() => methods).then((a) => a.onCopyCodeBlockClick(e));
    });
  }
};
(() => {
  applyCopyConundrumCodeBlockListeners();
  window.addEventListener("cdrm-content-loaded", applyCopyConundrumCodeBlockListeners);
})();
const LogLevels = {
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
};
const LogTypes = {
  // Silent
  silent: {
    level: -1
  },
  // Level 0
  fatal: {
    level: LogLevels.fatal
  },
  error: {
    level: LogLevels.error
  },
  // Level 1
  warn: {
    level: LogLevels.warn
  },
  // Level 2
  log: {
    level: LogLevels.log
  },
  // Level 3
  info: {
    level: LogLevels.info
  },
  success: {
    level: LogLevels.success
  },
  fail: {
    level: LogLevels.fail
  },
  ready: {
    level: LogLevels.info
  },
  start: {
    level: LogLevels.info
  },
  box: {
    level: LogLevels.info
  },
  // Level 4
  debug: {
    level: LogLevels.debug
  },
  // Level 5
  trace: {
    level: LogLevels.trace
  },
  // Verbose
  verbose: {
    level: LogLevels.verbose
  }
};
function isPlainObject$1(value) {
  if (value === null || typeof value !== "object") {
    return false;
  }
  const prototype = Object.getPrototypeOf(value);
  if (prototype !== null && prototype !== Object.prototype && Object.getPrototypeOf(prototype) !== null) {
    return false;
  }
  if (Symbol.iterator in value) {
    return false;
  }
  if (Symbol.toStringTag in value) {
    return Object.prototype.toString.call(value) === "[object Module]";
  }
  return true;
}
function _defu(baseObject, defaults, namespace = ".", merger) {
  if (!isPlainObject$1(defaults)) {
    return _defu(baseObject, {}, namespace);
  }
  const object = Object.assign({}, defaults);
  for (const key in baseObject) {
    if (key === "__proto__" || key === "constructor") {
      continue;
    }
    const value = baseObject[key];
    if (value === null || value === void 0) {
      continue;
    }
    if (Array.isArray(value) && Array.isArray(object[key])) {
      object[key] = [...value, ...object[key]];
    } else if (isPlainObject$1(value) && isPlainObject$1(object[key])) {
      object[key] = _defu(
        value,
        object[key],
        (namespace ? `${namespace}.` : "") + key.toString()
      );
    } else {
      object[key] = value;
    }
  }
  return object;
}
function createDefu(merger) {
  return (...arguments_) => (
    // eslint-disable-next-line unicorn/no-array-reduce
    arguments_.reduce((p, c) => _defu(p, c, ""), {})
  );
}
const defu = createDefu();
function isPlainObject(obj) {
  return Object.prototype.toString.call(obj) === "[object Object]";
}
function isLogObj(arg) {
  if (!isPlainObject(arg)) {
    return false;
  }
  if (!arg.message && !arg.args) {
    return false;
  }
  if (arg.stack) {
    return false;
  }
  return true;
}
let paused = false;
const queue = [];
class Consola {
  options;
  _lastLog;
  _mockFn;
  /**
   * Creates an instance of Consola with specified options or defaults.
   *
   * @param {Partial<ConsolaOptions>} [options={}] - Configuration options for the Consola instance.
   */
  constructor(options = {}) {
    const types = options.types || LogTypes;
    this.options = defu(
      {
        ...options,
        defaults: { ...options.defaults },
        level: _normalizeLogLevel(options.level, types),
        reporters: [...options.reporters || []]
      },
      {
        types: LogTypes,
        throttle: 1e3,
        throttleMin: 5,
        formatOptions: {
          date: true,
          colors: false,
          compact: true
        }
      }
    );
    for (const type in types) {
      const defaults = {
        type,
        ...this.options.defaults,
        ...types[type]
      };
      this[type] = this._wrapLogFn(defaults);
      this[type].raw = this._wrapLogFn(
        defaults,
        true
      );
    }
    if (this.options.mockFn) {
      this.mockTypes();
    }
    this._lastLog = {};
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
  set level(level) {
    this.options.level = _normalizeLogLevel(
      level,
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
  prompt(message, opts) {
    if (!this.options.prompt) {
      throw new Error("prompt is not supported!");
    }
    return this.options.prompt(message, opts);
  }
  /**
   * Creates a new instance of Consola, inheriting options from the current instance, with possible overrides.
   *
   * @param {Partial<ConsolaOptions>} options - Optional overrides for the new instance. See {@link ConsolaOptions}.
   * @returns {ConsolaInstance} A new Consola instance. See {@link ConsolaInstance}.
   */
  create(options) {
    const instance = new Consola({
      ...this.options,
      ...options
    });
    if (this._mockFn) {
      instance.mockTypes(this._mockFn);
    }
    return instance;
  }
  /**
   * Creates a new Consola instance with the specified default log object properties.
   *
   * @param {InputLogObject} defaults - Default properties to include in any log from the new instance. See {@link InputLogObject}.
   * @returns {ConsolaInstance} A new Consola instance. See {@link ConsolaInstance}.
   */
  withDefaults(defaults) {
    return this.create({
      ...this.options,
      defaults: {
        ...this.options.defaults,
        ...defaults
      }
    });
  }
  /**
   * Creates a new Consola instance with a specified tag, which will be included in every log.
   *
   * @param {string} tag - The tag to include in each log of the new instance.
   * @returns {ConsolaInstance} A new Consola instance. See {@link ConsolaInstance}.
   */
  withTag(tag) {
    return this.withDefaults({
      tag: this.options.defaults.tag ? this.options.defaults.tag + ":" + tag : tag
    });
  }
  /**
   * Adds a custom reporter to the Consola instance.
   * Reporters will be called for each log message, depending on their implementation and log level.
   *
   * @param {ConsolaReporter} reporter - The reporter to add. See {@link ConsolaReporter}.
   * @returns {Consola} The current Consola instance.
   */
  addReporter(reporter) {
    this.options.reporters.push(reporter);
    return this;
  }
  /**
   * Removes a custom reporter from the Consola instance.
   * If no reporter is specified, all reporters will be removed.
   *
   * @param {ConsolaReporter} reporter - The reporter to remove. See {@link ConsolaReporter}.
   * @returns {Consola} The current Consola instance.
   */
  removeReporter(reporter) {
    if (reporter) {
      const i = this.options.reporters.indexOf(reporter);
      if (i !== -1) {
        return this.options.reporters.splice(i, 1);
      }
    } else {
      this.options.reporters.splice(0);
    }
    return this;
  }
  /**
   * Replaces all reporters of the Consola instance with the specified array of reporters.
   *
   * @param {ConsolaReporter[]} reporters - The new reporters to set. See {@link ConsolaReporter}.
   * @returns {Consola} The current Consola instance.
   */
  setReporters(reporters) {
    this.options.reporters = Array.isArray(reporters) ? reporters : [reporters];
    return this;
  }
  wrapAll() {
    this.wrapConsole();
    this.wrapStd();
  }
  restoreAll() {
    this.restoreConsole();
    this.restoreStd();
  }
  /**
   * Overrides console methods with Consola logging methods for consistent logging.
   */
  wrapConsole() {
    for (const type in this.options.types) {
      if (!console["__" + type]) {
        console["__" + type] = console[type];
      }
      console[type] = this[type].raw;
    }
  }
  /**
   * Restores the original console methods, removing Consola overrides.
   */
  restoreConsole() {
    for (const type in this.options.types) {
      if (console["__" + type]) {
        console[type] = console["__" + type];
        delete console["__" + type];
      }
    }
  }
  /**
   * Overrides standard output and error streams to redirect them through Consola.
   */
  wrapStd() {
    this._wrapStream(this.options.stdout, "log");
    this._wrapStream(this.options.stderr, "log");
  }
  _wrapStream(stream, type) {
    if (!stream) {
      return;
    }
    if (!stream.__write) {
      stream.__write = stream.write;
    }
    stream.write = (data) => {
      this[type].raw(String(data).trim());
    };
  }
  /**
   * Restores the original standard output and error streams, removing the Consola redirection.
   */
  restoreStd() {
    this._restoreStream(this.options.stdout);
    this._restoreStream(this.options.stderr);
  }
  _restoreStream(stream) {
    if (!stream) {
      return;
    }
    if (stream.__write) {
      stream.write = stream.__write;
      delete stream.__write;
    }
  }
  /**
   * Pauses logging, queues incoming logs until resumed.
   */
  pauseLogs() {
    paused = true;
  }
  /**
   * Resumes logging, processing any queued logs.
   */
  resumeLogs() {
    paused = false;
    const _queue = queue.splice(0);
    for (const item of _queue) {
      item[0]._logFn(item[1], item[2]);
    }
  }
  /**
   * Replaces logging methods with mocks if a mock function is provided.
   *
   * @param {ConsolaOptions["mockFn"]} mockFn - The function to use for mocking logging methods. See {@link ConsolaOptions["mockFn"]}.
   */
  mockTypes(mockFn) {
    const _mockFn = mockFn || this.options.mockFn;
    this._mockFn = _mockFn;
    if (typeof _mockFn !== "function") {
      return;
    }
    for (const type in this.options.types) {
      this[type] = _mockFn(type, this.options.types[type]) || this[type];
      this[type].raw = this[type];
    }
  }
  _wrapLogFn(defaults, isRaw) {
    return (...args) => {
      if (paused) {
        queue.push([this, defaults, args, isRaw]);
        return;
      }
      return this._logFn(defaults, args, isRaw);
    };
  }
  _logFn(defaults, args, isRaw) {
    if ((defaults.level || 0) > this.level) {
      return false;
    }
    const logObj = {
      date: /* @__PURE__ */ new Date(),
      args: [],
      ...defaults,
      level: _normalizeLogLevel(defaults.level, this.options.types)
    };
    if (!isRaw && args.length === 1 && isLogObj(args[0])) {
      Object.assign(logObj, args[0]);
    } else {
      logObj.args = [...args];
    }
    if (logObj.message) {
      logObj.args.unshift(logObj.message);
      delete logObj.message;
    }
    if (logObj.additional) {
      if (!Array.isArray(logObj.additional)) {
        logObj.additional = logObj.additional.split("\n");
      }
      logObj.args.push("\n" + logObj.additional.join("\n"));
      delete logObj.additional;
    }
    logObj.type = typeof logObj.type === "string" ? logObj.type.toLowerCase() : "log";
    logObj.tag = typeof logObj.tag === "string" ? logObj.tag : "";
    const resolveLog = (newLog = false) => {
      const repeated = (this._lastLog.count || 0) - this.options.throttleMin;
      if (this._lastLog.object && repeated > 0) {
        const args2 = [...this._lastLog.object.args];
        if (repeated > 1) {
          args2.push(`(repeated ${repeated} times)`);
        }
        this._log({ ...this._lastLog.object, args: args2 });
        this._lastLog.count = 1;
      }
      if (newLog) {
        this._lastLog.object = logObj;
        this._log(logObj);
      }
    };
    clearTimeout(this._lastLog.timeout);
    const diffTime = this._lastLog.time && logObj.date ? logObj.date.getTime() - this._lastLog.time.getTime() : 0;
    this._lastLog.time = logObj.date;
    if (diffTime < this.options.throttle) {
      try {
        const serializedLog = JSON.stringify([
          logObj.type,
          logObj.tag,
          logObj.args
        ]);
        const isSameLog = this._lastLog.serialized === serializedLog;
        this._lastLog.serialized = serializedLog;
        if (isSameLog) {
          this._lastLog.count = (this._lastLog.count || 0) + 1;
          if (this._lastLog.count > this.options.throttleMin) {
            this._lastLog.timeout = setTimeout(
              resolveLog,
              this.options.throttle
            );
            return;
          }
        }
      } catch {
      }
    }
    resolveLog(true);
  }
  _log(logObj) {
    for (const reporter of this.options.reporters) {
      reporter.log(logObj, {
        options: this.options
      });
    }
  }
}
function _normalizeLogLevel(input, types = {}, defaultLevel = 3) {
  if (input === void 0) {
    return defaultLevel;
  }
  if (typeof input === "number") {
    return input;
  }
  if (types[input] && types[input].level !== void 0) {
    return types[input].level;
  }
  return defaultLevel;
}
Consola.prototype.add = Consola.prototype.addReporter;
Consola.prototype.remove = Consola.prototype.removeReporter;
Consola.prototype.clear = Consola.prototype.removeReporter;
Consola.prototype.withScope = Consola.prototype.withTag;
Consola.prototype.mock = Consola.prototype.mockTypes;
Consola.prototype.pause = Consola.prototype.pauseLogs;
Consola.prototype.resume = Consola.prototype.resumeLogs;
function createConsola$1(options = {}) {
  return new Consola(options);
}
class BrowserReporter {
  options;
  defaultColor;
  levelColorMap;
  typeColorMap;
  constructor(options) {
    this.options = { ...options };
    this.defaultColor = "#7f8c8d";
    this.levelColorMap = {
      0: "#c0392b",
      // Red
      1: "#f39c12",
      // Yellow
      3: "#00BCD4"
      // Cyan
    };
    this.typeColorMap = {
      success: "#2ecc71"
      // Green
    };
  }
  _getLogFn(level) {
    if (level < 1) {
      return console.__error || console.error;
    }
    if (level === 1) {
      return console.__warn || console.warn;
    }
    return console.__log || console.log;
  }
  log(logObj) {
    const consoleLogFn = this._getLogFn(logObj.level);
    const type = logObj.type === "log" ? "" : logObj.type;
    const tag = logObj.tag || "";
    const color = this.typeColorMap[logObj.type] || this.levelColorMap[logObj.level] || this.defaultColor;
    const style = `
      background: ${color};
      border-radius: 0.5em;
      color: white;
      font-weight: bold;
      padding: 2px 0.5em;
    `;
    const badge = `%c${[tag, type].filter(Boolean).join(":")}`;
    if (typeof logObj.args[0] === "string") {
      consoleLogFn(
        `${badge}%c ${logObj.args[0]}`,
        style,
        // Empty string as style resets to default console style
        "",
        ...logObj.args.slice(1)
      );
    } else {
      consoleLogFn(badge, style, ...logObj.args);
    }
  }
}
function createConsola(options = {}) {
  const consola2 = createConsola$1({
    reporters: options.reporters || [new BrowserReporter({})],
    prompt(message, options2 = {}) {
      if (options2.type === "confirm") {
        return Promise.resolve(confirm(message));
      }
      return Promise.resolve(prompt(message));
    },
    ...options
  });
  return consola2;
}
const consola = createConsola();
const getElementRecursively = (em) => {
  const groupId = em.getAttribute("data-cdrm-group");
  if (groupId) {
    return [groupId, em];
  }
  const parent = em.parentElement;
  if (parent) {
    return getElementRecursively(parent);
  }
};
const getTargetTabIndex = (em) => {
  const n = em.getAttribute("data-cdrm-idx");
  if (typeof n !== "undefined" && n !== null) {
    return parseInt(n);
  }
};
const handleConundrumTabClick = (e) => {
  const target = e.currentTarget;
  const clickedIndex = getTargetTabIndex(target);
  if (typeof clickedIndex === "undefined") {
    console.error("Could not find tab index.");
    return;
  }
  const _em = getElementRecursively(target);
  if (!_em) {
    console.error("Could not find proper parent element.");
    return;
  }
  const [groupId, em] = _em;
  const focusedIdx = em.getAttribute("data-cdrm-focused-idx");
  if (typeof focusedIdx === "undefined") {
    console.error("Could not found TabGroup focused index.");
    return;
  }
  const lastFocusedIndex = parseInt(focusedIdx);
  const tabs = em.querySelectorAll(".cdrm-tab-subtle-border");
  for (let i = 0; i < tabs.length; i++) {
    const tab = tabs.item(i);
    const bgClasses = tab.classList.values().toArray().filter((s) => s.startsWith("bg-"));
    for (const k of bgClasses) {
      tab.classList.remove(k);
    }
    if (i === clickedIndex) {
      const activeTabBorder = target.querySelector(
        ".cdrm-tab-subtle-border"
      );
      if (activeTabBorder) {
        activeTabBorder.style.transformOrigin = lastFocusedIndex < clickedIndex ? "left" : "right";
        activeTabBorder.classList.remove("bg-transparent");
        activeTabBorder.classList.remove("scale-x-0");
        const emphasis = em.getAttribute("data-cdrm-emphasis");
        if (emphasis) {
          activeTabBorder.classList.add(`bg-emphasis-${emphasis}`);
        }
      }
    } else {
      tab.style.transformOrigin = lastFocusedIndex > clickedIndex ? "left" : "right";
      tab.classList.add("bg-transparent");
      tab.classList.add("scale-x-0");
    }
  }
  em.setAttribute("data-cdrm-focused-idx", `${clickedIndex}`);
  const allTabBodies = em.getElementsByClassName("cdrm-tab-group-item");
  for (let i = 0; i < allTabBodies.length; i++) {
    const tabBody = allTabBodies.item(i);
    if (tabBody.getAttribute("data-cdrm-group") === groupId) {
      tabBody.classList.remove("relative");
      tabBody.classList.add("absolute");
      tabBody.classList.remove("overflow-y-hidden");
      if (i === clickedIndex) {
        tabBody.style.opacity = "1";
      } else {
        tabBody.style.opacity = "0";
      }
    }
  }
};
const onCopyCodeBlockClick = (e) => {
  const target = e.currentTarget;
  const targetId = target.getAttribute("data-cdrm-copy-for");
  if (!targetId) {
    consola.error(
      "Failed to find a valid targetID on the code block.",
      e.currentTarget
    );
    return;
  }
  const parentEm = document.getElementById(targetId);
  if (!parentEm) {
    return;
  }
  window.navigator.clipboard.writeText(parentEm.querySelector("pre")?.innerText ?? "").catch((err) => {
    consola.error("Copy error: ", err);
  });
  const blockContainer = document.querySelector(
    `div[data-cdrm-codeblock="${targetId}"]`
  );
  if (blockContainer) {
    const lang = blockContainer.getAttribute("data-cdrm-lang");
    window.dispatchEvent(
      new CustomEvent("cdrm-codeblock-copy", {
        detail: {
          lang
        }
      })
    );
  }
};
const onCodeBlockContainerClick = () => {
  consola.info("Toggle copy icon here.");
};
function handleConundrumAdmonitionHeight(container) {
  const bodyContainer = container.querySelector(
    ".cdrm-admon-body-container"
  );
  if (!bodyContainer) {
    return;
  }
  const body = container.querySelector(".cdrm-admon-body");
  if (!body) {
    return;
  }
  body.style.transition = "max-height 500ms ease-in-out, height 500ms ease-in-out";
  body.style.height = "auto";
  const bodyHeight = body.getBoundingClientRect().height;
  bodyContainer.style.maxHeight = `${bodyHeight}px`;
}
const onAdmonitionHeadingClick = (e) => {
  function openAdmonition(container2) {
    container2.setAttribute("data-cdrm-folded", "false");
    handleConundrumAdmonitionHeight(container2);
  }
  function closeAdmonition(container2) {
    const bodyContainer = container2.querySelector(
      ".cdrm-admon-body-container"
    );
    if (!bodyContainer) {
      return;
    }
    bodyContainer.style.maxHeight = "0px";
    container2.setAttribute("data-cdrm-folded", "true");
  }
  const container = e.currentTarget.parentElement;
  const folded = container.getAttribute("data-cdrm-folded") === "true";
  const foldable = container.getAttribute("data-cdrm-foldable") === "true";
  const body = container.querySelector(".cdrm-admon-body-container");
  if (!body) {
    console.error("Could not find admonition body");
    return;
  }
  if (foldable) {
    if (folded) {
      openAdmonition(container);
    } else {
      closeAdmonition(container);
    }
  }
};
const observedElements = /* @__PURE__ */ new WeakSet();
const observeContentHeight = (target, onChange) => {
  if (typeof ResizeObserver === "undefined" || observedElements.has(target)) {
    return;
  }
  observedElements.add(target);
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
};
const withoutTransition = (em, update) => {
  const previous = em.style.transition;
  em.style.transition = "none";
  update();
  void em.offsetHeight;
  em.style.transition = previous;
};
function handleTabGroupRowAndHeight(container, animate = true) {
  const focusedIndexString = container.getAttribute("data-cdrm-focused-idx");
  if (typeof focusedIndexString === "undefined" || focusedIndexString === null) {
    console.error("No focused index found for the specified tab group.");
    return;
  }
  const focusedIndex = parseInt(focusedIndexString);
  const bodyContainer = container.querySelector(".cdrm-tab-group-body-container");
  if (!bodyContainer) {
    console.error("Could not locate tab group body container.");
    return;
  }
  const groupTabs = bodyContainer.getElementsByClassName("cdrm-tab-group-item");
  for (let i = 0; i < groupTabs.length; i++) {
    const tab = groupTabs.item(i);
    tab.style.transition = "transform 0.3s ease-in-out";
    tab.style.transform = `translateX(-${focusedIndex === 0 ? 0 : focusedIndex / groupTabs.length}%)`;
  }
  const tabGroupId = container.getAttribute("data-cdrm-group");
  if (!tabGroupId) {
    console.error("Could not locate tab group id. Can't continue.");
    return;
  }
  const focusedTab = bodyContainer.querySelector(`#tab-${tabGroupId}-${focusedIndexString}`);
  if (!focusedTab) {
    console.error("Cold not locate focused tab. Cannot continue with transition.");
    return;
  }
  const targetHeight = Math.min(focusedTab.getBoundingClientRect().height, 450);
  bodyContainer.style.transition = animate ? "height 0.3s ease-in-out" : "none";
  bodyContainer.style.overflowY = targetHeight === 450 ? "auto" : "hidden";
  bodyContainer.style.height = `${targetHeight}px`;
}
const onTabResize = () => {
  const containers = document.getElementsByClassName("cdrm-tab-group");
  for (let i = 0; i < containers.length; i++) {
    const tabGroup = containers.item(i);
    if (tabGroup) {
      handleTabGroupRowAndHeight(tabGroup);
    }
  }
};
const onTabLoad = () => {
  const containers = document.getElementsByClassName("cdrm-tab-group");
  for (let i = 0; i < containers.length; i++) {
    const tabGroup = containers.item(i);
    handleTabGroupRowAndHeight(tabGroup);
    const observer = new MutationObserver(() => {
      handleTabGroupRowAndHeight(tabGroup);
    });
    observer.observe(tabGroup, {
      attributes: true,
      attributeFilter: ["data-cdrm-focused-idx"]
    });
    const tabs = tabGroup.getElementsByClassName("cdrm-tab-group-item");
    for (let j = 0; j < tabs.length; j++) {
      const tab = tabs.item(j);
      if (tab) {
        observeContentHeight(tab, () => handleTabGroupRowAndHeight(tabGroup, false));
      }
    }
  }
};
const onFootnoteAnchorClick = (e) => {
  const target = e.currentTarget;
  const footer = document.querySelector(`a[data-cdrm-for="${target.id}"]`);
  if (!footer) {
    console.error("Could not find footer for footnote anchor");
    return;
  }
  footer.scrollIntoView({
    behavior: "smooth"
  });
};
const onFootnoteClick = (e) => {
  const target = e.currentTarget;
  const anchorId = target.getAttribute("data-cdrm-for");
  if (!anchorId) {
    console.error("Could not find anchor id.");
    return;
  }
  const anchor = document.getElementById(anchorId);
  if (!anchor) {
    console.error("Could not find an assocated anchor the footnote footer.");
    return;
  }
  anchor.scrollIntoView({
    behavior: "smooth"
  });
};
const onFootnotesLoad = () => {
  const ems = document.getElementsByClassName("cdrm-footnote");
  for (let i = 0; i < ems.length; i++) {
    const item = ems.item(i);
    if (item) {
      item.addEventListener("click", onFootnoteClick);
    }
  }
  const anchors = document.getElementsByClassName("cdrm-footnote-anchor");
  for (let i = 0; i < anchors.length; i++) {
    const item = anchors.item(i);
    if (item) {
      item.addEventListener("click", onFootnoteAnchorClick);
    }
  }
};
const PLOTLY_CDN = "https://cdn.plot.ly/plotly-3.4.0.min.js";
const plotWindow = () => window;
let loading = null;
const drawn = /* @__PURE__ */ new WeakMap();
const drawing = /* @__PURE__ */ new WeakMap();
let themeObserver = null;
function loadPlotly() {
  const win = plotWindow();
  if (win.Plotly) {
    return Promise.resolve(win.Plotly);
  }
  if (loading) {
    return loading;
  }
  const next = win.cdrmLoadPlotly ? win.cdrmLoadPlotly().then(() => win.Plotly) : new Promise((resolve, reject) => {
    const script = document.createElement("script");
    script.src = PLOTLY_CDN;
    script.async = true;
    script.onload = () => resolve(win.Plotly);
    script.onerror = () => reject(new Error("plotly.js couldn't be loaded."));
    document.head.appendChild(script);
  });
  loading = next;
  next.catch(() => {
    if (loading === next) {
      loading = null;
    }
  });
  return next;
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
  const spec_layout = structuredClone(spec.layout);
  if (el.closest(".cdrmx-presentation")) {
    delete spec_layout.height;
  }
  const layout = merge(spec_layout, {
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
  // toImage is removed: the "download plot as png" button does not work inside the app webviews.
  modeBarButtonsToRemove: ["lasso2d", "select2d", "toImage"]
};
function showError(el, message) {
  el.textContent = message;
  el.style.display = "flex";
  el.style.alignItems = "center";
  el.style.justifyContent = "center";
  el.style.opacity = "0.7";
}
async function drawPlot(el, force) {
  const raw = el.getAttribute("data-cdrm-plot");
  if (!raw || drawing.get(el) === raw || !force && drawn.get(el) === raw) {
    return;
  }
  let spec;
  try {
    spec = JSON.parse(raw);
  } catch {
    return showError(el, "This plot's data couldn't be read.");
  }
  drawing.set(el, raw);
  try {
    const plotly = await loadPlotly();
    if (!el.isConnected) {
      return;
    }
    const { data, layout } = themed(spec, el);
    await plotly.react(el, data, layout, config);
    drawn.set(el, raw);
  } catch (e) {
    console.error("Conundrum couldn't draw a plot:", e);
    showError(el, "Plots need plotly.js, which couldn't be loaded. Check your connection and reload.");
  } finally {
    if (drawing.get(el) === raw) {
      drawing.delete(el);
    }
  }
}
const onPlotLoad = (force = false) => {
  const plots = document.getElementsByClassName("cdrm-plot-canvas");
  for (let i = 0; i < plots.length; i++) {
    void drawPlot(plots.item(i), force);
  }
};
const onPlotResize = () => {
  const plotly = plotWindow().Plotly;
  if (!plotly) {
    return;
  }
  const plots = document.getElementsByClassName("cdrm-plot-canvas");
  for (let i = 0; i < plots.length; i++) {
    const el = plots.item(i);
    if (drawn.has(el)) {
      plotly.Plots.resize(el);
    }
  }
};
const observePlotTheme = () => {
  if (themeObserver) {
    return;
  }
  themeObserver = new MutationObserver(() => onPlotLoad(true));
  for (const el of [document.documentElement, document.body]) {
    themeObserver.observe(el, { attributes: true, attributeFilter: ["class", "data-cdrm-theme"] });
  }
};
const methods = /* @__PURE__ */ Object.freeze(/* @__PURE__ */ Object.defineProperty({
  __proto__: null,
  handleConundrumAdmonitionHeight,
  handleConundrumTabClick,
  isDark,
  observeContentHeight,
  observePlotTheme,
  onAdmonitionHeadingClick,
  onCodeBlockContainerClick,
  onCopyCodeBlockClick,
  onFootnotesLoad,
  onPlotLoad,
  onPlotResize,
  onTabLoad,
  onTabResize,
  resolveColor,
  withAlpha,
  withoutTransition
}, Symbol.toStringTag, { value: "Module" }));
export {
  applyCopyConundrumCodeBlockListeners
};
//# sourceMappingURL=code_block.es.js.map
