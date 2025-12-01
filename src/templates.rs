use std::str::FromStr;
use templito::TreeTemplate;

pub const WRAP_SVG_PAGE: &'static str = r##"
{{- let u=first $1.units "mm" ; w=first $1.page_width 210 ; h = first $1.page_height 297 -}}
<svg version="1.1" 
    width="{{$w}}{{$u}}" 
    height="{{$h}}{{$u}}" 
    viewBox="0 0 {{$w}} {{$h}}" 
    xmlns="http://www.w3.org/2000/svg"
>
{{first $1.extra ""}}
{{.cards}}
</svg>
"##;

pub const WRAP_SVG_CARD: &'static str = r##"{{let u = first .units "mm"}}
<g transform="translate({{.current_x}} {{.current_y}})">
{{.current_card}}
</g>"##;

pub const WRAP_PS_FILE: &'static str = r##"%!PS-Adobe-2.0

%%Pages: {{.num_pages}} 

{{first $1.file_extra ""}}

{{.content}}
"##;

pub const WRAP_PS_PAGE: &'static str = r##"
%%Page: {{.page_num}} {{.page_num}}

{{first $1.extra ""}}

{{.cards}}

showpage
"##;

pub const WRAP_PS_CARD: &'static str = r##"
gsave

{{.current_x}} {{.current_y}} translate 

{{.current_card}}

grestore

"##;

pub const WRAP_DEFAULT_FILE: &'static str = r##"
{{first $1.file_extra ""}}
{{.content}}
"##;

pub const WRAP_DEFAULT_PAGE: &'static str = r##"
{{first $1.extra ""}}
{{.cards}}
"##;

pub const WRAP_DEFAULT_CARD: &'static str = r##"
{{.current_x}} {{.current_y}} translate 
"##;

pub fn select(wrap_type: &str, format: &str) -> &'static str {
    match (wrap_type, format) {
        ("card", "ps") => WRAP_PS_CARD,
        ("card", "svg") => WRAP_SVG_CARD,
        ("card", _) => WRAP_DEFAULT_CARD,

        ("page", "ps") => WRAP_PS_PAGE,
        ("page", "svg") => WRAP_SVG_PAGE,
        ("page", _) => WRAP_DEFAULT_PAGE,

        ("file", "ps") => WRAP_PS_FILE,
        ("file", _) => WRAP_DEFAULT_FILE,
        _ => "",
    }
}

pub fn select_template(wrap_type: &str, format: &str) -> TreeTemplate {
    let s = select(wrap_type, format);
    TreeTemplate::from_str(s).expect(&format!(
        "Builtin template should pass: {} - {}",
        wrap_type, format
    ))
}
