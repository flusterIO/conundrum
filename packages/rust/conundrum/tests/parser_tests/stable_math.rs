/// KaTeX writes the attributes of `<math>`, and the declarations in a `style`, in a different order
/// from one run to the next. This puts them in one order, for snapshots.
pub fn stable_math(html: &str) -> String {
    let html = html.replace("<math display=\"block\" xmlns=\"http://www.w3.org/1998/Math/MathML\">",
                            "<math xmlns=\"http://www.w3.org/1998/Math/MathML\" display=\"block\">");
    let mut parts = html.split("style=\"");
    let mut stable = parts.next().unwrap_or_default().to_string();
    for part in parts {
        let (style, rest) = part.split_once('"').expect("The style ends");
        let mut declarations: Vec<&str> = style.split_inclusive(';').collect();
        declarations.sort_unstable();
        stable += &format!("style=\"{}\"{}", declarations.concat(), rest);
    }
    stable
}
