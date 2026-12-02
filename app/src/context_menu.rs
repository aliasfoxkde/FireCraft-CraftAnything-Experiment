// Foundation types for Phase 4 radial/list context menu; wired into canvas_context_menu() in the next slice.
#![allow(dead_code)]

//! Shared context-menu action model and radial/list presentation state.
//!
//! Both the default radial wheel and the fallback list renderer consume
//! `ContextActionModel` so commands are never duplicated.

/// Presentation style for the canvas context menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ContextMenuStyle {
    #[default]
    Radial,
    List,
}

/// Detail density for the radial context menu.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum RadialDetailLevel {
    Compact,
    #[default]
    Standard,
    Advanced,
}

/// A single selection/tool-aware action in the shared context menu model.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ContextAction {
    pub id: &'static str,
    pub label: &'static str,
    pub enabled: bool,
}

/// Builds the selection-aware context action list shared by radial and list views.
#[must_use]
pub fn build_context_actions(has_selection: bool, can_paste: bool) -> Vec<ContextAction> {
    vec![
        ContextAction {
            id: "cut",
            label: "Cut",
            enabled: has_selection,
        },
        ContextAction {
            id: "copy",
            label: "Copy",
            enabled: has_selection,
        },
        ContextAction {
            id: "paste",
            label: "Paste",
            enabled: can_paste,
        },
        ContextAction {
            id: "duplicate",
            label: "Duplicate",
            enabled: has_selection,
        },
        ContextAction {
            id: "delete",
            label: "Delete",
            enabled: has_selection,
        },
        ContextAction {
            id: "fit_in_window",
            label: "Fit in Window",
            enabled: true,
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_context_actions_reflect_selection_state() {
        let empty = build_context_actions(false, false);
        assert!(!empty.iter().find(|a| a.id == "copy").unwrap().enabled);
        assert!(
            empty
                .iter()
                .find(|a| a.id == "fit_in_window")
                .unwrap()
                .enabled
        );

        let selected = build_context_actions(true, true);
        assert!(selected.iter().find(|a| a.id == "copy").unwrap().enabled);
        assert!(selected.iter().find(|a| a.id == "paste").unwrap().enabled);
    }
}
