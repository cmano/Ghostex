//! Flow's own switches in Settings. The fitted sizing is `ghostex_islands_core`'s.

use ghostex_settings_catalog::{FLOW_FIT_PANES, FLOW_LONE_TAB, FLOW_TITLE_BAR};
use serde_json::Value;

use crate::shared_settings;

pub(super) fn fit_panes_on() -> bool {
    switch_on(FLOW_FIT_PANES)
}

/// Settings > Custom > Tab on a lone chat.
pub(super) fn lone_tab_on() -> bool {
    switch_on(FLOW_LONE_TAB)
}

/// Settings > Custom > Title bar above the panes.
pub(super) fn title_bar_on() -> bool {
    switch_on(FLOW_TITLE_BAR)
}

/// This build's switches are on until turned off.
fn switch_on(key: &str) -> bool {
    let settings = shared_settings::shared_sidebar_settings_snapshot();
    settings.object().get(key).and_then(Value::as_bool) != Some(false)
}
