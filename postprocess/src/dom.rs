use ego_tree::NodeId;
use html5ever::{Attribute, LocalName, QualName, ns};
use scraper::{Html, Node, node::Element};

pub fn attribute(document: &Html, id: NodeId, name: &str) -> Option<String> {
    let element = document.tree.get(id)?.value().as_element()?;
    element
        .attrs
        .iter()
        .find(|(attr, _)| attr.local.to_string() == name)
        .map(|(_, value)| value.to_string())
}

pub fn set_attribute(document: &mut Html, id: NodeId, name: &str, value: &str) {
    let Some(mut node) = document.tree.get_mut(id) else {
        return;
    };
    let Node::Element(element) = node.value() else {
        return;
    };

    element
        .attrs
        .retain(|(attr, _)| attr.local.to_string() != name);
    element.attrs.push((
        QualName::new(None, ns!(), LocalName::from(name)),
        value.into(),
    ));
    element.attrs.sort_unstable_by(|lhs, rhs| lhs.0.cmp(&rhs.0));
}

pub fn remove_attribute(document: &mut Html, id: NodeId, name: &str) {
    let Some(mut node) = document.tree.get_mut(id) else {
        return;
    };
    if let Node::Element(element) = node.value() {
        element
            .attrs
            .retain(|(attr, _)| attr.local.to_string() != name);
    }
}

pub fn element(name: &str, attrs: &[(&str, &str)]) -> Node {
    let name = QualName::new(None, ns!(html), LocalName::from(name));
    let attrs = attrs
        .iter()
        .map(|(key, value)| Attribute {
            name: QualName::new(None, ns!(), LocalName::from(*key)),
            value: (*value).into(),
        })
        .collect();
    Node::Element(Element::new(name, attrs))
}

pub fn append_fragment(target: &mut Html, parent: NodeId, fragment: Html) {
    let fragment_root = target.tree.extend_tree(fragment.tree).id();
    if let Some(mut parent) = target.tree.get_mut(parent) {
        parent.reparent_from_id_append(fragment_root);
    }
}
