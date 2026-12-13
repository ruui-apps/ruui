//! Need to consider if there are a lot of widgets how to lay this out, will probably create modules grouping by type e.g. Layout and such.
//! Also, how this will interact with the bridge, if we need to make a registry of some sorts, possible controlled by macros or a build tool.
use thiserror::Error;

// TODO look if there is a better way to handle or generate this. Would be great if we could allow
//   expansion plugins for others to make components easier.
pub enum WidgetKind {
    Window,
    Column,
    Row,
    Text,
    Button,
    ScrollView,
}

// Everything is a node at its core
pub struct Node {
    // Will be needed to communicate to the bridge as to what kind it is at least
    pub(crate) kind: WidgetKind,
    pub(crate) children: Vec<Node>,
}

#[derive(Debug, Error)]
pub enum ValidationError {
    #[error("Invalid parent: {0}")]
    InvalidParent(String),

    #[error("Invalid child: {0}")]
    InvalidChild(String),

    #[error("{0}")]
    Custom(String),
}

// TODO For the other side of the bridge, to avoid trying to go over far too much
//  need to consider how to split components with different events or behaviors rather
//  than having it register all always and send. For now just make it do the initial layout.
pub trait View {
    fn get_kind(&self) -> WidgetKind;
    fn validate(&self, parent: Option<Node>) -> Result<(), ValidationError> {
        Ok(())
    }
}

pub struct Window {
    child: Option<Node>,
}

impl Window {
    pub fn title(&self, title: &str) -> &Window {
        self
    }
}

impl Window {
    pub fn new() -> Self {
        Self {
            child: None
        }
    }
}

impl View for Window {
    fn get_kind(&self) -> WidgetKind {
        WidgetKind::Window
    }
}