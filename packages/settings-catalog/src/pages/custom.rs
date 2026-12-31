use crate::rows::{row, section, Page};

/// Settings > Custom: every switch this build adds, on one page, so upstream's pages stay as
/// they are.
pub(crate) fn page() -> Page {
    Page {
        id: super::CUSTOM_PAGE,
        title: "Custom",
        sections: vec![
            section(
                "customLayout",
                "Flow layout",
                vec![
                    row(super::FLOW_FIT_PANES, "Fit all panes in the window", "Panes share the window and never scroll out of view. Double-click a tab to give its pane more room, and again to make them all even."),
                    row(super::FLOW_TITLE_BAR, "Title bar above the panes", "macOS resizes the window on a double click in the top strip. A title bar there keeps your tabs out of it."),
                    row(super::FLOW_LONE_TAB, "Tab on a lone chat", "A chat alone in its pane shows a tab, like a terminal, instead of a header."),
                ],
            ),
            section(
                "customHidden",
                "Hide",
                vec![
                    row(super::SHORT_RAIL, "Short side rail", "Only the icons kept in the rail, and ⋯. No arrow, Flow, Media Gen, Docs, Hey Ghostex or account usage button."),
                    row("chiefHidden", "Hide Ghostex AI", "Take Ghostex AI off the sidebar and Flow. Turn this off to bring it back."),
                    row("coordinatorPillHidden", "Hide the Coordinator button", "Take the Coordinator button off new chats. You can still start a coordinator from the New session and project menus."),
                ],
            ),
        ],
    }
}
