// What a note's Typst source calls. `output/typst/typst_target.rs` writes the calls, and
// `output/typst/render_pdf.rs` provides context.json and the files.
//
// The result should pass for any other academic paper: black serif text, and nothing that looks
// like the web page.
#import "mitex/lib.typ": mitex, mi

#let _context = json("context.json")
#let _settings = _context.settings
#let _rule = 0.5pt + luma(120)

#let _id(id) = label("cdrm-id-" + id)
// Somewhere to link to that shows nothing.
#let _anchor(id) = if id != none [#metadata(none)#_id(id)]

// Links to an element of the note, or shows plain text when there's no such element: Typst stops
// at a link to a missing label.
#let cdrm-jump(id, body) = context {
  let found = query(_id(id))
  if found.len() > 0 { link(found.first().location(), body) } else { body }
}

#let cdrm-placeholder(body) = block(
  width: 100%, stroke: _rule, inset: 1em, breakable: false, align(center, text(size: 0.9em, emph(body))),
)

// MARK: Document

#let _footnotes = state("cdrm-footnotes", (:))
#let _seen-footnotes = state("cdrm-seen-footnotes", ())

#let cdrm-paper(title: none, footnotes: (:), body) = {
  set document(title: title)
  if _settings.author != "" { set document(author: _settings.author) }
  set page(paper: _settings.paper, margin: 1in, numbering: "1")
  set text(font: "New Computer Modern", size: float(_settings.font_size) * 1pt, lang: "en")
  set par(justify: true, leading: 0.6em, spacing: 1em)
  set heading(numbering: "1.1")
  show heading: set block(above: 1.4em, below: 0.9em)
  show figure: set block(above: 1.4em, below: 1.4em)
  show math.equation.where(block: true): set block(above: 1em, below: 1em)
  show raw: set text(font: "DejaVu Sans Mono", size: 0.9em)
  set raw(theme: none)
  set table(stroke: none, inset: (x: 0.8em, y: 0.4em))
  set list(indent: 0.8em)
  set enum(indent: 0.8em)

  _footnotes.update(footnotes)
  if title != none {
    align(center, {
      block(below: 1.1em, text(size: 1.55em, title))
      if _settings.title_block {
        for line in (_settings.author, _settings.date).filter(l => l != "") { block(below: 0.75em, line) }
      }
    })
    v(1.2em)
  }
  if _settings.contents { outline() }
  body
  if _context.bibliography != none {
    bibliography(_context.bibliography, title: "References", style: _context.style)
  }
}

#let cdrm-heading(level, id, subtitle: none, body) = {
  [#heading(level: level, body)#_id(id)]
  if subtitle != none { block(above: 0.6em, emph(subtitle)) }
}

#let cdrm-contents() = outline()

#let cdrm-footnote(n) = {
  let mark = label("cdrm-footnote-" + n)
  context {
    let notes = _footnotes.get()
    if n in _seen-footnotes.get() { footnote(mark) } else if n in notes {
      [#footnote(notes.at(n))#mark]
    } else { super[?] }
  }
  _seen-footnotes.update(seen => if n in seen { seen } else { seen + (n,) })
}

// MARK: Math and references

#let cdrm-math(latex, block: false, number: none, id: none) = {
  let numbered = if number == none { none } else { (..n) => "(" + str(number) + ")" }
  if latex in _context.broken_math {
    let svg = _context.broken_math.at(latex)
    let drawn = if svg == none { raw(latex) } else {
      image(bytes(svg), format: "svg", alt: latex)
    }
    if block { math.equation(block: true, numbering: numbered, alt: latex, box(drawn)) } else {
      box(baseline: 20%, drawn)
    }
  } else if block { mitex(latex, block: true, numbering: numbered) } else { mi(latex) }
  _anchor(id)
}

#let cdrm-cite(key) = if key in _context.citations { cite(label(key)) } else {
  strong("[" + key + "?]")
}

// MARK: Blocks

#let cdrm-figure(body, number: none, id: none, caption: none, title: none) = {
  let words = {
    if number != none { "Figure " + str(number) + if caption != none { ": " } }
    caption
  }
  let content = {
    if title != none { strong(title); parbreak() }
    body
  }
  figure(content, caption: if number == none and caption == none { none } else { words },
    kind: "cdrm-figure", supplement: none, numbering: none)
  _anchor(id)
}

// Several pictures in one figure, each with its own caption or none. It may continue on the next page,
// but a picture stays with its caption.
#let cdrm-pictures(pictures, number: none, id: none, caption: none) = {
  show figure: set block(breakable: true)
  let body = pictures.map(((picture, words)) => block(breakable: false, {
    picture
    if words != none { block(above: 0.6em, words) }
  })).join()
  cdrm-figure(body, number: number, id: id, caption: caption)
}

#let cdrm-table(align: auto, header: (), caption: none, rows) = {
  let columns = calc.max(header.len(), ..rows.map(r => r.len()))
  let cells = rows.map(r => r + ([],) * (columns - r.len())).flatten()
  show figure: set block(breakable: true)
  figure(
    table(
      columns: columns,
      align: align,
      table.hline(stroke: 0.8pt),
      ..if header.len() > 0 { (table.header(..header.map(strong)), table.hline(stroke: 0.5pt)) },
      ..cells,
      table.hline(stroke: 0.8pt),
    ),
    caption: caption, kind: "cdrm-table", supplement: none, numbering: none,
  )
}

#let cdrm-code(code, lang: none, title: none) = block(width: 100%, stroke: _rule, inset: 0.8em, {
  if title != none { block(below: 0.8em, strong(title)) }
  raw(code, block: true, lang: lang)
})

#let cdrm-tasks(..items) = {
  let mark(status) = box(width: 0.75em, height: 0.75em, stroke: 0.5pt, baseline: 0.05em,
    if status == "done" {
      place(curve(stroke: 0.9pt, curve.move((15%, 50%)), curve.line((42%, 80%)), curve.line((88%, 18%))))
    } else if status != "todo" { align(center + horizon, text(size: 0.7em, status)) })
  grid(columns: (auto, 1fr), column-gutter: 0.6em, row-gutter: 0.7em, inset: (left: 0em),
    ..items.pos().map(((status, body)) => (mark(status), body)).flatten())
}

// An admonition or hint, like a theorem: a bold label that runs into the text.
#let cdrm-remark(label, body) = pad(x: 1.5em, block(above: 1em, below: 1em, {
  strong({ label; "." })
  h(0.5em)
  body
}))

// A card or tab: a bold label that runs into its content.
#let cdrm-run-in(label, body, subtitle: none) = block(above: 1em, below: 1em, {
  strong({ label; "." })
  h(0.5em)
  if subtitle != none { emph(subtitle); h(0.5em) }
  body
})

#let cdrm-quote(body, source: none) = quote(block: true, attribution: source, body)

#let cdrm-rule(label: none) = block(above: 1.2em, below: 1.2em, width: 100%, if label == none {
  line(length: 100%, stroke: _rule)
} else {
  grid(columns: (1fr, auto, 1fr), align: horizon, column-gutter: 0.8em,
    line(length: 100%, stroke: _rule), label, line(length: 100%, stroke: _rule))
})

// Columns, or one below the other when they'd be too narrow to read.
#let cdrm-grid(columns, ..cells) = layout(size => {
  let fitting = calc.max(1, calc.min(columns, calc.floor(size.width / 5cm)))
  grid(columns: (1fr,) * fitting, column-gutter: 1.2em, row-gutter: 1em, ..cells)
})

// MARK: Charts

#let _dashes = ("solid", "dashed", "dotted", "dash-dotted", "densely-dashed", "loosely-dashed")
#let _line-stroke(i) = (paint: luma(calc.rem(calc.quo(i, 6), 2) * 110), thickness: 1pt, dash: _dashes.at(calc.rem(i, 6)))
#let _grays = (90, 190, 40, 225, 140, 65, 165).map(luma)
#let _gray(i) = _grays.at(calc.rem(i, _grays.len()))

#let _marker(i) = {
  let (size, line) = (4.5pt, 0.7pt)
  (
    circle(radius: size / 2, fill: black, stroke: line),
    rect(width: size, height: size, fill: white, stroke: line),
    polygon.regular(size: size * 1.25, vertices: 3, fill: black, stroke: line),
    circle(radius: size / 2, fill: white, stroke: line),
    rect(width: size, height: size, fill: black, stroke: line),
    polygon.regular(size: size * 1.25, vertices: 3, fill: white, stroke: line),
  ).at(calc.rem(i, 6))
}

// `shapes` and ticks are placed by `output/typst/chart.rs`, as fractions of the plot from its
// bottom left corner.
#let cdrm-chart(width: 11cm, height: 7cm, x-ticks: (), y-ticks: (), x-label: none, y-label: none,
  grid-lines: true, legend: (), shapes) = context {
  set text(size: 0.85em)
  set par(justify: false)
  let at((x, y)) = (x * width, (1 - y) * height)
  let path(points, closed: false, ..style) = curve(
    ..style, curve.move(at(points.first())), ..points.slice(1).map(p => curve.line(at(p))),
    ..if closed { (curve.close(),) })
  let centered(x, y, body) = {
    let size = measure(body)
    place(dx: x - size.width / 2, dy: y - size.height / 2, body)
  }
  let faint = 0.4pt + luma(215)
  let axis = 0.6pt + black

  let plot = box(width: width, height: height, clip: true, {
    if grid-lines {
      for (x, _) in x-ticks { place(line(start: (x * width, 0pt), end: (x * width, height), stroke: faint)) }
      for (y, _) in y-ticks { place(line(start: (0pt, (1 - y) * height), end: (width, (1 - y) * height), stroke: faint)) }
    }
    for (kind, i, points) in shapes {
      if kind == "line" { place(path(points, stroke: _line-stroke(i))) }
      if kind == "area" { place(path(points, closed: true, fill: luma(calc.max(150, 225 - i * 25)).transparentize(40%))) }
      if kind == "points" { for p in points { let (x, y) = at(p); centered(x, y, _marker(i)) } }
      if kind == "arrow" {
        let (a, b) = points.map(at)
        let (dx, dy) = ((b.at(0) - a.at(0)).pt(), (b.at(1) - a.at(1)).pt())
        let long = calc.sqrt(dx * dx + dy * dy)
        if long > 0 {
          let (dx, dy) = (dx / long, dy / long)
          let head = calc.min(4.5, long * 0.6)
          let (x, y) = (b.at(0) - dx * head * 1pt, b.at(1) - dy * head * 1pt)
          let side = head * 0.38 * 1pt
          place(line(start: a, end: (x, y), stroke: 0.6pt))
          place(polygon(fill: black, b, (x - dy * side, y + dx * side), (x + dy * side, y - dx * side)))
        }
      }
      if kind == "error" {
        let (a, b) = points.map(at)
        let cap = if a.at(0) == b.at(0) { (2.5pt, 0pt) } else { (0pt, 2.5pt) }
        place(line(start: a, end: b, stroke: 0.6pt))
        for (x, y) in (a, b) {
          place(line(start: (x - cap.at(0), y - cap.at(1)), end: (x + cap.at(0), y + cap.at(1)), stroke: 0.6pt))
        }
      }
      if kind == "bar" {
        let ((x0, y0), (x1, y1)) = points.map(at)
        place(dx: calc.min(x0, x1), dy: calc.min(y0, y1),
          rect(width: calc.abs((x1 - x0) / 1pt) * 1pt, height: calc.abs((y1 - y0) / 1pt) * 1pt,
            fill: _gray(i), stroke: 0.5pt))
      }
    }
  })

  // Labels that would run into each other are turned.
  let widest = calc.max(0pt, ..x-ticks.map(t => measure(t.at(1)).width))
  let turned = x-ticks.len() > 1 and widest * 1.15 > width / x-ticks.len()
  let x-labels = x-ticks.map(((x, label)) => (x, if turned { rotate(-45deg, reflow: true, label) } else { label }))
  let below = calc.max(0pt, ..x-labels.map(l => measure(l.at(1)).height)) + 7pt
  let left = calc.max(0pt, ..y-ticks.map(t => measure(t.at(1)).width)) + 7pt
  let turned-label = if y-label != none { rotate(-90deg, reflow: true, y-label) }
  let gutter = if y-label != none { measure(turned-label).width + 6pt } else { 0pt }

  let framed = box(width: gutter + left + width + 0.6cm, height: height + below + 4pt, {
    place(dx: gutter + left, dy: 4pt, {
      place(plot)
      place(line(start: (0pt, height), end: (width, height), stroke: axis))
      place(line(start: (0pt, 0pt), end: (0pt, height), stroke: axis))
      for (x, label) in x-labels {
        let size = measure(label)
        place(line(start: (x * width, height), end: (x * width, height + 3pt), stroke: axis))
        place(dx: x * width - if turned { size.width } else { size.width / 2 }, dy: height + 6pt, label)
      }
      for (y, label) in y-ticks {
        let size = measure(label)
        place(line(start: (-3pt, (1 - y) * height), end: (0pt, (1 - y) * height), stroke: axis))
        place(dx: -6pt - size.width, dy: (1 - y) * height - size.height / 2, label)
      }
    })
    if y-label != none { place(dy: 4pt + (height - measure(turned-label).height) / 2, turned-label) }
  })

  let sample(kind, i) = box(width: 1.6em, height: 0.6em, align(center + horizon, {
    if kind == "line" { line(length: 1.6em, stroke: _line-stroke(i)) }
    if kind == "points" { _marker(i) }
    if kind == "bar" { rect(width: 1em, height: 0.6em, fill: _gray(i), stroke: 0.5pt) }
  }))
  stack(dir: ttb, spacing: 0.7em, framed,
    ..if x-label != none { (pad(left: gutter + left, box(width: width, align(center, x-label))),) },
    ..if legend.len() > 0 {
      (pad(left: gutter + left, box(width: width, align(center,
        legend.map(((kind, i, name)) => box({ sample(kind, i); h(0.4em); name })).join(h(1.4em))))),)
    })
}

// Slices are (start, end, label), in turns clockwise from the top.
#let cdrm-pie(hole: 0, note: none, slices) = context {
  set text(size: 0.85em)
  set par(justify: false)
  let radius = 2.4cm
  let point(turn, r) = (r * calc.sin(turn * 360deg), -r * calc.cos(turn * 360deg))
  let arc(from, to, r) = {
    let steps = calc.max(2, calc.ceil(calc.abs(to - from) * 180))
    range(steps + 1).map(s => point(from + (to - from) * s / steps, r))
  }
  let labels = slices.filter(s => s.at(2) != none).map(((from, to, label)) => {
    let (x, y) = point((from + to) / 2, radius + 0.25cm)
    (x, y, box(width: calc.min(measure(label).width, 4cm), align(if x < 0pt { right } else { left }, label)))
  })
  let side = calc.max(0cm, ..labels.map(l => measure(l.at(2)).width)) + radius + 0.4cm
  let center-y = radius + 0.6cm
  align(center, {
    box(width: side * 2, height: center-y * 2, place(dx: side, dy: center-y, {
      for (i, (from, to, _)) in slices.enumerate() {
        let outline = arc(from, to, radius) + if hole > 0 { arc(to, from, radius * hole) } else { ((0pt, 0pt),) }
        place(curve(fill: _gray(i), stroke: 0.7pt + white,
          curve.move(outline.first()), ..outline.slice(1).map(p => curve.line(p)), curve.close()))
      }
      for (x, y, label) in labels {
        let size = measure(label)
        place(dx: if x < 0pt { x - size.width } else { x }, dy: y - size.height / 2, label)
      }
    }))
    if note != none { block(width: 80%, note) }
  })
}

// MARK: Media

#let cdrm-image(kind, reference, alt: none, name: none) = {
  let key = kind + ":" + reference
  if key in _context.files {
    image(read("files/" + _context.files.at(key), encoding: none), alt: alt)
  } else { cdrm-placeholder(name) }
}

#let cdrm-media(kind, title, url: none) = block(above: 1em, below: 1em, {
  strong(kind + ".")
  h(0.5em)
  if url == none { title } else { link(url, title) }
})

#let cdrm-emoji(svg, name) = box(height: 1em, baseline: 0.15em, image(bytes(svg), format: "svg", alt: name))

#let cdrm-color(hex, body) = {
  if hex != none { box(width: 0.8em, height: 0.8em, baseline: 0.05em, fill: rgb(hex), stroke: 0.4pt); h(0.3em) }
  body
}

#let cdrm-highlight(body) = highlight(fill: luma(225), body)
