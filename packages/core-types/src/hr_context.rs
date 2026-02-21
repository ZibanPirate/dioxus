pub trait HotReloadingContext {
    fn map_attribute(
        element_name_rust: &str,
        attribute_name_rust: &str,
    ) -> Option<(&'static str, Option<&'static str>)>;
    fn map_element(element_name_rust: &str) -> Option<(&'static str, Option<&'static str>)>;

    /// Map a namespaced element (e.g., `mobile::nativetopbar`) to its tag name and namespace.
    /// The `namespace_rust` is the Rust module namespace (e.g., `"mobile"`) and
    /// `element_name_rust` is the element ident (e.g., `"nativetopbar"`).
    ///
    /// Default implementation delegates to `map_element` with the combined `"ns::name"` string.
    fn map_namespaced_element(
        namespace_rust: &str,
        element_name_rust: &str,
    ) -> Option<(&'static str, Option<&'static str>)> {
        let combined = format!("{}::{}", namespace_rust, element_name_rust);
        Self::map_element(&combined)
    }

    /// Map a namespaced attribute on a (possibly namespaced) element.
    /// `element_ns_rust` and `element_name_rust` identify the element (for non-namespaced elements,
    /// `element_ns_rust` is `None`). `attr_ns_rust` and `attr_name_rust` identify the attribute
    /// (for non-namespaced attributes, `attr_ns_rust` is `None`).
    ///
    /// Default implementation delegates to `map_attribute` with combined `"ns::name"` strings.
    fn map_namespaced_attribute(
        element_ns_rust: Option<&str>,
        element_name_rust: &str,
        attr_ns_rust: Option<&str>,
        attr_name_rust: &str,
    ) -> Option<(&'static str, Option<&'static str>)> {
        let element = match element_ns_rust {
            Some(ns) => format!("{}::{}", ns, element_name_rust),
            None => element_name_rust.to_string(),
        };
        let attribute = match attr_ns_rust {
            Some(ns) => format!("{}::{}", ns, attr_name_rust),
            None => attr_name_rust.to_string(),
        };
        Self::map_attribute(&element, &attribute)
    }
}

pub struct Empty;

impl HotReloadingContext for Empty {
    fn map_attribute(_: &str, _: &str) -> Option<(&'static str, Option<&'static str>)> {
        None
    }

    fn map_element(_: &str) -> Option<(&'static str, Option<&'static str>)> {
        None
    }
}
