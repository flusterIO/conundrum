use askama::Template;

/// Template (HTML). Askama escapes every value, so the CSV is safe inside the attribute;
/// the web component reads it back unescaped.
///
/// ```askama
/// {% if let Some(e) = error %}
/// <div class="my-6 rounded-md border border-destructive/40 px-3 py-2 text-sm text-destructive">{{ e }}</div>
/// {% else %}
/// <cdrm-table class="block my-6"{% if let Some(s) = src %} src="{{ s }}"{% else %} csv="{{ csv }}"{% endif %}{% if let Some(r) = rows %} rows="{{ r }}"{% endif %}{% if let Some(c) = caption %} caption="{{ c }}"{% endif %}{% if let Some(d) = delimiter %} delimiter="{{ d }}"{% endif %}{% if no_header %} no-header{% endif %}{% if no_filter %} no-filter{% endif %}{% if let Some(c) = columns %} columns="{{ c }}"{% endif %}{% if let Some(h) = hide %} hide="{{ h }}"{% endif %}></cdrm-table>
/// {% endif %}
/// ```
#[derive(Template)]
#[template(ext = "html", in_doc = true)]
pub struct TableHtmlTemplate {
    pub csv: String,
    pub caption: Option<String>,
    pub delimiter: Option<String>,
    pub no_header: bool,
    pub no_filter: bool,
    /// Column names, as a JSON list.
    pub columns: Option<String>,
    /// Column names, as a JSON list.
    pub hide: Option<String>,
    pub rows: Option<usize>,
    pub src: Option<String>,
    pub error: Option<String>,
}
