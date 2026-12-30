//! Settings > Flow > Fit all panes in the window. The sizing is `ghostex_islands_core`'s.

use ghostex_settings_catalog::FLOW_FIT_PANES;
use serde_json::Value;

use crate::shared_settings;

pub(super) fn fit_panes_on() -> bool {
    let settings = shared_settings::shared_sidebar_settings_snapshot();
    settings
        .object()
        .get(FLOW_FIT_PANES)
        .and_then(Value::as_bool)
        == Some(true)
}
