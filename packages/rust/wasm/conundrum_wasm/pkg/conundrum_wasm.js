/* @ts-self-types="./conundrum_wasm.d.ts" */

/**
 * `Decimal` represents a 128 bit representation of a fixed-precision decimal number.
 * The finite set of values of type `Decimal` are of the form m / 10<sup>e</sup>,
 * where m is an integer such that -2<sup>96</sup> < m < 2<sup>96</sup>, and e is an integer
 * between 0 and 28 inclusive.
 */
export class Decimal {
    static __wrap(ptr) {
        const obj = Object.create(Decimal.prototype);
        obj.__wbg_ptr = ptr;
        DecimalFinalization.register(obj, obj.__wbg_ptr, obj);
        return obj;
    }
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        DecimalFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_decimal_free(ptr, 0);
    }
    /**
     * Returns a new `Decimal` object instance by converting a primitive number.
     *
     * Returns `undefined` in JavaScript if the value cannot be represented as a `Decimal`
     * (e.g. `NaN`, `Infinity`, or `-Infinity`).
     * @param {number} value
     * @returns {Decimal | undefined}
     */
    static fromNumber(value) {
        const ret = wasm.decimal_fromNumber(value);
        return ret === 0 ? undefined : Decimal.__wrap(ret);
    }
    /**
     * Returns a new `Decimal` object instance by parsing a string representation.
     *
     * Returns `undefined` in JavaScript if the string cannot be parsed as a valid `Decimal`.
     * @param {string} value
     * @returns {Decimal | undefined}
     */
    static fromString(value) {
        const ptr0 = passStringToWasm0(value, wasm.__wbindgen_export, wasm.__wbindgen_export2);
        const len0 = WASM_VECTOR_LEN;
        const ret = wasm.decimal_fromString(ptr0, len0);
        return ret === 0 ? undefined : Decimal.__wrap(ret);
    }
    /**
     * Returns the value of this `Decimal` converted to a primitive number.
     *
     * # Note
     * At the time of writing, the conversion from `Decimal` to `f64` cannot fail. To guard
     * against future implementation changes, `f64::NAN` is returned as a fallback value.
     * @returns {number}
     */
    toNumber() {
        const ret = wasm.decimal_toNumber(this.__wbg_ptr);
        return ret;
    }
    /**
     * Returns the string representation of this `Decimal`.
     *
     * This intentionally overrides the default JS `toString()` so that string coercion
     * (e.g. template literals, `console.log`) produces the decimal representation.
     * @returns {string}
     */
    toString() {
        let deferred1_0;
        let deferred1_1;
        try {
            const retptr = wasm.__wbindgen_add_to_stack_pointer(-16) >>> 0;
            wasm.decimal_toString(retptr, this.__wbg_ptr);
            var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
            var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
            deferred1_0 = r0;
            deferred1_1 = r1;
            return getStringFromWasm0(r0, r1);
        } finally {
            wasm.__wbindgen_add_to_stack_pointer(16);
            wasm.__wbindgen_export3(deferred1_0, deferred1_1, 1);
        }
    }
}
if (Symbol.dispose) Decimal.prototype[Symbol.dispose] = Decimal.prototype.free;

/**
 * Global context struct for KaTeX
 *
 * The KatexContext serves as the central registry for all KaTeX functionality,
 * containing mappings for functions, HTML/MathML builders, symbols, and
 * environments. This design enables runtime extensibility of LaTeX commands
 * without recompilation.
 */
export class KatexContext {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        KatexContextFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_katexcontext_free(ptr, 0);
    }
}
if (Symbol.dispose) KatexContext.prototype[Symbol.dispose] = KatexContext.prototype.free;

/**
 * Main error type thrown by KaTeX functions when something has gone wrong.
 * This is used to distinguish internal errors from errors in the expression
 * that the user provided.
 */
export class ParseError {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        ParseErrorFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_parseerror_free(ptr, 0);
    }
}
if (Symbol.dispose) ParseError.prototype[Symbol.dispose] = ParseError.prototype.free;

/**
 * Core settings structure for KaTeX rendering configuration.
 *
 * This struct contains all resolved configuration options that control
 * KaTeX's behavior during mathematical expression parsing and rendering.
 * Unlike the builder inputs, all fields have concrete values with no options.
 *
 * # LaTeX/KaTeX Context
 * These settings correspond to LaTeX document and package options that affect
 * mathematical typesetting. KaTeX uses this structure to maintain consistent
 * rendering behavior across different expressions and contexts.
 *
 * # Cross-references
 * - See [`Settings::builder`] for ergonomic construction of settings.
 * - Related to [`OutputFormat`], [`StrictSetting`], and [`TrustSetting`].
 * - Methods provide validation and utility functions.
 */
export class Settings {
    __destroy_into_raw() {
        const ptr = this.__wbg_ptr;
        this.__wbg_ptr = 0;
        SettingsFinalization.unregister(this);
        return ptr;
    }
    free() {
        const ptr = this.__destroy_into_raw();
        wasm.__wbg_settings_free(ptr, 0);
    }
    /**
     * Whether `\color` commands affect surrounding text color.
     *
     * When `true`, color commands modify text color. When `false`,
     * they only affect mathematical content.
     * @returns {boolean}
     */
    get color_is_text_color() {
        const ret = wasm.__wbg_get_settings_color_is_text_color(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Color value for mathematical content.
     *
     * CSS color value used for rendering mathematical expressions.
     * @returns {string | undefined}
     */
    get color() {
        try {
            const retptr = wasm.__wbindgen_add_to_stack_pointer(-16) >>> 0;
            wasm.__wbg_get_settings_color(retptr, this.__wbg_ptr);
            var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
            var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
            let v1;
            if (r0 !== 0) {
                v1 = getStringFromWasm0(r0, r1);
                wasm.__wbindgen_export3(r0, r1 * 1, 1);
            }
            return v1;
        } finally {
            wasm.__wbindgen_add_to_stack_pointer(16);
        }
    }
    /**
     * Whether mathematical expressions are rendered in display (block) mode.
     *
     * When `true`, equations are centered and displayed on separate lines
     * with larger fonts. When `false`, equations are rendered inline.
     * @returns {boolean}
     */
    get display_mode() {
        const ret = wasm.__wbg_get_settings_display_mode(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * CSS color value used for rendering error messages.
     *
     * Applied to error text when `throw_on_error` is `false`.
     * @returns {string}
     */
    get error_color() {
        let deferred1_0;
        let deferred1_1;
        try {
            const retptr = wasm.__wbindgen_add_to_stack_pointer(-16) >>> 0;
            wasm.__wbg_get_settings_error_color(retptr, this.__wbg_ptr);
            var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
            var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
            deferred1_0 = r0;
            deferred1_1 = r1;
            return getStringFromWasm0(r0, r1);
        } finally {
            wasm.__wbindgen_add_to_stack_pointer(16);
            wasm.__wbindgen_export3(deferred1_0, deferred1_1, 1);
        }
    }
    /**
     * Whether equations are flushed to the left margin.
     *
     * When `true`, equations are left-aligned instead of centered.
     * @returns {boolean}
     */
    get fleqn() {
        const ret = wasm.__wbg_get_settings_fleqn(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Whether settings persist globally across render calls.
     *
     * When `true`, settings remain active for subsequent expressions.
     * @returns {boolean}
     */
    get global_group() {
        const ret = wasm.__wbg_get_settings_global_group(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Whether equation numbers are placed on the left side.
     *
     * Controls the positioning of equation numbers in numbered environments.
     * @returns {boolean}
     */
    get leqno() {
        const ret = wasm.__wbg_get_settings_leqno(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Maximum limit for macro expansion iterations.
     *
     * Prevents infinite loops in macro expansion.
     * @returns {number}
     */
    get max_expand() {
        const ret = wasm.__wbg_get_settings_max_expand(this.__wbg_ptr);
        return ret >>> 0;
    }
    /**
     * Maximum allowed size for rendered expressions.
     *
     * Prevents excessive memory usage from very large expressions. In points.
     * @returns {number}
     */
    get max_size() {
        const ret = wasm.__wbg_get_settings_max_size(this.__wbg_ptr);
        return ret;
    }
    /**
     * Minimum thickness for rendered rules (lines).
     *
     * Prevents lines from becoming too thin to be visible. In points.
     * @returns {number}
     */
    get min_rule_thickness() {
        const ret = wasm.__wbg_get_settings_min_rule_thickness(this.__wbg_ptr);
        return ret;
    }
    /**
     * Size multiplier for scaling rendered expressions.
     *
     * Controls the overall size scaling factor for mathematical expressions.
     * @returns {number}
     */
    get size_multiplier() {
        const ret = wasm.__wbg_get_settings_size_multiplier(this.__wbg_ptr);
        return ret;
    }
    /**
     * Whether parsing/rendering errors should throw exceptions.
     *
     * When `true`, errors cause panics. When `false`, errors are rendered
     * as colored text in the output.
     * @returns {boolean}
     */
    get throw_on_error() {
        const ret = wasm.__wbg_get_settings_throw_on_error(this.__wbg_ptr);
        return ret !== 0;
    }
    /**
     * Whether `\color` commands affect surrounding text color.
     *
     * When `true`, color commands modify text color. When `false`,
     * they only affect mathematical content.
     * @param {boolean} arg0
     */
    set color_is_text_color(arg0) {
        wasm.__wbg_set_settings_color_is_text_color(this.__wbg_ptr, arg0);
    }
    /**
     * Color value for mathematical content.
     *
     * CSS color value used for rendering mathematical expressions.
     * @param {string | null} [arg0]
     */
    set color(arg0) {
        var ptr0 = isLikeNone(arg0) ? 0 : passStringToWasm0(arg0, wasm.__wbindgen_export, wasm.__wbindgen_export2);
        var len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_settings_color(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Whether mathematical expressions are rendered in display (block) mode.
     *
     * When `true`, equations are centered and displayed on separate lines
     * with larger fonts. When `false`, equations are rendered inline.
     * @param {boolean} arg0
     */
    set display_mode(arg0) {
        wasm.__wbg_set_settings_display_mode(this.__wbg_ptr, arg0);
    }
    /**
     * CSS color value used for rendering error messages.
     *
     * Applied to error text when `throw_on_error` is `false`.
     * @param {string} arg0
     */
    set error_color(arg0) {
        const ptr0 = passStringToWasm0(arg0, wasm.__wbindgen_export, wasm.__wbindgen_export2);
        const len0 = WASM_VECTOR_LEN;
        wasm.__wbg_set_settings_error_color(this.__wbg_ptr, ptr0, len0);
    }
    /**
     * Whether equations are flushed to the left margin.
     *
     * When `true`, equations are left-aligned instead of centered.
     * @param {boolean} arg0
     */
    set fleqn(arg0) {
        wasm.__wbg_set_settings_fleqn(this.__wbg_ptr, arg0);
    }
    /**
     * Whether settings persist globally across render calls.
     *
     * When `true`, settings remain active for subsequent expressions.
     * @param {boolean} arg0
     */
    set global_group(arg0) {
        wasm.__wbg_set_settings_global_group(this.__wbg_ptr, arg0);
    }
    /**
     * Whether equation numbers are placed on the left side.
     *
     * Controls the positioning of equation numbers in numbered environments.
     * @param {boolean} arg0
     */
    set leqno(arg0) {
        wasm.__wbg_set_settings_leqno(this.__wbg_ptr, arg0);
    }
    /**
     * Maximum limit for macro expansion iterations.
     *
     * Prevents infinite loops in macro expansion.
     * @param {number} arg0
     */
    set max_expand(arg0) {
        wasm.__wbg_set_settings_max_expand(this.__wbg_ptr, arg0);
    }
    /**
     * Maximum allowed size for rendered expressions.
     *
     * Prevents excessive memory usage from very large expressions. In points.
     * @param {number} arg0
     */
    set max_size(arg0) {
        wasm.__wbg_set_settings_max_size(this.__wbg_ptr, arg0);
    }
    /**
     * Minimum thickness for rendered rules (lines).
     *
     * Prevents lines from becoming too thin to be visible. In points.
     * @param {number} arg0
     */
    set min_rule_thickness(arg0) {
        wasm.__wbg_set_settings_min_rule_thickness(this.__wbg_ptr, arg0);
    }
    /**
     * Size multiplier for scaling rendered expressions.
     *
     * Controls the overall size scaling factor for mathematical expressions.
     * @param {number} arg0
     */
    set size_multiplier(arg0) {
        wasm.__wbg_set_settings_size_multiplier(this.__wbg_ptr, arg0);
    }
    /**
     * Whether parsing/rendering errors should throw exceptions.
     *
     * When `true`, errors cause panics. When `false`, errors are rendered
     * as colored text in the output.
     * @param {boolean} arg0
     */
    set throw_on_error(arg0) {
        wasm.__wbg_set_settings_throw_on_error(this.__wbg_ptr, arg0);
    }
}
if (Symbol.dispose) Settings.prototype[Symbol.dispose] = Settings.prototype.free;

/**
 * @param {string} cdrm
 * @param {any} ui_params
 * @param {any} modifiers
 * @param {boolean} trusted
 * @returns {any}
 */
export function compile_cdrm(cdrm, ui_params, modifiers, trusted) {
    try {
        const retptr = wasm.__wbindgen_add_to_stack_pointer(-16) >>> 0;
        const val2 = +trusted;
        const ptr0 = passStringToWasm0(cdrm, wasm.__wbindgen_export, wasm.__wbindgen_export2);
        const len0 = WASM_VECTOR_LEN;
        wasm.compile_cdrm(retptr, ptr0, len0, ui_params, modifiers, val2);
        var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
        var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
        var r2 = getDataViewMemory0().getInt32(retptr + 4 * 2, true);
        if (r2) {
            throw takeFromExternrefTable0(r1);
        }
        return takeFromExternrefTable0(r0);
    } finally {
        wasm.__wbindgen_add_to_stack_pointer(16);
    }
}

/**
 * @param {string} query
 * @param {number} page
 * @param {number} per_page
 * @returns {any}
 */
export function search_conundrum_emojis(query, page, per_page) {
    try {
        const retptr = wasm.__wbindgen_add_to_stack_pointer(-16) >>> 0;
        const val2 = +page;
        const val3 = +per_page;
        const ptr0 = passStringToWasm0(query, wasm.__wbindgen_export, wasm.__wbindgen_export2);
        const len0 = WASM_VECTOR_LEN;
        wasm.search_conundrum_emojis(retptr, ptr0, len0, val2, val3);
        var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
        var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
        var r2 = getDataViewMemory0().getInt32(retptr + 4 * 2, true);
        if (r2) {
            throw takeFromExternrefTable0(r1);
        }
        return takeFromExternrefTable0(r0);
    } finally {
        wasm.__wbindgen_add_to_stack_pointer(16);
    }
}

/**
 * @param {string} query
 * @param {string} container_id
 * @param {number} page
 * @param {number} per_page
 * @returns {any}
 */
export function search_conundrum_emojis_in_docs_container(query, container_id, page, per_page) {
    try {
        const retptr = wasm.__wbindgen_add_to_stack_pointer(-16) >>> 0;
        const val3 = +page;
        const val4 = +per_page;
        let ptr0, len0, ptr1, len1;
        try {
            ptr0 = passStringToWasm0(query, wasm.__wbindgen_export, wasm.__wbindgen_export2);
            len0 = WASM_VECTOR_LEN;
            ptr1 = passStringToWasm0(container_id, wasm.__wbindgen_export, wasm.__wbindgen_export2);
            len1 = WASM_VECTOR_LEN;
        } catch (e) {
            if (ptr1) { wasm.__wbindgen_export3(ptr1, len1 * 1, 1); }
            if (ptr0) { wasm.__wbindgen_export3(ptr0, len0 * 1, 1); }
            throw e;
        }
        wasm.search_conundrum_emojis_in_docs_container(retptr, ptr0, len0, ptr1, len1, val3, val4);
        var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
        var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
        var r2 = getDataViewMemory0().getInt32(retptr + 4 * 2, true);
        if (r2) {
            throw takeFromExternrefTable0(r1);
        }
        return takeFromExternrefTable0(r0);
    } finally {
        wasm.__wbindgen_add_to_stack_pointer(16);
    }
}

/**
 * The HTML of the icons matching the query, for the `Icon??` documentation.
 * @param {string} query
 * @param {number} page
 * @param {number} per_page
 * @returns {string}
 */
export function search_conundrum_icons_to_docs_html(query, page, per_page) {
    let deferred5_0;
    let deferred5_1;
    try {
        const retptr = wasm.__wbindgen_add_to_stack_pointer(-16) >>> 0;
        const val2 = +page;
        const val3 = +per_page;
        const ptr0 = passStringToWasm0(query, wasm.__wbindgen_export, wasm.__wbindgen_export2);
        const len0 = WASM_VECTOR_LEN;
        wasm.search_conundrum_icons_to_docs_html(retptr, ptr0, len0, val2, val3);
        var r0 = getDataViewMemory0().getInt32(retptr + 4 * 0, true);
        var r1 = getDataViewMemory0().getInt32(retptr + 4 * 1, true);
        var r2 = getDataViewMemory0().getInt32(retptr + 4 * 2, true);
        var r3 = getDataViewMemory0().getInt32(retptr + 4 * 3, true);
        var ptr4 = r0;
        var len4 = r1;
        if (r3) {
            ptr4 = 0; len4 = 0;
            throw takeFromExternrefTable0(r2);
        }
        deferred5_0 = ptr4;
        deferred5_1 = len4;
        return getStringFromWasm0(ptr4, len4);
    } finally {
        wasm.__wbindgen_add_to_stack_pointer(16);
        wasm.__wbindgen_export3(deferred5_0, deferred5_1, 1);
    }
}
function __wbg_get_imports() {
    const import0 = {
        __proto__: null,
        __wbg_Error_208446807d0d1e30: function(arg0, arg1) {
            const ret = Error(getStringFromWasm0(arg0, arg1));
            return ret;
        },
        __wbg___wbindgen_boolean_get_4f1baf9a00be3c74: function(arg0) {
            const v = arg0;
            const ret = typeof(v) === 'boolean' ? v : undefined;
            return isLikeNone(ret) ? 0xFFFFFF : ret ? 1 : 0;
        },
        __wbg___wbindgen_debug_string_f249a2a76caa9a55: function(arg0, arg1) {
            const ret = debugString(arg1);
            const ptr1 = passStringToWasm0(ret, wasm.__wbindgen_export, wasm.__wbindgen_export2);
            const len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_in_3f58a9d3b3a7eed2: function(arg0, arg1) {
            const ret = arg0 in arg1;
            return ret;
        },
        __wbg___wbindgen_is_function_741ff2bb612836f5: function(arg0) {
            const ret = typeof(arg0) === 'function';
            return ret;
        },
        __wbg___wbindgen_is_object_8b968c3ab8e96595: function(arg0) {
            const val = arg0;
            const ret = typeof(val) === 'object' && val !== null;
            return ret;
        },
        __wbg___wbindgen_is_string_fc456fee5d3317de: function(arg0) {
            const ret = typeof(arg0) === 'string';
            return ret;
        },
        __wbg___wbindgen_is_undefined_be5b34249ff1fc15: function(arg0) {
            const ret = arg0 === undefined;
            return ret;
        },
        __wbg___wbindgen_jsval_loose_eq_b2f214e2e4b30e36: function(arg0, arg1) {
            const ret = arg0 == arg1;
            return ret;
        },
        __wbg___wbindgen_number_get_934b640d0889af78: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'number' ? obj : undefined;
            getDataViewMemory0().setFloat64((arg0 >>> 0) + 8 * 1, isLikeNone(ret) ? 0 : ret, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, !isLikeNone(ret), true);
        },
        __wbg___wbindgen_string_get_7ce8eee7fd327545: function(arg0, arg1) {
            const obj = arg1;
            const ret = typeof(obj) === 'string' ? obj : undefined;
            var ptr1 = isLikeNone(ret) ? 0 : passStringToWasm0(ret, wasm.__wbindgen_export, wasm.__wbindgen_export2);
            var len1 = WASM_VECTOR_LEN;
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 1, len1, true);
            getDataViewMemory0().setInt32((arg0 >>> 0) + 4 * 0, ptr1, true);
        },
        __wbg___wbindgen_throw_4c88d8bf264fd984: function(arg0, arg1) {
            throw new Error(getStringFromWasm0(arg0, arg1));
        },
        __wbg_call_40b008ba32f73991: function() { return handleError(function (arg0, arg1) {
            const ret = arg0.call(arg1);
            return ret;
        }, arguments); },
        __wbg_done_57e08d0be6e30c02: function(arg0) {
            const ret = arg0.done;
            return ret;
        },
        __wbg_entries_7bb1459bd9b5c2b9: function(arg0) {
            const ret = Object.entries(arg0);
            return ret;
        },
        __wbg_getRandomValues_8b6f1f663e6f188d: function() { return handleError(function (arg0, arg1) {
            globalThis.crypto.getRandomValues(getArrayU8FromWasm0(arg0, arg1));
        }, arguments); },
        __wbg_get_635eea311fa1a291: function() { return handleError(function (arg0, arg1) {
            const ret = Reflect.get(arg0, arg1);
            return ret;
        }, arguments); },
        __wbg_get_d7176cfb76d71114: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_unchecked_e6325ad374eff861: function(arg0, arg1) {
            const ret = arg0[arg1 >>> 0];
            return ret;
        },
        __wbg_get_with_ref_key_fc601247060b7204: function(arg0, arg1) {
            const ret = arg0[arg1];
            return ret;
        },
        __wbg_instanceof_ArrayBuffer_12cdaa4161423e6b: function(arg0) {
            let result;
            try {
                result = arg0 instanceof ArrayBuffer;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_instanceof_Uint8Array_d7aeb0dcb3108fea: function(arg0) {
            let result;
            try {
                result = arg0 instanceof Uint8Array;
            } catch (_) {
                result = false;
            }
            const ret = result;
            return ret;
        },
        __wbg_isArray_bcf1376d0d732d08: function(arg0) {
            const ret = Array.isArray(arg0);
            return ret;
        },
        __wbg_iterator_e4c5e8f68ada7b58: function() {
            const ret = Symbol.iterator;
            return ret;
        },
        __wbg_length_186163212ffe79c3: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_length_b03a0fabb109b1e9: function(arg0) {
            const ret = arg0.length;
            return ret;
        },
        __wbg_new_13de428334042d26: function(arg0) {
            const ret = new Uint8Array(arg0);
            return ret;
        },
        __wbg_new_37eb45aaf5eeb820: function() {
            const ret = new Array();
            return ret;
        },
        __wbg_new_7075786089b89c5e: function() {
            const ret = new Map();
            return ret;
        },
        __wbg_new_cd4348290afae586: function() {
            const ret = new Object();
            return ret;
        },
        __wbg_next_178c1651c11432b3: function(arg0) {
            const ret = arg0.next;
            return ret;
        },
        __wbg_next_af5ac6a08bb0a717: function() { return handleError(function (arg0) {
            const ret = arg0.next();
            return ret;
        }, arguments); },
        __wbg_prototypesetcall_13162965d1fe7aa3: function(arg0, arg1, arg2) {
            Uint8Array.prototype.set.call(getArrayU8FromWasm0(arg0, arg1), arg2);
        },
        __wbg_set_8282f7e0d2d01336: function(arg0, arg1, arg2) {
            const ret = arg0.set(arg1, arg2);
            return ret;
        },
        __wbg_set_d2d33b52458e984a: function(arg0, arg1, arg2) {
            arg0[arg1 >>> 0] = arg2;
        },
        __wbg_set_e4b9a833d288759a: function(arg0, arg1, arg2) {
            arg0[arg1] = arg2;
        },
        __wbg_value_e0f328965e184931: function(arg0) {
            const ret = arg0.value;
            return ret;
        },
        __wbindgen_generic_0000000000000001: function(arg0) {
            // Cast intrinsic for `F64 -> Externref`.
            const ret = arg0;
            return ret;
        },
        __wbindgen_generic_0000000000000002: function(arg0, arg1) {
            // Cast intrinsic for `Ref(String) -> Externref`.
            const ret = getStringFromWasm0(arg0, arg1);
            return ret;
        },
        __wbindgen_init_externref_table: function() {
            const table = wasm.__wbindgen_externrefs;
            table.set(0, undefined);
            table.set(1024, undefined);
            table.set(1025, null);
            table.set(1026, true);
            table.set(1027, false);
        },
    };
    return {
        __proto__: null,
        "./conundrum_wasm_bg.js": import0,
    };
}

const DecimalFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_decimal_free(ptr, 1));
const KatexContextFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_katexcontext_free(ptr, 1));
const ParseErrorFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_parseerror_free(ptr, 1));
const SettingsFinalization = (typeof FinalizationRegistry === 'undefined')
    ? { register: () => {}, unregister: () => {} }
    : new FinalizationRegistry(ptr => wasm.__wbg_settings_free(ptr, 1));

function addToExternrefTable0(obj) {
    const idx = wasm.__wbindgen_export5();
    wasm.__wbindgen_externrefs.set(idx, obj);
    return idx;
}

function debugString(val) {
    switch (typeof val) {
        // primitive types
        case 'number':
        case 'boolean':
        case 'undefined':
        return `${val}`;
        case 'string':
        return JSON.stringify(val);
        case 'bigint':
        return `${val}n`;
        case 'symbol':
        return val.description !== undefined
            ? `Symbol(${val.description})`
            : 'Symbol';
        case 'function':
        return typeof val.name === 'string' && val.name !== ''
            ? `Function(${val.name})`
            : 'Function';
        case 'object': {
            if (val === null) {
                return 'null';
            }
            // objects
            if (Array.isArray(val)) {
                return '[' + Array.from(val, debugString).join(', ') + ']';
            }
            // errors
            if (val instanceof Error) {
                return `${val.name}: ${val.message}\n${val.stack}`;
            }

            const toStringOutput = toString.call(val);
            // Test for built-in
            const className = /\[object ([^\]]+)\]/.exec(toStringOutput)?.[1];

            // Failed to match the standard '[object ClassName]'
            if (className === undefined) {
                return toStringOutput;
            }
            if (className === 'Object') {
                // we're a user defined class or Object
                // JSON.stringify avoids problems with cycles, and is generally much
                // easier than looping through ownProperties of `val`.
                try {
                    return 'Object(' + JSON.stringify(val) + ')';
                } catch (_) {
                    return 'Object';
                }
            }
            // TODO we could test for more things here, like `Set`s and `Map`s.
            return className;
        }
        // Per MDN: 'This list of values is exhaustive.'
        // https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Operators/typeof#description
    }
}

function getArrayU8FromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return getUint8ArrayMemory0().subarray(ptr / 1, ptr / 1 + len);
}

let cachedDataViewMemory0 = null;
function getDataViewMemory0() {
    if (cachedDataViewMemory0 === null || cachedDataViewMemory0.buffer.detached === true || (cachedDataViewMemory0.buffer.detached === undefined && cachedDataViewMemory0.buffer !== wasm.memory.buffer)) {
        cachedDataViewMemory0 = new DataView(wasm.memory.buffer);
    }
    return cachedDataViewMemory0;
}

function getStringFromWasm0(ptr, len) {
    ptr = ptr >>> 0;
    return decodeText(getUint8ArrayMemory0().subarray(ptr, ptr + len));
}

let cachedUint8ArrayMemory0 = null;
function getUint8ArrayMemory0() {
    if (cachedUint8ArrayMemory0 === null || cachedUint8ArrayMemory0.byteLength === 0) {
        cachedUint8ArrayMemory0 = new Uint8Array(wasm.memory.buffer);
    }
    return cachedUint8ArrayMemory0;
}

function handleError(f, args) {
    try {
        return f.apply(this, args);
    } catch (e) {
        const idx = addToExternrefTable0(e);
        wasm.__wbindgen_export4(idx);
    }
}

function isLikeNone(x) {
    return x === undefined || x === null;
}

function passStringToWasm0(arg, malloc, realloc) {
    if (realloc === undefined) {
        const buf = cachedTextEncoder.encode(arg);
        const ptr = malloc(buf.length, 1) >>> 0;
        getUint8ArrayMemory0().subarray(ptr, ptr + buf.length).set(buf);
        WASM_VECTOR_LEN = buf.length;
        return ptr;
    }

    let len = arg.length;
    let ptr = malloc(len, 1) >>> 0;

    const mem = getUint8ArrayMemory0();

    let offset = 0;

    for (; offset < len; offset++) {
        const code = arg.charCodeAt(offset);
        if (code > 0x7F) break;
        mem[ptr + offset] = code;
    }
    if (offset !== len) {
        if (offset !== 0) {
            arg = arg.slice(offset);
        }
        ptr = realloc(ptr, len, len = offset + arg.length * 3, 1) >>> 0;
        const view = getUint8ArrayMemory0().subarray(ptr + offset, ptr + len);
        const ret = cachedTextEncoder.encodeInto(arg, view);

        offset += ret.written;
        ptr = realloc(ptr, len, offset, 1) >>> 0;
    }

    WASM_VECTOR_LEN = offset;
    return ptr;
}

function takeFromExternrefTable0(idx) {
    const value = wasm.__wbindgen_externrefs.get(idx);
    wasm.__wbindgen_export6(idx);
    return value;
}

let cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
cachedTextDecoder.decode();
const MAX_SAFARI_DECODE_BYTES = 2146435072;
let numBytesDecoded = 0;
function decodeText(bytes) {
    numBytesDecoded += bytes.length;
    if (numBytesDecoded >= MAX_SAFARI_DECODE_BYTES) {
        cachedTextDecoder = new TextDecoder('utf-8', { ignoreBOM: true });
        cachedTextDecoder.decode();
        numBytesDecoded = bytes.length;
    }
    return cachedTextDecoder.decode(bytes);
}

const cachedTextEncoder = new TextEncoder();

if (!('encodeInto' in cachedTextEncoder)) {
    cachedTextEncoder.encodeInto = function (arg, view) {
        const buf = cachedTextEncoder.encode(arg);
        view.set(buf);
        return {
            read: arg.length,
            written: buf.length
        };
    };
}

let WASM_VECTOR_LEN = 0;

let wasmModule, wasmInstance, wasm;
function __wbg_finalize_init(instance, module) {
    wasmInstance = instance;
    wasm = instance.exports;
    wasmModule = module;
    cachedDataViewMemory0 = null;
    cachedUint8ArrayMemory0 = null;
    wasm.__wbindgen_start();
    return wasm;
}

async function __wbg_load(module, imports) {
    if (typeof Response === 'function' && module instanceof Response) {
        if (!module.ok) {
            throw new Error(`failed to fetch Wasm: ${module.status} ${module.statusText} fetching '${module.url}'`);
        }

        if (typeof WebAssembly.instantiateStreaming === 'function') {
            try {
                return await WebAssembly.instantiateStreaming(module, imports);
            } catch (e) {
                const validResponse = expectedResponseType(module.type);

                if (validResponse && module.headers.get('Content-Type') !== 'application/wasm') {
                    console.warn("`WebAssembly.instantiateStreaming` failed because your server does not serve Wasm with `application/wasm` MIME type. Falling back to `WebAssembly.instantiate` which is slower. Original error:\n", e);

                } else { throw e; }
            }
        }

        const bytes = await module.arrayBuffer();
        return await WebAssembly.instantiate(bytes, imports);
    } else {
        const instance = await WebAssembly.instantiate(module, imports);

        if (instance instanceof WebAssembly.Instance) {
            return { instance, module };
        } else {
            return instance;
        }
    }

    function expectedResponseType(type) {
        switch (type) {
            case 'basic': case 'cors': case 'default': return true;
        }
        return false;
    }
}

function initSync(module) {
    if (wasm !== undefined) return wasm;


    if (module !== undefined) {
        if (Object.getPrototypeOf(module) === Object.prototype) {
            ({module} = module)
        } else {
            console.warn('using deprecated parameters for `initSync()`; pass a single object instead')
        }
    }

    const imports = __wbg_get_imports();
    if (!(module instanceof WebAssembly.Module)) {
        module = new WebAssembly.Module(module);
    }
    const instance = new WebAssembly.Instance(module, imports);
    return __wbg_finalize_init(instance, module);
}

let __wbg_init_promise;
async function __wbg_init(module_or_path) {
    if (wasm !== undefined) return wasm;
    if (__wbg_init_promise === undefined) {
        __wbg_init_promise = __wbg_init_once(module_or_path);
        __wbg_init_promise.catch(() => { __wbg_init_promise = undefined; });
    }
    return __wbg_init_promise;
}

async function __wbg_init_once(module_or_path) {

    if (module_or_path !== undefined) {
        if (Object.getPrototypeOf(module_or_path) === Object.prototype) {
            ({module_or_path} = module_or_path)
        } else {
            console.warn('using deprecated parameters for the initialization function; pass a single object instead')
        }
    }

    if (module_or_path === undefined) {
        module_or_path = new URL('conundrum_wasm_bg.wasm', import.meta.url);
    }
    const imports = __wbg_get_imports();

    if (typeof module_or_path === 'string' || (typeof Request === 'function' && module_or_path instanceof Request) || (typeof URL === 'function' && module_or_path instanceof URL)) {
        module_or_path = fetch(module_or_path);
    }

    const { instance, module } = await __wbg_load(await module_or_path, imports);

    return __wbg_finalize_init(instance, module);
}

export { initSync, __wbg_init as default };
