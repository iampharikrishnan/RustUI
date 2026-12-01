use fastui_compiler::{AttributeKind, Node, parse};

#[test]
fn valid_fixture_parses_to_ir() {
    let source = include_str!("fixtures/valid.fastui");
    let template = parse(source).unwrap();
    assert_eq!(template.nodes.len(), 1);
    let Node::Element(main) = &template.nodes[0] else {
        panic!("expected main element");
    };
    assert_eq!(main.name, "main");
    assert!(main.attributes.iter().any(|attribute| {
        matches!(
            &attribute.kind,
            AttributeKind::Static(value) if value == "app"
        )
    }));
    assert!(main.children.iter().any(|node| {
        matches!(
            node,
            Node::Element(element)
                if element.name == "h1"
                    && element.children.iter().any(|child| matches!(
                        child,
                        Node::Expression(_)
                    ))
        )
    }));
    assert!(main.children.iter().any(|node| matches!(node, Node::If(_))));
}

#[test]
fn invalid_fixture_reports_location_and_context() {
    let source = include_str!("fixtures/invalid.txt");
    let diagnostic = parse(source).unwrap_err();
    assert_eq!(diagnostic.span.line, 3);
    assert!(!diagnostic.message.is_empty());
    assert!(diagnostic.suggestion.is_some());
}
