//! The searchable pages other than General, Theme and Hotkeys, in the order Settings lists them.
mod about;
mod accounts;
mod actions;
mod agents;
mod autopilot;
mod background_model;
mod beads;
mod broadcast_mode;
mod browser_use;
mod cloud_boxes;
mod collab;
mod computer_use;
mod connectors;
mod coordinators;
mod custom;
mod debugging;
mod dictation;
mod extensions;
mod flow;
mod freefall;
mod grok_bot;
mod integrations;
mod mac_permissions;
mod media_gen;
mod open_targets;
mod os_integration;
mod permissions;
mod projects;
mod remote;
mod secrets;
mod security;
mod sharing;
mod storage;
mod sync;
mod updates;
mod voice_agent;
mod workspaces;

pub use remote::{devices_page_title, DEVICES_PAGES};

/// The page with the switches this build adds.
pub const CUSTOM_PAGE: &str = "custom";
/// The page with everything that only counts in Ghostex Flow.
pub const FLOW_PAGE: &str = "flow";
/// Whether Flow shows the Back and Forward buttons.
pub const FLOW_BACK_FORWARD: &str = "flowBackForwardButtons";
/// Flow: panes never scroll out of view, and a double click expands one.
pub const FLOW_FIT_PANES: &str = "flowFitPanes";

/// Flow on macOS: a title bar above the panes, so no tab sits where macOS resizes the window.
/// A chat alone in its pane shows a tab instead of a header.
pub const FLOW_LONE_TAB: &str = "flowLoneTab";
/// The left rail shows only what is kept in it, and ⋯.
pub const SHORT_RAIL: &str = "shortRail";
pub const FLOW_TITLE_BAR: &str = "flowTitleBar";
/// Whether the window's own X asks first in Flow while panes are open.
pub const FLOW_ASK_BEFORE_WINDOW_CLOSE: &str = "flowAskBeforeWindowClose";

use crate::rows::Page;
use crate::Platform;

pub fn pages(platform: Platform) -> Vec<Page> {
    vec![
        updates::page(),
        debugging::page(),
        custom::page(),
        about::page(),
        actions::page(),
        broadcast_mode::page(),
        flow::page(platform),
        accounts::page(),
        coordinators::page(),
        permissions::page(),
        autopilot::page(),
        collab::page(),
        agents::page(),
        background_model::page(),
        media_gen::page(),
        integrations::page(),
        browser_use::page(),
        computer_use::page(),
        grok_bot::page(),
        cloud_boxes::page(),
        extensions::page(platform),
        open_targets::page(),
        beads::page(),
        os_integration::page(),
        projects::page(),
        remote::page(),
        sync::page(),
        sharing::page(),
        secrets::page(),
        workspaces::page(),
        connectors::page(),
        dictation::page(),
        voice_agent::page(),
        freefall::page(),
        storage::page(),
        mac_permissions::page(),
    ]
}
