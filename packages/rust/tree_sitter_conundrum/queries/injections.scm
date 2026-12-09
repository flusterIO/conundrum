; Fenced code: ```python
(fenced_code_block
  (code_language) @injection.language
  (code_content) @injection.content)

; Math
((math_content) @injection.content
  (#set! injection.language "latex"))

((inline_math) @injection.content
  (#set! injection.language "latex"))

((display_math) @injection.content
  (#set! injection.language "latex"))

; YAML front matter
((front_matter) @injection.content
  (#set! injection.language "yaml"))

; Logic blocks hold Rhai
((logic_content) @injection.content
  (#set! injection.language "rhai"))

; Every bracketed property value is Rhai: `large={2}`, `data={[1, 2, 3]}`, `opts={#{ a: 1 }}`.
; Nested `{ … }` are child `expression` nodes, so include them. Arrow functions are the
; exception: `(x) =>` isn't Rhai, so only their body is (next pattern).
((property
  (expression) @injection.content)
  (#not-match? @injection.content "^\\{[[:space:]]*\\([^()]*\\)[[:space:]]*=>")
  (#set! injection.language "rhai")
  (#set! injection.include-children))

; Arrow-function bodies: `y={(x) => sin(x) / x}`, `z={(x, y) => { let r = x * y; r }}`.
((lambda_body) @injection.content
  (#set! injection.language "rhai")
  (#set! injection.include-children))
