use std::fmt;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub line: usize,
    pub column: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Diagnostic {
    pub message: String,
    pub span: Span,
    pub suggestion: Option<String>,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{} at line {}, column {}",
            self.message, self.span.line, self.span.column
        )?;
        if let Some(suggestion) = &self.suggestion {
            write!(formatter, "\nSuggestion: {suggestion}")?;
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Template {
    pub nodes: Vec<Node>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum Node {
    Element(Element),
    Text(Text),
    Expression(Expression),
    If(IfNode),
    For(ForNode),
    Component(Component),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Element {
    pub name: String,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Node>,
    pub span: Span,
}

impl Element {
    pub fn static_only(&self) -> bool {
        self.attributes.iter().all(Attribute::static_only)
            && self.children.iter().all(Node::static_only)
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Component {
    pub name: String,
    pub attributes: Vec<Attribute>,
    pub children: Vec<Node>,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Text {
    pub value: String,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Expression {
    pub value: String,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct IfNode {
    pub condition: String,
    pub children: Vec<Node>,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ForNode {
    pub binding: String,
    pub iterable: String,
    pub children: Vec<Node>,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Attribute {
    pub name: String,
    pub kind: AttributeKind,
    pub span: Span,
}

impl Attribute {
    pub fn static_only(&self) -> bool {
        matches!(self.kind, AttributeKind::Static(_))
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum AttributeKind {
    Static(String),
    Dynamic(String),
    Property(String),
    Event(String),
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum DomInstruction {
    CreateElement {
        id: usize,
        name: String,
        parent: Option<usize>,
    },
    CreateText {
        id: usize,
        value: String,
        parent: usize,
    },
    SetAttribute {
        element: usize,
        name: String,
        value: String,
    },
    BindText {
        node: usize,
        expression: String,
    },
    BindAttribute {
        element: usize,
        name: String,
        expression: String,
    },
    BindProperty {
        element: usize,
        name: String,
        expression: String,
    },
    BindEvent {
        element: usize,
        event: String,
        expression: String,
    },
    BindIf {
        content: Vec<DomInstruction>,
        condition: String,
    },
    BindFor {
        parent: usize,
        binding: String,
        iterable: String,
        item_template: Vec<DomInstruction>,
    },
    MountComponent {
        name: String,
        properties: Vec<(String, String)>,
        events: Vec<(String, String)>,
        children: Vec<DomInstruction>,
    },
}

pub fn generate_dom_instructions(template: &Template) -> Vec<DomInstruction> {
    let mut instructions = Vec::new();
    let mut next_id = 1;
    for node in &template.nodes {
        generate_node_instructions(node, None, &mut next_id, &mut instructions);
    }
    instructions
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct OptimizationReport {
    pub static_subtrees: usize,
    pub dynamic_nodes: usize,
    pub static_html_bytes: usize,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct BindingDependency {
    pub expression: String,
    pub identifiers: Vec<String>,
    pub span: Span,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct StaticAnalysisReport {
    pub dependencies: Vec<BindingDependency>,
    pub unused_bindings: Vec<String>,
    pub dead_branches: usize,
    pub unsupported_constructs: Vec<Diagnostic>,
}

pub fn analyze_template(template: &Template) -> StaticAnalysisReport {
    let mut report = StaticAnalysisReport {
        dependencies: Vec::new(),
        unused_bindings: Vec::new(),
        dead_branches: 0,
        unsupported_constructs: Vec::new(),
    };
    for node in &template.nodes {
        analyze_static_node(node, &mut report);
    }
    report
}

fn analyze_static_node(node: &Node, report: &mut StaticAnalysisReport) {
    match node {
        Node::Element(element) => {
            if matches!(element.name.as_str(), "script" | "style") {
                report.unsupported_constructs.push(Diagnostic {
                    message: format!(
                        "raw <{}> element in template markup is unsupported; use static assets or CSS files",
                        element.name
                    ),
                    span: element.span,
                    suggestion: Some("move scripts to app.js or styles to a CSS stylesheet".to_owned()),
                });
            }
            for attribute in &element.attributes {
                match &attribute.kind {
                    AttributeKind::Static(value) => {
                        if matches!(attribute.name.as_str(), "href" | "src")
                            && value.trim().to_ascii_lowercase().starts_with("javascript:")
                        {
                            report.unsupported_constructs.push(Diagnostic {
                                message: format!(
                                    "unsafe javascript: URL in attribute '{}'",
                                    attribute.name
                                ),
                                span: attribute.span,
                                suggestion: Some(
                                    "use an explicit https:/relative URL and on:click handler"
                                        .to_owned(),
                                ),
                            });
                        }
                    }
                    AttributeKind::Dynamic(expr) => {
                        record_dependency(expr, attribute.span, report);
                    }
                    AttributeKind::Property(expr) => {
                        let prop_name = attribute
                            .name
                            .strip_prefix("prop:")
                            .unwrap_or(&attribute.name);
                        if prop_name.eq_ignore_ascii_case("innerHTML")
                            || prop_name.eq_ignore_ascii_case("outerHTML")
                        {
                            report.unsupported_constructs.push(Diagnostic {
                                message: format!(
                                    "unsafe HTML property binding 'prop:{prop_name}' is disallowed by default"
                                ),
                                span: attribute.span,
                                suggestion: Some("bind text nodes or explicit DOM elements instead".to_owned()),
                            });
                        }
                        record_dependency(expr, attribute.span, report);
                    }
                    AttributeKind::Event(expr) => {
                        record_dependency(expr, attribute.span, report);
                    }
                }
            }
            for child in &element.children {
                analyze_static_node(child, report);
            }
        }
        Node::Text(_) => {}
        Node::Expression(expression) => {
            record_dependency(&expression.value, expression.span, report);
        }
        Node::If(if_node) => {
            if if_node.condition.trim() == "false" {
                report.dead_branches += 1;
            }
            record_dependency(&if_node.condition, if_node.span, report);
            for child in &if_node.children {
                analyze_static_node(child, report);
            }
        }
        Node::For(for_node) => {
            record_dependency(&for_node.iterable, for_node.span, report);
            let mut child_report = StaticAnalysisReport {
                dependencies: Vec::new(),
                unused_bindings: Vec::new(),
                dead_branches: 0,
                unsupported_constructs: Vec::new(),
            };
            for child in &for_node.children {
                analyze_static_node(child, &mut child_report);
            }
            let binding_used = child_report
                .dependencies
                .iter()
                .any(|dep| dep.identifiers.iter().any(|id| id == &for_node.binding));
            if !binding_used {
                report.unused_bindings.push(for_node.binding.clone());
            }
            report.dependencies.extend(child_report.dependencies);
            report.unused_bindings.extend(child_report.unused_bindings);
            report.dead_branches += child_report.dead_branches;
            report
                .unsupported_constructs
                .extend(child_report.unsupported_constructs);
        }
        Node::Component(component) => {
            for attribute in &component.attributes {
                match &attribute.kind {
                    AttributeKind::Static(_) => {}
                    AttributeKind::Dynamic(expr)
                    | AttributeKind::Property(expr)
                    | AttributeKind::Event(expr) => {
                        record_dependency(expr, attribute.span, report);
                    }
                }
            }
            for child in &component.children {
                analyze_static_node(child, report);
            }
        }
    }
}

fn record_dependency(expression: &str, span: Span, report: &mut StaticAnalysisReport) {
    let identifiers = extract_identifiers(expression);
    report.dependencies.push(BindingDependency {
        expression: expression.to_owned(),
        identifiers,
        span,
    });
}

fn extract_identifiers(expression: &str) -> Vec<String> {
    let mut identifiers = Vec::new();
    let mut current = String::new();
    let mut in_string: Option<char> = None;
    let mut escaped = false;
    let mut after_dot = false;

    for ch in expression.chars() {
        if let Some(quote) = in_string {
            if escaped {
                escaped = false;
            } else if ch == '\\' {
                escaped = true;
            } else if ch == quote {
                in_string = None;
            }
            continue;
        }
        if ch == '"' || ch == '\'' {
            flush_identifier(&mut current, after_dot, &mut identifiers);
            after_dot = false;
            in_string = Some(ch);
            continue;
        }
        if ch.is_ascii_alphanumeric() || ch == '_' {
            current.push(ch);
        } else {
            flush_identifier(&mut current, after_dot, &mut identifiers);
            after_dot = ch == '.';
        }
    }
    flush_identifier(&mut current, after_dot, &mut identifiers);
    identifiers
}

fn flush_identifier(current: &mut String, after_dot: bool, identifiers: &mut Vec<String>) {
    if current.is_empty() {
        return;
    }
    let token = std::mem::take(current);
    let starts_valid = token
        .chars()
        .next()
        .is_some_and(|ch| ch.is_ascii_alphabetic() || ch == '_');
    let is_keyword = matches!(
        token.as_str(),
        "true" | "false" | "if" | "else" | "for" | "in" | "let" | "move" | "mut" | "fn" | "return"
    );
    if starts_valid && !after_dot && !is_keyword && !identifiers.contains(&token) {
        identifiers.push(token);
    }
}

pub fn optimize_template(template: &Template) -> Template {
    let mut optimized_nodes = Vec::new();
    for node in &template.nodes {
        optimize_node(node, &mut optimized_nodes);
    }
    Template {
        nodes: optimized_nodes,
    }
}

fn fold_literal_expression(expression: &str) -> Option<String> {
    let trimmed = expression.trim();
    if trimmed.len() >= 2 && trimmed.starts_with('"') && trimmed.ends_with('"') {
        let inner = &trimmed[1..trimmed.len() - 1];
        if !inner.contains('"') && !inner.contains('\\') {
            return Some(inner.to_owned());
        }
    }
    if matches!(trimmed, "true" | "false") || trimmed.parse::<i64>().is_ok() {
        return Some(trimmed.to_owned());
    }
    None
}

fn optimize_node(node: &Node, out: &mut Vec<Node>) {
    match node {
        Node::Element(element) => {
            let attributes = element
                .attributes
                .iter()
                .map(|attr| {
                    if let AttributeKind::Dynamic(expr) = &attr.kind
                        && let Some(folded) = fold_literal_expression(expr)
                    {
                        return Attribute {
                            name: attr.name.clone(),
                            kind: AttributeKind::Static(folded),
                            span: attr.span,
                        };
                    }
                    attr.clone()
                })
                .collect();
            let mut children = Vec::new();
            for child in &element.children {
                optimize_node(child, &mut children);
            }
            out.push(Node::Element(Element {
                name: element.name.clone(),
                attributes,
                children,
                span: element.span,
            }));
        }
        Node::Expression(expr) => {
            if let Some(folded) = fold_literal_expression(&expr.value) {
                out.push(Node::Text(Text {
                    value: folded,
                    span: expr.span,
                }));
            } else {
                out.push(node.clone());
            }
        }
        Node::If(if_node) => match if_node.condition.trim() {
            "false" => {}
            "true" => {
                for child in &if_node.children {
                    optimize_node(child, out);
                }
            }
            _ => {
                let mut children = Vec::new();
                for child in &if_node.children {
                    optimize_node(child, &mut children);
                }
                out.push(Node::If(IfNode {
                    condition: if_node.condition.clone(),
                    children,
                    span: if_node.span,
                }));
            }
        },
        Node::For(for_node) => {
            let mut children = Vec::new();
            for child in &for_node.children {
                optimize_node(child, &mut children);
            }
            out.push(Node::For(ForNode {
                binding: for_node.binding.clone(),
                iterable: for_node.iterable.clone(),
                children,
                span: for_node.span,
            }));
        }
        Node::Component(component) => {
            let mut children = Vec::new();
            for child in &component.children {
                optimize_node(child, &mut children);
            }
            out.push(Node::Component(Component {
                name: component.name.clone(),
                attributes: component.attributes.clone(),
                children,
                span: component.span,
            }));
        }
        Node::Text(_) => out.push(node.clone()),
    }
}

pub fn analyze_optimizations(template: &Template) -> OptimizationReport {
    let mut static_subtrees = 0;
    let mut dynamic_nodes = 0;
    for node in &template.nodes {
        analyze_node(node, &mut static_subtrees, &mut dynamic_nodes);
    }
    let static_html_bytes = render_static_html(template).len();
    OptimizationReport {
        static_subtrees,
        dynamic_nodes,
        static_html_bytes,
    }
}

fn analyze_node(node: &Node, static_subtrees: &mut usize, dynamic_nodes: &mut usize) {
    match node {
        Node::Element(element) => {
            if element.static_only() {
                *static_subtrees += 1;
            } else {
                for child in &element.children {
                    analyze_node(child, static_subtrees, dynamic_nodes);
                }
                for attribute in &element.attributes {
                    if !attribute.static_only() {
                        *dynamic_nodes += 1;
                    }
                }
            }
        }
        Node::Text(_) => {}
        Node::Expression(_) => *dynamic_nodes += 1,
        Node::If(_) | Node::For(_) => *dynamic_nodes += 1,
        Node::Component(component) => {
            *dynamic_nodes += 1;
            for child in &component.children {
                analyze_node(child, static_subtrees, dynamic_nodes);
            }
        }
    }
}

#[cfg(debug_assertions)]
pub fn inspect_dom_instructions(instructions: &[DomInstruction]) -> Vec<String> {
    instructions
        .iter()
        .map(|instruction| match instruction {
            DomInstruction::CreateElement { id, name, parent } => {
                format!("create-element:{id}:{name}:parent={}", parent.unwrap_or(0))
            }
            DomInstruction::CreateText { id, value, parent } => {
                format!(
                    "create-text:{id}:{}:parent={parent}",
                    if value.is_empty() {
                        "<bound>"
                    } else {
                        value.as_str()
                    }
                )
            }
            DomInstruction::SetAttribute {
                element,
                name,
                value,
            } => {
                format!("set-attribute:{element}:{name}:{value}")
            }
            DomInstruction::BindText { node, expression } => {
                format!("bind-text:{node}:{expression}")
            }
            DomInstruction::BindAttribute {
                element,
                name,
                expression,
            } => {
                format!("bind-attribute:{element}:{name}:{expression}")
            }
            DomInstruction::BindProperty {
                element,
                name,
                expression,
            } => {
                format!("bind-property:{element}:{name}:{expression}")
            }
            DomInstruction::BindEvent {
                element,
                event,
                expression,
            } => {
                format!("bind-event:{element}:{event}:{expression}")
            }
            DomInstruction::BindIf { condition, .. } => {
                format!("bind-if:{condition}")
            }
            DomInstruction::BindFor {
                parent,
                binding,
                iterable,
                ..
            } => format!("bind-for:{parent}:{binding}:in:{iterable}"),
            DomInstruction::MountComponent {
                name,
                properties,
                events,
                ..
            } => format!(
                "mount-component:{name}:props={}:events={}",
                properties.len(),
                events.len()
            ),
        })
        .collect()
}

pub fn render_dom_rust(instructions: &[DomInstruction]) -> String {
    let mut output = String::new();
    for instruction in instructions {
        match instruction {
            DomInstruction::CreateElement { id, name, parent } => {
                let parent =
                    parent.map_or_else(|| "document".to_owned(), |value| format!("node_{value}"));
                output.push_str(&format!(
                    "let node_{id} = fastui_runtime::dom::create_element(\"{name}\");\n"
                ));
                output.push_str(&format!("let _ = {parent}.append_child(&node_{id});\n"));
            }
            DomInstruction::CreateText { id, value, parent } => {
                output.push_str(&format!(
                    "let node_{id} = fastui_runtime::dom::create_text(\"{}\");\n",
                    escape_rust_string(value)
                ));
                output.push_str(&format!(
                    "let _ = node_{parent}.append_child(&node_{id});\n"
                ));
            }
            DomInstruction::SetAttribute {
                element,
                name,
                value,
            } => output.push_str(&format!(
                "fastui_runtime::dom::set_attribute(&node_{element}, \"{name}\", \"{}\");\n",
                escape_rust_string(value)
            )),
            DomInstruction::BindText { node, expression } => {
                output.push_str(&format!("// bind text node {node}: {expression}\n"))
            }
            DomInstruction::BindAttribute {
                element,
                name,
                expression,
            } => output.push_str(&format!(
                "// bind attribute node_{element}.{name}: {expression}\n"
            )),
            DomInstruction::BindProperty {
                element,
                name,
                expression,
            } => output.push_str(&format!(
                "// bind property node_{element}.{name}: {expression}\n"
            )),
            DomInstruction::BindEvent {
                element,
                event,
                expression,
            } => output.push_str(&format!(
                "// bind event node_{element}.{event}: {expression}\n"
            )),
            DomInstruction::BindIf { content, condition } => {
                output.push_str(&format!("// conditional: {condition}\n"));
                output.push_str(&render_dom_rust(content));
            }
            DomInstruction::BindFor {
                parent,
                binding,
                iterable,
                item_template,
            } => {
                output.push_str(&format!(
                    "// for {binding} in {iterable}; parent node_{parent}\n"
                ));
                output.push_str(&render_dom_rust(item_template));
            }
            DomInstruction::MountComponent {
                name,
                properties,
                events,
                children,
            } => {
                output.push_str(&format!("// mount component {name}\n"));
                for (property, expression) in properties {
                    output.push_str(&format!("// prop {property}: {expression}\n"));
                }
                for (event, expression) in events {
                    output.push_str(&format!("// event {event}: {expression}\n"));
                }
                output.push_str(&render_dom_rust(children));
            }
        }
    }
    output
}

fn escape_rust_string(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn generate_node_instructions(
    node: &Node,
    parent: Option<usize>,
    next_id: &mut usize,
    instructions: &mut Vec<DomInstruction>,
) {
    match node {
        Node::Element(element) => {
            let id = *next_id;
            *next_id += 1;
            instructions.push(DomInstruction::CreateElement {
                id,
                name: element.name.clone(),
                parent,
            });
            for attribute in &element.attributes {
                match &attribute.kind {
                    AttributeKind::Static(value) => {
                        instructions.push(DomInstruction::SetAttribute {
                            element: id,
                            name: attribute.name.clone(),
                            value: value.clone(),
                        })
                    }
                    AttributeKind::Dynamic(expression) => {
                        instructions.push(DomInstruction::BindAttribute {
                            element: id,
                            name: attribute.name.clone(),
                            expression: expression.clone(),
                        })
                    }
                    AttributeKind::Property(expression) => {
                        instructions.push(DomInstruction::BindProperty {
                            element: id,
                            name: attribute
                                .name
                                .strip_prefix("prop:")
                                .unwrap_or(&attribute.name)
                                .to_owned(),
                            expression: expression.clone(),
                        })
                    }
                    AttributeKind::Event(expression) => {
                        instructions.push(DomInstruction::BindEvent {
                            element: id,
                            event: attribute
                                .name
                                .strip_prefix("on:")
                                .unwrap_or(&attribute.name)
                                .to_owned(),
                            expression: expression.clone(),
                        })
                    }
                }
            }
            for child in &element.children {
                generate_node_instructions(child, Some(id), next_id, instructions);
            }
        }
        Node::Text(text) => {
            let id = *next_id;
            *next_id += 1;
            instructions.push(DomInstruction::CreateText {
                id,
                value: text.value.clone(),
                parent: parent.unwrap_or(0),
            });
        }
        Node::Expression(expression) => {
            let id = *next_id;
            *next_id += 1;
            instructions.push(DomInstruction::CreateText {
                id,
                value: String::new(),
                parent: parent.unwrap_or(0),
            });
            instructions.push(DomInstruction::BindText {
                node: id,
                expression: expression.value.clone(),
            });
        }
        Node::If(if_node) => {
            let mut content = Vec::new();
            let content_parent = parent;
            for child in &if_node.children {
                generate_node_instructions(child, content_parent, next_id, &mut content);
            }
            instructions.push(DomInstruction::BindIf {
                content,
                condition: if_node.condition.clone(),
            });
        }
        Node::For(for_node) => {
            let mut item_template = Vec::new();
            for child in &for_node.children {
                generate_node_instructions(child, None, next_id, &mut item_template);
            }
            instructions.push(DomInstruction::BindFor {
                parent: parent.unwrap_or(0),
                binding: for_node.binding.clone(),
                iterable: for_node.iterable.clone(),
                item_template,
            });
        }
        Node::Component(component) => {
            let mut properties = Vec::new();
            let mut events = Vec::new();
            for attribute in &component.attributes {
                match &attribute.kind {
                    AttributeKind::Static(value) => {
                        properties.push((attribute.name.clone(), value.clone()))
                    }
                    AttributeKind::Dynamic(expression) => {
                        properties.push((attribute.name.clone(), expression.clone()))
                    }
                    AttributeKind::Property(expression) => properties.push((
                        attribute
                            .name
                            .strip_prefix("prop:")
                            .unwrap_or(&attribute.name)
                            .to_owned(),
                        expression.clone(),
                    )),
                    AttributeKind::Event(expression) => events.push((
                        attribute
                            .name
                            .strip_prefix("on:")
                            .unwrap_or(&attribute.name)
                            .to_owned(),
                        expression.clone(),
                    )),
                }
            }
            let mut children = Vec::new();
            for child in &component.children {
                generate_node_instructions(child, None, next_id, &mut children);
            }
            instructions.push(DomInstruction::MountComponent {
                name: component.name.clone(),
                properties,
                events,
                children,
            });
        }
    }
}

impl Node {
    pub fn static_only(&self) -> bool {
        match self {
            Node::Element(element) => element.static_only(),
            Node::Text(_) => true,
            Node::Expression(_) => false,
            Node::If(_) | Node::For(_) => false,
            Node::Component(component) => {
                component.attributes.iter().all(Attribute::static_only)
                    && component.children.iter().all(Node::static_only)
            }
        }
    }
}

pub fn parse(source: &str) -> Result<Template, Diagnostic> {
    Parser::new(source).parse_document()
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct DevelopmentWarning {
    pub message: String,
    pub span: Span,
}

#[cfg(debug_assertions)]
pub fn development_warnings(template: &Template) -> Vec<DevelopmentWarning> {
    let mut warnings = Vec::new();
    collect_development_warnings(template, &mut warnings);
    warnings
}

#[cfg(debug_assertions)]
fn collect_development_warnings(template: &Template, warnings: &mut Vec<DevelopmentWarning>) {
    for node in &template.nodes {
        collect_node_development_warnings(node, warnings);
    }
}

#[cfg(debug_assertions)]
fn collect_node_development_warnings(node: &Node, warnings: &mut Vec<DevelopmentWarning>) {
    match node {
        Node::Expression(expression) => warnings.push(DevelopmentWarning {
            message: "Dynamic expression requires reactive binding activation.".to_owned(),
            span: expression.span,
        }),
        Node::Element(element) => {
            for attribute in &element.attributes {
                match &attribute.kind {
                    AttributeKind::Dynamic(_)
                    | AttributeKind::Property(_)
                    | AttributeKind::Event(_) => warnings.push(DevelopmentWarning {
                        message: format!(
                            "Dynamic attribute '{}' requires browser binding activation.",
                            attribute.name
                        ),
                        span: attribute.span,
                    }),
                    AttributeKind::Static(_) => {}
                }
            }
            for child in &element.children {
                collect_node_development_warnings(child, warnings);
            }
        }
        Node::If(if_node) => {
            warnings.push(DevelopmentWarning {
                message: "Conditional region requires runtime activation.".to_owned(),
                span: if_node.span,
            });
            for child in &if_node.children {
                collect_node_development_warnings(child, warnings);
            }
        }
        Node::For(for_node) => {
            warnings.push(DevelopmentWarning {
                message: "Iterated region requires runtime list activation.".to_owned(),
                span: for_node.span,
            });
            for child in &for_node.children {
                collect_node_development_warnings(child, warnings);
            }
        }
        Node::Component(component) => {
            warnings.push(DevelopmentWarning {
                message: format!(
                    "Component '{}' requires explicit mount/lifecycle activation.",
                    component.name
                ),
                span: component.span,
            });
            for child in &component.children {
                collect_node_development_warnings(child, warnings);
            }
        }
        Node::Text(_) => {}
    }
}

pub fn render_static_html(template: &Template) -> String {
    let mut output = String::new();
    for node in &template.nodes {
        render_static_node(node, &mut output);
    }
    output
}

fn render_static_node(node: &Node, output: &mut String) {
    match node {
        Node::Element(element) => {
            output.push('<');
            output.push_str(&element.name);
            for attribute in &element.attributes {
                if let AttributeKind::Static(value) = &attribute.kind {
                    output.push(' ');
                    output.push_str(&attribute.name);
                    output.push_str("=\"");
                    push_escaped_attribute(output, value);
                    output.push('"');
                }
            }
            output.push('>');
            for child in &element.children {
                render_static_node(child, output);
            }
            if !is_void_element(&element.name) {
                output.push_str("</");
                output.push_str(&element.name);
                output.push('>');
            }
        }
        Node::Text(text) => push_escaped_text(output, &text.value),
        Node::Expression(_) | Node::If(_) | Node::For(_) => {}
        Node::Component(component) => {
            for child in &component.children {
                render_static_node(child, output);
            }
        }
    }
}

fn push_escaped_text(output: &mut String, value: &str) {
    for character in value.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            _ => output.push(character),
        }
    }
}

fn push_escaped_attribute(output: &mut String, value: &str) {
    for character in value.chars() {
        match character {
            '&' => output.push_str("&amp;"),
            '<' => output.push_str("&lt;"),
            '>' => output.push_str("&gt;"),
            '"' => output.push_str("&quot;"),
            '\'' => output.push_str("&#39;"),
            _ => output.push(character),
        }
    }
}

fn is_void_element(name: &str) -> bool {
    matches!(
        name,
        "area"
            | "base"
            | "br"
            | "col"
            | "embed"
            | "hr"
            | "img"
            | "input"
            | "link"
            | "meta"
            | "param"
            | "source"
            | "track"
            | "wbr"
    )
}

fn is_void_element_name(name: &str) -> bool {
    is_void_element(name)
}

struct Parser<'a> {
    source: &'a str,
    position: usize,
}

impl<'a> Parser<'a> {
    fn new(source: &'a str) -> Self {
        Self {
            source,
            position: 0,
        }
    }

    fn parse_document(mut self) -> Result<Template, Diagnostic> {
        let nodes = self.parse_nodes(None)?;
        if self.position != self.source.len() {
            return Err(self.error(
                "unexpected trailing markup",
                self.position,
                Some("remove the unmatched markup or close the surrounding element"),
            ));
        }
        Ok(Template { nodes })
    }

    fn parse_nodes(&mut self, parent_tag: Option<&str>) -> Result<Vec<Node>, Diagnostic> {
        let mut nodes = Vec::new();
        while self.position < self.source.len() {
            if self.starts_with("</") {
                if parent_tag.is_some() {
                    return Ok(nodes);
                }
                return Ok(nodes);
            }

            if self.starts_with("{/") {
                return Ok(nodes);
            }

            if self.starts_with("{#") {
                nodes.push(self.parse_control()?);
                continue;
            }

            if self.starts_with("<") {
                nodes.push(self.parse_element()?);
                continue;
            }

            if self.starts_with("{") {
                nodes.push(self.parse_expression()?);
                continue;
            }

            let text_start = self.position;
            while self.position < self.source.len()
                && !self.starts_with("<")
                && !self.starts_with("{")
            {
                self.position += self.next_char_len();
            }
            let value = self.source[text_start..self.position].to_owned();
            if !value.trim().is_empty() {
                nodes.push(Node::Text(Text {
                    value: collapse_whitespace(&value),
                    span: self.span(text_start, self.position),
                }));
            }
        }
        Ok(nodes)
    }

    fn parse_element(&mut self) -> Result<Node, Diagnostic> {
        let start = self.position;
        self.position += 1;
        let name = self.parse_name()?;
        let mut attributes = Vec::new();

        loop {
            self.skip_whitespace();
            if self.starts_with(">") {
                self.position += 1;
                break;
            }
            if self.starts_with("/>") {
                self.position += 2;
                let span = self.span(start, self.position);
                let element = self.make_element_or_component(name, attributes, Vec::new(), span);
                return Ok(element);
            }
            if self.position >= self.source.len() {
                return Err(self.error("unterminated opening tag", start, Some("add '>'")));
            }
            attributes.push(self.parse_attribute()?);
        }

        if is_void_element_name(&name) {
            let span = self.span(start, self.position);
            return Ok(self.make_element_or_component(name, attributes, Vec::new(), span));
        }

        let children = self.parse_nodes(Some(&name))?;
        if self.starts_with("</") {
            let close_start = self.position;
            self.position += 2;
            let close_name = self.parse_name()?;
            self.skip_whitespace();
            if !self.consume('>') {
                return Err(self.error("missing '>' after closing tag", self.position, None));
            }
            if close_name != name {
                return Err(self.error(
                    &format!("closing tag </{close_name}> does not match <{name}>"),
                    close_start,
                    Some(&format!("use </{name}>")),
                ));
            }
        } else {
            return Err(self.error(
                &format!("element <{name}> is missing a closing tag"),
                start,
                Some(&format!("add </{name}>")),
            ));
        }

        let span = self.span(start, self.position);
        Ok(self.make_element_or_component(name, attributes, children, span))
    }

    fn make_element_or_component(
        &self,
        name: String,
        attributes: Vec<Attribute>,
        children: Vec<Node>,
        span: Span,
    ) -> Node {
        if name
            .chars()
            .next()
            .is_some_and(|character| character.is_ascii_uppercase())
        {
            Node::Component(Component {
                name,
                attributes,
                children,
                span,
            })
        } else {
            Node::Element(Element {
                name,
                attributes,
                children,
                span,
            })
        }
    }

    fn parse_attribute(&mut self) -> Result<Attribute, Diagnostic> {
        let start = self.position;
        let name = self.parse_name_with_colon()?;
        self.skip_whitespace();
        if !self.consume('=') {
            return Err(self.error(
                &format!("attribute '{name}' is missing '='"),
                start,
                Some(&format!("{name}=\"value\" or {name}={{expression}}")),
            ));
        }
        self.skip_whitespace();

        let kind = if self.consume('"') {
            let value_start = self.position;
            while self.position < self.source.len() && !self.starts_with("\"") {
                self.position += self.next_char_len();
            }
            if self.position >= self.source.len() {
                return Err(self.error(
                    "unterminated attribute string",
                    value_start,
                    Some("add '\"'"),
                ));
            }
            let value = self.source[value_start..self.position].to_owned();
            self.position += 1;
            AttributeKind::Static(value)
        } else if self.starts_with("{") {
            let expression = self.parse_braced_expression()?;
            if name.starts_with("on:") {
                AttributeKind::Event(expression)
            } else if name.starts_with("prop:") {
                AttributeKind::Property(expression)
            } else {
                AttributeKind::Dynamic(expression)
            }
        } else {
            return Err(self.error(
                "attribute value must be a quoted string or {expression}",
                self.position,
                Some("use id=\"main\" or id={id_value}"),
            ));
        };

        Ok(Attribute {
            name,
            kind,
            span: self.span(start, self.position),
        })
    }

    fn parse_control(&mut self) -> Result<Node, Diagnostic> {
        let start = self.position;
        self.position += 2;
        let keyword = self.parse_name()?;
        self.skip_whitespace();
        let rest = self.parse_control_tail()?;
        match keyword.as_str() {
            "if" => {
                let children = self.parse_control_children("if")?;
                Ok(Node::If(IfNode {
                    condition: rest.trim().to_owned(),
                    children,
                    span: self.span(start, self.position),
                }))
            }
            "for" => {
                let (binding, iterable) = rest
                    .split_once(" in ")
                    .map(|(binding, iterable)| (binding.trim(), iterable.trim()))
                    .ok_or_else(|| {
                        self.error(
                            "invalid for directive",
                            start,
                            Some("use {#for item in items} ... {/for}"),
                        )
                    })?;
                if binding.is_empty() || iterable.is_empty() {
                    return Err(self.error(
                        "for directive requires a binding and iterable",
                        start,
                        Some("use {#for item in items}"),
                    ));
                }
                let children = self.parse_control_children("for")?;
                Ok(Node::For(ForNode {
                    binding: binding.to_owned(),
                    iterable: iterable.to_owned(),
                    children,
                    span: self.span(start, self.position),
                }))
            }
            other => Err(self.error(
                &format!("unknown directive '{other}'"),
                start,
                Some("supported directives are {#if ...} and {#for ... in ...}"),
            )),
        }
    }

    fn parse_control_tail(&mut self) -> Result<String, Diagnostic> {
        let start = self.position;
        while self.position < self.source.len() && !self.starts_with("}") {
            self.position += self.next_char_len();
        }
        if !self.consume('}') {
            return Err(self.error("unterminated directive", start, Some("add '}'")));
        }
        Ok(self.source[start..self.position - 1].trim().to_owned())
    }

    fn parse_control_children(&mut self, keyword: &str) -> Result<Vec<Node>, Diagnostic> {
        let children = self.parse_nodes(None)?;
        let close = format!("{{/{keyword}}}");
        if !self.starts_with(&close) {
            return Err(self.error(
                &format!("missing closing directive {close}"),
                self.position,
                Some(&format!("add {close}")),
            ));
        }
        self.position += close.len();
        Ok(children)
    }

    fn parse_expression(&mut self) -> Result<Node, Diagnostic> {
        let start = self.position;
        let value = self.parse_braced_expression()?;
        Ok(Node::Expression(Expression {
            value,
            span: self.span(start, self.position),
        }))
    }

    fn parse_braced_expression(&mut self) -> Result<String, Diagnostic> {
        let start = self.position;
        self.position += 1;
        let value_start = self.position;
        let mut depth = 1;
        let mut quote: Option<char> = None;
        let mut escaped = false;
        while self.position < self.source.len() {
            let character = self.current_char();
            if let Some(active_quote) = quote {
                if escaped {
                    escaped = false;
                } else if character == '\\' {
                    escaped = true;
                } else if character == active_quote {
                    quote = None;
                }
            } else if character == '"' || character == '\'' {
                quote = Some(character);
            } else if character == '{' {
                depth += 1;
            } else if character == '}' {
                depth -= 1;
                if depth == 0 {
                    let value = self.source[value_start..self.position].trim().to_owned();
                    self.position += 1;
                    if value.is_empty() {
                        return Err(self.error("expression cannot be empty", start, None));
                    }
                    return Ok(value);
                }
            }
            self.position += self.next_char_len();
        }
        Err(self.error("unterminated expression", start, Some("add '}'")))
    }

    fn parse_name(&mut self) -> Result<String, Diagnostic> {
        let start = self.position;
        while self.position < self.source.len() {
            let character = self.current_char();
            if character.is_ascii_alphanumeric() || character == '-' || character == '_' {
                self.position += self.next_char_len();
            } else {
                break;
            }
        }
        if self.position == start {
            return Err(self.error("expected an element or directive name", start, None));
        }
        Ok(self.source[start..self.position].to_owned())
    }

    fn parse_name_with_colon(&mut self) -> Result<String, Diagnostic> {
        let start = self.position;
        while self.position < self.source.len() {
            let character = self.current_char();
            if character.is_ascii_alphanumeric() || matches!(character, '-' | '_' | ':') {
                self.position += self.next_char_len();
            } else {
                break;
            }
        }
        if self.position == start {
            return Err(self.error("expected an attribute name", start, None));
        }
        Ok(self.source[start..self.position].to_owned())
    }

    fn error(&self, message: &str, offset: usize, suggestion: Option<&str>) -> Diagnostic {
        let span = self.span(offset, offset.saturating_add(1).min(self.source.len()));
        Diagnostic {
            message: message.to_owned(),
            span,
            suggestion: suggestion.map(str::to_owned),
        }
    }

    fn span(&self, start: usize, end: usize) -> Span {
        let prefix = &self.source[..start.min(self.source.len())];
        let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
        let column = prefix
            .rsplit_once('\n')
            .map_or(prefix.len(), |(_, tail)| tail.len())
            + 1;
        Span {
            start,
            end,
            line,
            column,
        }
    }

    fn skip_whitespace(&mut self) {
        while self.position < self.source.len() && self.current_char().is_whitespace() {
            self.position += self.next_char_len();
        }
    }

    fn starts_with(&self, text: &str) -> bool {
        self.source[self.position..].starts_with(text)
    }

    fn consume(&mut self, character: char) -> bool {
        if self.current_char_at(self.position) == Some(character) {
            self.position += character.len_utf8();
            true
        } else {
            false
        }
    }

    fn current_char(&self) -> char {
        self.current_char_at(self.position).unwrap_or('\0')
    }

    fn current_char_at(&self, position: usize) -> Option<char> {
        self.source[position..].chars().next()
    }

    fn next_char_len(&self) -> usize {
        self.current_char().len_utf8()
    }
}

fn collapse_whitespace(value: &str) -> String {
    value.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn static_analysis_maps_dependencies_unused_bindings_and_unsafe_constructs() {
        let template = parse(
            r#"<main><a href="javascript:alert(1)">Bad</a><div prop:innerHTML={raw}>{count + 1}</div>{#if false}<p>Dead</p>{/if}{#for item in items}<span>Static</span>{/for}</main>"#,
        )
        .unwrap();
        let report = analyze_template(&template);
        assert!(
            report
                .dependencies
                .iter()
                .any(|dep| dep.expression == "count + 1" && dep.identifiers == vec!["count"])
        );
        assert_eq!(report.unused_bindings, vec!["item"]);
        assert_eq!(report.dead_branches, 1);
        assert_eq!(report.unsupported_constructs.len(), 2);
    }

    #[test]
    fn optimize_template_folds_literals_and_eliminates_dead_if_branches() {
        let template = parse(
            r#"<main data-mode={"fast"}>{42}{#if false}<p>Removed</p>{/if}{#if true}<span>Kept</span>{/if}{#if dynamic}<p>{msg}</p>{/if}</main>"#,
        )
        .unwrap();
        let optimized = optimize_template(&template);
        let html = render_static_html(&optimized);
        assert_eq!(html, r#"<main data-mode="fast">42<span>Kept</span></main>"#);
        let instructions = generate_dom_instructions(&optimized);
        assert!(instructions.iter().any(|ins| matches!(
            ins,
            DomInstruction::BindIf { condition, .. } if condition == "dynamic"
        )));
    }

    #[test]
    fn static_html_escapes_script_tags_in_text_and_folded_literals() {
        let template = parse(r#"<p>{"<script>alert(1)</script>"}</p>"#).unwrap();
        let optimized = optimize_template(&template);
        let html = render_static_html(&optimized);
        assert_eq!(html, "<p>&lt;script&gt;alert(1)&lt;/script&gt;</p>");
    }

    #[test]
    fn optimization_report_counts_static_and_dynamic_regions() {
        let template =
            parse(r#"<main><h1>Static</h1><p class={theme}>{title}</p></main>"#).unwrap();
        let report = analyze_optimizations(&template);
        assert_eq!(report.static_subtrees, 1);
        assert_eq!(report.dynamic_nodes, 2);
        assert!(report.static_html_bytes > 0);
    }

    #[cfg(debug_assertions)]
    #[test]
    fn development_warnings_and_dom_inspection_are_available() {
        let template =
            parse(r#"<button class={theme} on:click={run}>Count {count}</button>"#).unwrap();
        let warnings = development_warnings(&template);
        assert!(!warnings.is_empty());
        let instructions = generate_dom_instructions(&template);
        let inspection = inspect_dom_instructions(&instructions);
        assert!(
            inspection
                .iter()
                .any(|line| line.starts_with("bind-attribute"))
        );
        assert!(inspection.iter().any(|line| line.starts_with("bind-event")));
        assert!(inspection.iter().any(|line| line.starts_with("bind-text")));
    }

    #[test]
    fn generates_direct_dom_instructions() {
        let template = parse(
            r#"<button id="save" class={theme} prop:disabled={locked} on:click={run}>Save {label}</button>"#,
        )
        .unwrap();
        let instructions = generate_dom_instructions(&template);
        assert!(instructions.iter().any(|instruction| matches!(
            instruction,
            DomInstruction::CreateElement { name, .. } if name == "button"
        )));
        assert!(instructions.iter().any(|instruction| matches!(
            instruction,
            DomInstruction::SetAttribute { name, value, .. }
                if name == "id" && value == "save"
        )));
        assert!(instructions.iter().any(|instruction| matches!(
            instruction,
            DomInstruction::BindAttribute { name, expression, .. }
                if name == "class" && expression == "theme"
        )));
        assert!(instructions.iter().any(|instruction| matches!(
            instruction,
            DomInstruction::BindProperty { name, expression, .. }
                if name == "disabled" && expression == "locked"
        )));
        assert!(instructions.iter().any(|instruction| matches!(
            instruction,
            DomInstruction::BindEvent { event, expression, .. }
                if event == "click" && expression == "run"
        )));
        assert!(instructions.iter().any(|instruction| matches!(
            instruction,
            DomInstruction::BindText { expression, .. } if expression == "label"
        )));
    }

    #[test]
    fn generates_conditional_and_list_operations() {
        let template =
            parse("{#if ready}<p>{name}</p>{/if}{#for item in items}<li>{item}</li>{/for}")
                .unwrap();
        let instructions = generate_dom_instructions(&template);
        assert!(instructions.iter().any(|instruction| matches!(
            instruction,
            DomInstruction::BindIf { condition, .. } if condition == "ready"
        )));
        assert!(instructions.iter().any(|instruction| matches!(
            instruction,
            DomInstruction::BindFor { binding, iterable, .. }
                if binding == "item" && iterable == "items"
        )));
    }

    #[test]
    fn generates_component_mount_with_props_events_and_children() {
        let template = parse(
            "<Card title=\"Welcome\" prop:active={active} on:select={select}><p>Child</p></Card>",
        )
        .unwrap();
        let instructions = generate_dom_instructions(&template);
        assert!(instructions.iter().any(|instruction| matches!(
            instruction,
            DomInstruction::MountComponent {
                name,
                properties,
                events,
                children,
                ..
            } if name == "Card"
                && properties.iter().any(|(key, value)| key == "title" && value == "Welcome")
                && properties.iter().any(|(key, value)| key == "active" && value == "active")
                && events.iter().any(|(key, value)| key == "select" && value == "select")
                && !children.is_empty()
        )));
    }

    #[test]
    fn renders_static_html_and_escapes_content() {
        let template = parse(
            r#"<main class="app & demo"><h1>Hello & welcome <friends></friends></h1></main>"#,
        )
        .unwrap();
        assert_eq!(
            render_static_html(&template),
            r#"<main class="app &amp; demo"><h1>Hello &amp; welcome<friends></friends></h1></main>"#
        );
    }

    #[test]
    fn omits_dynamic_bindings_properties_events_and_controls() {
        let template = parse(
            r#"<button id="save" class={theme} prop:disabled={locked} on:click={run}>Save {label}</button>{#if ready}<p>Later</p>{/if}"#,
        )
        .unwrap();
        assert_eq!(
            render_static_html(&template),
            r#"<button id="save">Save</button>"#
        );
    }

    #[test]
    fn renders_component_children_without_component_wrapper() {
        let template = parse("<Card title=\"Welcome\"><p>Child & ready</p></Card>").unwrap();
        assert_eq!(render_static_html(&template), "<p>Child &amp; ready</p>");
    }

    #[test]
    fn renders_void_elements_without_closing_tags() {
        let template = parse("<main><img src=\"logo.png\"><br></main>").unwrap();
        assert_eq!(
            render_static_html(&template),
            r#"<main><img src="logo.png"><br></main>"#
        );
    }

    #[test]
    fn parses_nested_static_markup() {
        let template = parse("<main><h1>Hello</h1><p>FastUI</p></main>").unwrap();
        assert_eq!(template.nodes.len(), 1);
        let Node::Element(main) = &template.nodes[0] else {
            panic!("expected main element");
        };
        assert_eq!(main.name, "main");
        assert_eq!(main.children.len(), 2);
        assert!(main.static_only());
    }

    #[test]
    fn parses_dynamic_text_attributes_events_and_properties() {
        let template = parse(
            r#"<button id="save" class={theme} prop:disabled={locked} on:click={run}>Count: {count}</button>"#,
        )
        .unwrap();
        let Node::Element(button) = &template.nodes[0] else {
            panic!("expected button");
        };
        assert_eq!(button.attributes.len(), 4);
        assert!(matches!(
            button.attributes[0].kind,
            AttributeKind::Static(ref value) if value == "save"
        ));
        assert!(matches!(
            button.attributes[1].kind,
            AttributeKind::Dynamic(ref value) if value == "theme"
        ));
        assert!(matches!(
            button.attributes[2].kind,
            AttributeKind::Property(ref value) if value == "locked"
        ));
        assert!(matches!(
            button.attributes[3].kind,
            AttributeKind::Event(ref value) if value == "run"
        ));
        assert!(!button.static_only());
    }

    #[test]
    fn parses_if_and_for_directives() {
        let template =
            parse("{#if visible}<p>{name}</p>{/if}{#for item in items}<li>{item}</li>{/for}")
                .unwrap();
        assert_eq!(template.nodes.len(), 2);
        assert!(matches!(&template.nodes[0], Node::If(value) if value.condition == "visible"));
        assert!(
            matches!(&template.nodes[1], Node::For(value) if value.binding == "item" && value.iterable == "items")
        );
    }

    #[test]
    fn identifies_uppercase_components() {
        let template = parse("<Card title=\"Welcome\"><span>Child</span></Card>").unwrap();
        assert!(
            matches!(&template.nodes[0], Node::Component(component) if component.name == "Card")
        );
    }

    #[test]
    fn reports_mismatched_closing_tag_with_suggestion() {
        let diagnostic = parse("<main><p>Hello</main>").unwrap_err();
        assert!(diagnostic.message.contains("does not match"));
        assert_eq!(diagnostic.span.line, 1);
        assert_eq!(diagnostic.suggestion.as_deref(), Some("use </p>"));
    }

    #[test]
    fn reports_missing_closing_element() {
        let diagnostic = parse("<main>").unwrap_err();
        assert!(diagnostic.message.contains("missing a closing tag"));
        assert_eq!(diagnostic.suggestion.as_deref(), Some("add </main>"));
    }

    #[test]
    fn reports_invalid_attribute() {
        let diagnostic = parse("<input disabled>").unwrap_err();
        assert!(diagnostic.message.contains("missing '='"));
        assert!(diagnostic.suggestion.is_some());
    }

    #[test]
    fn reports_unknown_directive() {
        let diagnostic = parse("{#unless ready}<p>No</p>{/unless}").unwrap_err();
        assert!(diagnostic.message.contains("unknown directive"));
        assert!(
            diagnostic
                .suggestion
                .as_deref()
                .is_some_and(|value| value.contains("{#if"))
        );
    }

    #[test]
    fn reports_location_on_later_line() {
        let diagnostic = parse("<main>\n<input disabled>\n</main>").unwrap_err();
        assert_eq!(diagnostic.span.line, 2);
        assert_eq!(diagnostic.span.column, 8);
    }

    #[test]
    fn expression_braces_may_be_nested() {
        let template = parse("<div>{items.get(|item| item.name)}</div>").unwrap();
        let Node::Element(element) = &template.nodes[0] else {
            panic!("expected div");
        };
        assert!(
            matches!(&element.children[0], Node::Expression(expression) if expression.value.contains("item.name"))
        );
    }
}
