/**
 * @file Tree-sitter grammar for Conundrum, a superset of Markdown/MDX.
 * @author Andrew Mueller (fluster.eyeoh@gmail.com) <fluster.eyeoh@gmail.com>
 * @license MIT
 *
 * Written for editor highlighting (Helix/Ghostty in Fluster). It mirrors the constructs of the
 * Conundrum parser (packages/rust/conundrum/src/lang/runtime/parse_conundrum_string.rs):
 *
 *  - Markdown: headings (with `{#id}`), block quotes, lists, task lists (`[ ] [x] [?] [-] [!]`),
 *    thematic breaks, fenced code (```lang -- title="…"), tables, emphasis, strikethrough, inline
 *    code (with a `{:lang}` suffix), links, footnotes (`[^1]`, `[^1]:`).
 *  - Math: inline `$…$`, display `$$…$$`, block `$$ {#id} … $$`.
 *  - Conundrum: components (`<Card title="…" large={2} sidebar>…</Card>`, `<EqRef id="x" />`),
 *    section rules (`--- Title ---`), docs commands (`Docs?`, `Card??`), comments (`//**: …`),
 *    citations (`[[cite:key]]`), tags (`[[#tag]]`), note links (`[text](note:id)`), DOM-id links
 *    (`[text](id:x)`), emoji (`:rocket:`), and YAML front matter.
 *
 * The grammar is line oriented. An external scanner emits a zero-width `_bol` token at the start of
 * every non-blank line, and block constructs only begin after it, so `#`, `-`, `>`, `|`, `$$`, ```
 * are treated as block markers at the start of a line only (also inside multi-line components).
 */

/// <reference types="tree-sitter-cli/dsl" />
// @ts-check

const NEWLINE = /\r?\n/;

/** Block markers win over paragraph text at the start of a line. */
const BLOCK = 2;
/** Constructs that must beat block markers or longer text matches. */
const STRONG = 3;

/**
 * A line-level construct: a marker followed by inline content. Line endings are never part of a
 * block; `_line` / `_component_content` consume them.
 * @param {RuleOrLiteral} marker
 * @param {GrammarSymbols<string>} $
 */
const line = (marker, $) => prec.right(seq(marker, repeat($._inline)));

export default grammar({
  name: "conundrum",

  // `code_span_content` is external so a trailing `{:lang}` is split off only when it sits right
  // before the closing backtick (`{:a}{:b}` is content `{:a}` + language `{:b}`).
  // `logic_content` is external so a `Logic` block's Rhai is one raw node, up to `</Logic>`.
  externals: ($) => [$._bol, $.front_matter, $._error_sentinel, $.code_span_content, $.logic_content],

  // Whitespace is meaningful in Markdown, so nothing is skipped implicitly.
  extras: () => [],

  rules: {
    document: ($) => seq(optional($.front_matter), repeat($._line)),

    _line: ($) => choice(seq($._bol, $._block), $._newline),

    _newline: () => NEWLINE,

    // ------------------------------------------------------------------------------------------
    // Blocks (always preceded by `_bol`)
    // ------------------------------------------------------------------------------------------

    _block: ($) =>
      choice(
        $.heading,
        $.block_quote,
        $.list_item,
        $.thematic_break,
        $.section_rule,
        $.comment,
        $.docs_command,
        $.footnote_definition,
        $.table_row,
        $.table_delimiter_row,
        $.fenced_code_block,
        $.math_block,
        $.paragraph,
      ),

    paragraph: ($) => prec.right(repeat1($._inline)),

    heading: ($) =>
      line(
        choice(
          $.atx_h1_marker,
          $.atx_h2_marker,
          $.atx_h3_marker,
          $.atx_h4_marker,
          $.atx_h5_marker,
          $.atx_h6_marker,
        ),
        $,
      ),
    atx_h1_marker: () => token(prec(BLOCK, /[ ]{0,3}#[ \t]+/)),
    atx_h2_marker: () => token(prec(BLOCK, /[ ]{0,3}##[ \t]+/)),
    atx_h3_marker: () => token(prec(BLOCK, /[ ]{0,3}###[ \t]+/)),
    atx_h4_marker: () => token(prec(BLOCK, /[ ]{0,3}####[ \t]+/)),
    atx_h5_marker: () => token(prec(BLOCK, /[ ]{0,3}#####[ \t]+/)),
    atx_h6_marker: () => token(prec(BLOCK, /[ ]{0,3}######[ \t]+/)),

    block_quote: ($) => line($.block_quote_marker, $),
    block_quote_marker: () => token(prec(BLOCK, /[ \t]*>[ \t]?/)),

    list_item: ($) =>
      prec.right(
        seq(
          choice($.list_marker, $.ordered_list_marker),
          optional(choice($.task_checked, $.task_unchecked)),
          repeat($._inline),
        ),
      ),
    list_marker: () => token(prec(BLOCK, /[ \t]*[-*+][ \t]+/)),
    ordered_list_marker: () => token(prec(BLOCK, /[ \t]*[0-9]+[.)][ \t]+/)),
    task_checked: () => token(prec(STRONG, /\[[xX]\][ \t]?/)),
    task_unchecked: () => token(prec(STRONG, /\[[ ?!\-]\][ \t]?/)),

    // `---`, `***`, `___` on a line of their own.
    thematic_break: () => token(prec(BLOCK, /([-*_][ \t]*){3,}\r?\n/)),

    // `--- My section title ---`
    section_rule: () => token(prec(BLOCK, /---[ \t][^\r\n]*[ \t]---[ \t]*/)),

    // `//**: a comment that isn't rendered`
    comment: () => token(prec(STRONG, /\/\/\*\*:[^\r\n]*/)),

    // `Docs?`, `Docs??`, `Card??` alone on a line.
    docs_command: () => token(prec(STRONG, /[A-Z][A-Za-z0-9]*\?\??[ \t]*\r?\n/)),

    footnote_definition: ($) => line($.footnote_label, $),
    footnote_label: () => token(prec(STRONG, /\[\^[0-9]+\]:[ \t]?/)),

    table_row: ($) => prec.right(seq("|", repeat(choice($._inline, "|")))),
    table_delimiter_row: () => token(prec(STRONG, /\|([ \t]*:?-+:?[ \t]*\|)+[ \t]*/)),

    fenced_code_block: ($) =>
      choice(
        seq(
          alias("```", $.fence_delimiter),
          optional($._fence_info),
          $._newline,
          optional(alias(/([^`]|`[^`]|``[^`])+/, $.code_content)),
          alias("```", $.fence_delimiter),
        ),
        seq(
          alias("````", $.fence_delimiter),
          optional($._fence_info),
          $._newline,
          optional(alias(/([^`]|`[^`]|``[^`]|```[^`])+/, $.code_content)),
          alias("````", $.fence_delimiter),
        ),
      ),
    _fence_info: ($) =>
      choice(
        seq($.code_language, optional($.code_meta), optional($._space)),
        seq($.code_meta, optional($._space)),
        $._space,
      ),
    code_language: () => token.immediate(/[^\s`]+/),
    // ```python -- title="example.py"
    code_meta: () => token(prec(STRONG, /[ \t]+--[^\r\n]*/)),
    _space: () => token(prec(BLOCK, /[ \t]+/)),

    math_block: ($) =>
      seq(
        alias(token(prec(STRONG, "$$")), $.math_delimiter),
        // `$$ {#my-equation}`
        optional(alias(token(prec(STRONG, /[ \t]*\{#[A-Za-z0-9_\-]+\}/)), $.id_attribute)),
        optional(alias(/([^$]|\$[^$])+/, $.math_content)),
        alias("$$", $.math_delimiter),
      ),

    // ------------------------------------------------------------------------------------------
    // Inline content
    // ------------------------------------------------------------------------------------------

    _inline: ($) =>
      choice(
        $._text,
        $.escape,
        $.strong_emphasis_italic,
        $.strong_emphasis,
        $.emphasis,
        $.strikethrough,
        $.code_span,
        $.inline_math,
        $.display_math,
        $.link,
        $.link_text,
        $.footnote_reference,
        $.citation,
        $.tag,
        $.emoji,
        $.id_attribute,
        $.logic_component,
        $.component,
        $._special,
      ),

    _text: () => /[^\r\n*_`$\[\]<>:~\\{}|]+/,
    // Characters that start a construct but don't form one here.
    _special: () => token(prec(-1, /[*_`$\[\]<>:~\\{}|]/)),

    escape: () => /\\[^\r\n]/,

    strong_emphasis_italic: () => token(choice(/\*\*\*[^*\r\n]+\*\*\*/, /___[^_\r\n]+___/)),
    strong_emphasis: () => token(choice(/\*\*[^*\r\n]+\*\*/, /__[^_\r\n]+__/)),
    emphasis: () => token(choice(/\*[^*\r\n]+\*/, /_[^_\r\n]+_/)),
    strikethrough: () => /~~[^~\r\n]+~~/,

    // `code`, `code{:python}`
    code_span: ($) =>
      seq(
        alias("`", $.code_span_delimiter),
        optional($.code_span_content),
        optional($.code_span_language),
        alias("`", $.code_span_delimiter),
      ),
    code_span_language: () => /\{:[A-Za-z0-9_+#.\-]+\}/,

    inline_math: () => /\$[^$\r\n]+\$/,
    display_math: () => /\$\$[^$]+\$\$/,

    // [text](https://…), [text](note:noteId), [text](id:domId)
    link: ($) =>
      seq(
        $.link_text,
        choice($.link_destination, $.note_destination, $.id_destination),
      ),
    link_text: () => /\[[^\]\r\n]*\]/,
    link_destination: () => token.immediate(prec(BLOCK, /\([^)\r\n]*\)/)),
    note_destination: () => token.immediate(prec(STRONG, /\(note:[^)\r\n]*\)/)),
    id_destination: () => token.immediate(prec(STRONG, /\(id:[^)\r\n]*\)/)),

    footnote_reference: () => token(prec(1, /\[\^[0-9]+\]/)),
    citation: () => token(prec(1, /\[\[cite:[^\]\r\n]+\]\]/)),
    tag: () => token(prec(1, /\[\[#[^\]\r\n]+\]\]/)),
    emoji: () => /:[A-Za-z0-9_+\-]+:/,
    // `{#my-id}` after headings and in `$$ {#my-equation}`.
    id_attribute: () => token(prec(STRONG, /\{#[A-Za-z0-9_\-]+\}/)),

    // ------------------------------------------------------------------------------------------
    // Components (JSX-like)
    // ------------------------------------------------------------------------------------------

    component: ($) =>
      choice(
        seq($.start_tag, repeat($._component_content), $.end_tag),
        $.self_closing_tag,
      ),

    // `<Logic>` holds Rhai, not Conundrum: its content is one raw `logic_content` node (injected
    // as `rhai`), so `a * b * c` isn't emphasis and `#{…}` isn't anything. Its tags look like any
    // other component's, but their own node names: aliasing them to `tag_name`/`start_tag` gave
    // those names a second symbol, and queries for `(tag_name)` stopped matching other components.
    logic_component: ($) =>
      choice(
        seq(
          alias($._logic_start_tag, $.logic_start_tag),
          optional($.logic_content),
          $.end_tag,
        ),
        alias(
          seq($._logic_tag_body, alias("/>", $.logic_tag_close)),
          $.logic_self_closing_tag,
        ),
      ),
    _logic_start_tag: ($) => seq($._logic_tag_body, ">"),
    _logic_tag_body: ($) => seq(alias($._logic_tag_name, $.logic_tag_name), repeat($._tag_item)),
    // Beats `tag_name`, which matches `<Logic` too.
    _logic_tag_name: () => token(prec(2, "<Logic")),

    _component_content: ($) => choice($._inline, $._newline, seq($._bol, $._block)),

    // Shared prefix, so the parser only has to choose between the two at `>` / `/>`.
    _tag_body: ($) => seq($.tag_name, repeat($._tag_item)),
    start_tag: ($) => seq($._tag_body, ">"),
    self_closing_tag: ($) => seq($._tag_body, "/>"),
    end_tag: () => token(prec(1, /<\/[A-Z][A-Za-z0-9]*[ \t]*>/)),

    // `<Card` (components start with an uppercase letter; `<br />` and friends stay text)
    tag_name: () => token(prec(1, /<[A-Z][A-Za-z0-9]*/)),

    _tag_item: ($) => choice($._tag_space, $.property),
    _tag_space: () => /[ \t\r\n]+/,

    property: ($) =>
      seq($.property_name, optional(seq("=", choice($.string, $.expression)))),
    property_name: () => /[A-Za-z_][A-Za-z0-9_:.\-]*/,
    string: () => choice(/"[^"]*"/, /'[^']*'/),
    // `{2}`, `{{ a: 1 }}`, `{(x) => sin(x) / x}`
    expression: ($) =>
      seq("{", optional(choice($.lambda, repeat1(choice($._expression_text, $.expression)))), "}"),
    _expression_text: () => /[^{}]+/,

    // Arrow functions in properties: `{(x) => sin(x) / x}`, `{(x, y) => { let r = x * y; r }}`.
    // The body is Rhai (injected), as in the Conundrum parser's `logic_lambda`.
    lambda: ($) => seq($.lambda_params, optional($.lambda_body)),
    // One token through the `=>`, so it beats `_expression_text` (which would match it too);
    // `{(1 + 2) * 3}` has no `=>` after the `)` and stays plain expression text.
    lambda_params: () =>
      token(prec(STRONG, /[ \t\r\n]*\([ \t\r\n]*([A-Za-z_][A-Za-z0-9_]*[ \t\r\n]*(,[ \t\r\n]*[A-Za-z_][A-Za-z0-9_]*[ \t\r\n]*)*)?\)[ \t\r\n]*=>/)),
    lambda_body: ($) => repeat1(choice($._expression_text, $.expression)),
  },
});
