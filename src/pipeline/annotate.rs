use ego_tree::NodeId;
use rustc_hash::FxHashMap;
use scraper::{ElementRef, Html, Selector};

use crate::options::ConversionOptions;

#[derive(Debug, Default, Clone)]
pub struct NodeAnnotation {
    pub list_marker: Option<String>,

    pub excluded: bool,

    pub forced_include: bool,

    pub keeps_inside: bool,
}

pub type Annotations = FxHashMap<NodeId, NodeAnnotation>;

const NON_CONTENT: [&str; 11] = [
    "head", "script", "style", "noscript", "template", "nav", "svg", "iframe", "object", "canvas",
    "select",
];

pub struct ElementFilter {
    pub exclude: Vec<Selector>,
    pub include: Vec<Selector>,
}

impl ElementFilter {
    pub fn new(options: &ConversionOptions) -> Result<Self, String> {
        let exclude = options
            .exclude_selectors
            .iter()
            .map(|s| compile_selector("exclude", s))
            .collect::<Result<_, _>>()?;
        let include = options
            .include_selectors
            .iter()
            .map(|s| compile_selector("include", s))
            .collect::<Result<_, _>>()?;

        Ok(Self { exclude, include })
    }

    pub fn excludes(&self, element: &ElementRef) -> bool {
        NON_CONTENT.contains(&element.value().name())
            || self.exclude.iter().any(|sel| sel.matches(element))
    }

    pub fn includes(&self, element: &ElementRef) -> bool {
        self.include.iter().any(|sel| sel.matches(element))
    }
}

fn compile_selector(kind: &str, selector: &str) -> Result<Selector, String> {
    Selector::parse(selector).map_err(|error| {
        // scraper reports pseudo-classes it cannot evaluate as an "unexpected error"; name the cause instead.
        if format!("{error:?}").contains("UnsupportedPseudoClassOrElement") {
            format!(
                "unsupported {kind} selector {selector:?}: pseudo-classes and pseudo-elements that \
                 depend on a live page (such as :hover, :focus, :visited or ::before) cannot match \
                 static HTML; use tag, class, id, attribute and structural selectors"
            )
        } else {
            format!("invalid {kind} selector {selector:?}: {error}")
        }
    })
}

struct OpenList {
    ordered: bool,
    next: usize,
}

pub const MAX_RENDER_DEPTH: usize = 256;

pub fn annotate_tree(
    dom: &Html,
    filter: &ElementFilter,
    options: &ConversionOptions,
) -> Annotations {
    let mut annotations = FxHashMap::default();
    let mut open_lists: Vec<OpenList> = Vec::with_capacity(8);
    let mut exclusion_root_depth: Option<usize> = None;
    let mut depth: usize = 0;

    let root = dom.root_element();

    fn visit(
        node: ego_tree::NodeRef<scraper::Node>,
        annotations: &mut Annotations,
        open_lists: &mut Vec<OpenList>,
        exclusion_root_depth: &mut Option<usize>,
        depth: &mut usize,
        filter: &ElementFilter,
        options: &ConversionOptions,
    ) -> bool {
        *depth += 1;
        let mut kept = false;
        let mut dropped = false;

        if let Some(element) = ElementRef::wrap(node) {
            let tag = element.value().name();

            if tag == "ul" || tag == "ol" {
                let start = element
                    .value()
                    .attr("start")
                    .and_then(|s| s.trim().parse::<usize>().ok())
                    .filter(|n| tag == "ol" && *n <= 999_999_999)
                    .unwrap_or(1);

                open_lists.push(OpenList {
                    ordered: tag == "ol",
                    next: start,
                });
            }

            if tag == "li"
                && let Some(ctx) = open_lists.last_mut()
            {
                let marker = if ctx.ordered {
                    format!("{}. ", ctx.next)
                } else {
                    format!("{} ", options.bullet_marker)
                };
                ctx.next += 1;

                let note = annotations.entry(node.id()).or_default();
                note.list_marker = Some(marker);
            }

            let forced_include = filter.includes(&element);

            let excludes = filter.excludes(&element);

            let inside_excluded = exclusion_root_depth.is_some();
            let excluded = if forced_include {
                false
            } else if excludes {
                if exclusion_root_depth.is_none() {
                    *exclusion_root_depth = Some(*depth);
                }
                true
            } else {
                inside_excluded
            };

            if excluded || forced_include {
                let note = annotations.entry(node.id()).or_default();
                note.excluded = excluded;
                note.forced_include = forced_include;
            }
            kept = forced_include;
            dropped = excluded;
        }

        let suspended = if kept {
            exclusion_root_depth.take()
        } else {
            None
        };
        let mut includes_inside = false;
        if *depth < MAX_RENDER_DEPTH {
            for child in node.children() {
                includes_inside |= visit(
                    child,
                    annotations,
                    open_lists,
                    exclusion_root_depth,
                    depth,
                    filter,
                    options,
                );
            }
        }
        if kept {
            *exclusion_root_depth = suspended;
        }
        if dropped && includes_inside {
            annotations.entry(node.id()).or_default().keeps_inside = true;
        }

        if let Some(element) = ElementRef::wrap(node) {
            let tag = element.value().name();
            if tag == "ul" || tag == "ol" {
                open_lists.pop();
            }
        }

        if *exclusion_root_depth == Some(*depth) {
            *exclusion_root_depth = None;
        }
        *depth -= 1;
        kept || includes_inside
    }

    for child in root.children() {
        visit(
            child,
            &mut annotations,
            &mut open_lists,
            &mut exclusion_root_depth,
            &mut depth,
            filter,
            options,
        );
    }

    annotations
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_list_markers() {
        let html = r#"<ul><li>First</li><li>Second</li></ul>"#;
        let dom = Html::parse_document(html);
        let options = ConversionOptions::default();
        let filter = ElementFilter::new(&options).unwrap();
        let annotations = annotate_tree(&dom, &filter, &options);

        let item_notes: Vec<_> = annotations
            .values()
            .filter(|m| m.list_marker.is_some())
            .collect();
        assert_eq!(item_notes.len(), 2);
    }

    #[test]
    fn test_ordered_list() {
        let html = r#"<ol><li>First</li><li>Second</li><li>Third</li></ol>"#;
        let dom = Html::parse_document(html);
        let options = ConversionOptions::default();
        let filter = ElementFilter::new(&options).unwrap();
        let annotations = annotate_tree(&dom, &filter, &options);

        let markers: Vec<_> = annotations
            .values()
            .filter_map(|m| m.list_marker.as_ref())
            .collect();

        assert!(markers.contains(&&"1. ".to_string()));
        assert!(markers.contains(&&"2. ".to_string()));
        assert!(markers.contains(&&"3. ".to_string()));
    }

    #[test]
    fn test_ordered_list_with_start() {
        let html = r#"<ol start="5"><li>Fifth</li><li>Sixth</li><li>Seventh</li></ol>"#;
        let dom = Html::parse_document(html);
        let options = ConversionOptions::default();
        let filter = ElementFilter::new(&options).unwrap();
        let annotations = annotate_tree(&dom, &filter, &options);

        let markers: Vec<_> = annotations
            .values()
            .filter_map(|m| m.list_marker.as_ref())
            .collect();

        assert!(markers.contains(&&"5. ".to_string()));
        assert!(markers.contains(&&"6. ".to_string()));
        assert!(markers.contains(&&"7. ".to_string()));
    }

    #[test]
    fn test_exclude_selector() {
        let html = r#"<div><p>Keep</p><nav>Skip</nav></div>"#;
        let dom = Html::parse_document(html);
        let options = ConversionOptions {
            exclude_selectors: vec!["nav".to_string()],
            ..Default::default()
        };
        let filter = ElementFilter::new(&options).unwrap();
        let annotations = annotate_tree(&dom, &filter, &options);

        let excluded_notes: Vec<_> = annotations.values().filter(|m| m.excluded).collect();
        assert!(!excluded_notes.is_empty());
    }

    #[test]
    fn test_include_overrides_exclude() {
        let html = r#"<nav><div class="keep">Important</div></nav>"#;
        let dom = Html::parse_document(html);
        let options = ConversionOptions {
            exclude_selectors: vec!["nav".to_string()],
            include_selectors: vec![".keep".to_string()],
            ..Default::default()
        };
        let filter = ElementFilter::new(&options).unwrap();
        let annotations = annotate_tree(&dom, &filter, &options);

        let force_kept: Vec<_> = annotations.values().filter(|m| m.forced_include).collect();
        assert!(!force_kept.is_empty());
    }
}
