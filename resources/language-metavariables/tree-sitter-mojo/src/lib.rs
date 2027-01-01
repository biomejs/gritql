use tree_sitter::Language;

extern "C" {
    fn tree_sitter_mojo() -> Language;
}

/// Get the tree-sitter [Language] for Mojo.
///
/// Vendored from <https://github.com/oaustegard/tree-sitter-mojo> (MIT),
/// rebased onto tree-sitter-python v0.25 with Mojo extensions (`fn`,
/// `struct`, `trait`, `comptime`, `alias`, `var`, ownership markers).
pub fn language() -> Language {
    unsafe { tree_sitter_mojo() }
}

/// The content of the `node-types.json` file for this grammar.
pub const NODE_TYPES: &str = include_str!("node-types.json");

#[cfg(test)]
mod tests {
    fn make_parser() -> tree_sitter::Parser {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&super::language())
            .expect("Error loading Mojo grammar");
        parser
    }

    #[test]
    fn test_can_load_grammar() {
        make_parser();
    }

    #[test]
    fn test_parse_fn_and_struct() {
        let mut parser = make_parser();
        let src = "struct Point:\n    var x: Int\n\n    fn norm(self) -> Int:\n        return self.x\n";
        let tree = parser.parse(src, None).unwrap();
        let root = tree.root_node();
        assert!(
            !root.has_error(),
            "expected no parse errors: {}",
            root.to_sexp()
        );
    }

    #[test]
    fn test_parse_trait_and_comptime() {
        let mut parser = make_parser();
        let src = "trait Drawable:\n    fn draw(self): ...\n\ncomptime PI = 3.14\n";
        let tree = parser.parse(src, None).unwrap();
        let root = tree.root_node();
        assert!(
            !root.has_error(),
            "expected no parse errors: {}",
            root.to_sexp()
        );
    }

    #[test]
    fn test_node_types_nonempty() {
        assert!(!super::NODE_TYPES.is_empty(), "NODE_TYPES should not be empty");
    }
}
