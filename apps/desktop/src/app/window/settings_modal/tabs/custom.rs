//! Settings > Custom: the switches this build adds (the rows are in
//! packages/settings-catalog/src/pages/custom.rs).
use super::super::catalog::settings_catalog;
use super::super::fields::{
    FieldStates, RowSpec, SettingsPage, reset_key, settings_section, toggle_field_with,
};
use super::super::model::SettingsTabId;
use super::super::page::{PageBlock, settings_page};
use super::super::rail::{rail_pages, render_no_matches};
use super::super::search::should_show_setting;
use super::super::store::SettingsStore;
use ghostex_settings_catalog::{
    CUSTOM_PAGE, FLOW_FIT_PANES, FLOW_LONE_TAB, FLOW_TITLE_BAR, SHORT_RAIL,
};
use gpui::{AnyView, App, AppContext as _, Context, Entity, IntoElement, Render, Window};
use serde_json::json;

const TAB: SettingsTabId = SettingsTabId::Custom;

/// The keys of this page's rows. A switch added to the catalog page needs its key here too.
const KEYS: [&str; 6] = [
    SHORT_RAIL,
    FLOW_FIT_PANES,
    FLOW_TITLE_BAR,
    FLOW_LONE_TAB,
    "chiefHidden",
    "coordinatorPillHidden",
];

pub(crate) fn custom_tab_view(store: &Entity<SettingsStore>, cx: &mut App) -> AnyView {
    cx.new(|cx| CustomTab::new(store.clone(), cx)).into()
}

pub(crate) struct CustomTab {
    store: Entity<SettingsStore>,
    fields: FieldStates,
}

impl SettingsPage for CustomTab {
    fn settings_store(&self) -> &Entity<SettingsStore> {
        &self.store
    }

    fn field_states(&mut self) -> &mut FieldStates {
        &mut self.fields
    }
}

impl CustomTab {
    fn new(store: Entity<SettingsStore>, cx: &mut Context<Self>) -> Self {
        cx.observe(&store, |_, _, cx| cx.notify()).detach();
        Self {
            store,
            fields: FieldStates::default(),
        }
    }
}

impl Render for CustomTab {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (p, values, search) = {
            let store = self.store.read(cx);
            (store.palette(), store.values(), store.tab_search(TAB))
        };
        let mut blocks: Vec<PageBlock> = Vec::new();
        let sections = settings_catalog()
            .extra_tab(CUSTOM_PAGE)
            .map(|tab| tab.sections.as_slice())
            .unwrap_or_default();
        for section in sections {
            let found = search.section(&section.id);
            let mut rows = Vec::new();
            for row in &section.settings {
                let Some(key) = KEYS.into_iter().find(|key| *key == row.key) else {
                    continue;
                };
                if (key == FLOW_TITLE_BAR && !cfg!(target_os = "macos"))
                    || !should_show_setting(&found, key, None)
                {
                    continue;
                }
                let spec = RowSpec::new(row.title.clone())
                    .description(row.subtitle.clone())
                    .keyed(&values, key);
                rows.push(toggle_field_with(
                    &p,
                    key,
                    spec,
                    self.store.read(cx).bool(key),
                    Some(reset_key::<Self>(key)),
                    move |page: &mut Self, next, _window, cx| {
                        page.store
                            .update(cx, |store, cx| store.update_setting(key, json!(next), cx));
                    },
                    cx,
                ));
            }
            blocks.extend(
                settings_section(&p, &section.title, None, None, rows)
                    .map(|block| PageBlock::section(&section.id, block)),
            );
        }
        if blocks.is_empty() {
            let store = self.store.clone();
            let matching: Vec<SettingsTabId> = rail_pages(self.store.read(cx))
                .into_iter()
                .map(|page| page.tab)
                .collect();
            blocks.push(PageBlock::plain(render_no_matches(
                &p,
                TAB,
                &matching,
                move |tab, _, cx| store.update(cx, |store, cx| store.set_active_tab(tab, cx)),
            )));
        }
        settings_page(&self.store, TAB, &p, blocks, cx)
    }
}
