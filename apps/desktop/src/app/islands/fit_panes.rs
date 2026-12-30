//! Flow's own switches in Settings. The fitted sizing is `ghostex_islands_core`'s.

use ghostex_settings_catalog::{FLOW_FIT_PANES, FLOW_TITLE_BAR};
use serde_json::Value;

use crate::shared_settings;

pub(super) fn fit_panes_on() -> bool {
    switch_on(FLOW_FIT_PANES)
}

/// Settings > Flow > Title bar above the panes.
pub(super) fn title_bar_on() -> bool {
    switch_on(FLOW_TITLE_BAR)
}

fn switch_on(key: &str) -> bool {
    let settings = shared_settings::shared_sidebar_settings_snapshot();
    settings.object().get(key).and_then(Value::as_bool) == Some(true)
}
