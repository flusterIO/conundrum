; Rhai, for Conundrum's <Logic> blocks. Adapted from tree-sitter-rhai's queries
; (github.com/elkowar/tree-sitter-rhai, MIT) to Helix's capture names.
;
; Helix (tree-house) uses the LAST pattern that matches a node, so the general fallbacks
; (`(ident) @variable`, `(binop) @operator`) come first and the specific patterns after them.

(ident) @variable
(binop) @operator

; Comments
[(comment_line_doc) (comment_block_doc)] @comment.block.documentation
[(comment_line) (comment_block)] @comment

; Literals
(lit_bool) @constant.builtin.boolean
(lit_str) @string
(lit_char) @constant.character
(lit_int) @constant.numeric.integer
(lit_float) @constant.numeric.float
(LitUnit) @constant.builtin

(str_template_expr ["${" "}"] @punctuation.special)

; Functions: `name(…)` and `module::name(…)` (both parse as a `Path`), `fn name(…)`.
; There's no `ExprIdent` in this grammar: a pattern naming it makes the whole query fail to compile.
(ExprCall fn_name: (Expr (ExprPath (Path (ident) @function .))))
(ExprFn fn_name: (FnDeclName (ident) @function))
(Param (ident) @variable.parameter)

; Object map keys: `#{ x: 1 }`
(ObjectField key: (ident) @variable.other.member)

((ident) @variable.builtin
  (#eq? @variable.builtin "this"))

; Keywords
["if" "else" "switch"] @keyword.control.conditional
["for" "while" "loop" "do" "until"] @keyword.control.repeat
(ExprContinue) @keyword.control.repeat
["return" "break"] @keyword.control.return
["try" "catch" "throw"] @keyword.control.exception
["import" "export" "as"] @keyword.control.import
"fn" @keyword.function
["let" "const"] @keyword.storage
"private" @keyword.storage.modifier
"in" @keyword.operator

((binop) @keyword.operator
  (#eq? @keyword.operator "in"))

; Punctuation
(SwitchArm (Expr) "=>" @punctuation.delimiter (Expr))
";" @punctuation.delimiter
"," @punctuation.delimiter
["(" ")" "{" "}" "[" "]" "#{"] @punctuation.bracket
