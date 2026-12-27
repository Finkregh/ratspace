//! IDs for panes are scoped to a host and a live session. Reconnects must
//! check generation before reusing IDs, even when the session name matches.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Workspace {
    pub host: String,
    pub generation: String,
    pub session: String,
    pub tabs: Vec<Tab>,
    pub panes: Vec<Pane>,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Tab {
    pub id: String,
    pub number: String,
    pub layout: String,
    pub panes: Vec<u64>,
}
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub width: u16,
    pub height: u16,
}
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Pane {
    pub id: u64,
    pub title: String,
    pub component: Option<String>,
    pub graphical: bool,
    pub sources: Vec<u64>,
    pub area: Area,
    pub space: Option<Area>,
    pub floating: bool,
    pub statuses: String,
    #[serde(default)]
    pub ports: String,
    #[serde(default)]
    pub approval: Option<(u64, String)>,
}
