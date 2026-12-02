//! Responsive workspace profiles, presentation modes, and viewport
//! classification.
//!
//! Keeps layout policy independent of document data: changing profile,
//! orientation, or presentation never mutates document dimensions,
//! object bounds, or dirty state.

/// Device/viewport workspace profile.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WorkspaceProfile {
    Phone,
    Tablet,
    #[default]
    Desktop,
}

/// Viewport orientation.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Orientation {
    Portrait,
    #[default]
    Landscape,
}

/// Canvas presentation mode.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PresentationMode {
    #[default]
    Standard,
    // Wired in Phase 2 canvas-focused presentation toggle.
    #[allow(dead_code)]
    CanvasFocused,
    Immersive,
}

/// Whether the viewport should auto-fit on resize/orientation or preserve
/// the user's manual zoom/pan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ViewPolicy {
    #[default]
    Fit,
    Manual,
}

/// Observed input capabilities, separate from document/profile state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InputCapability {
    pub has_touch: bool,
    pub has_pen: bool,
    pub has_mouse: bool,
}

/// Snapshot of workspace chrome visibility before entering
/// `CanvasFocused` or `Immersive`, restored verbatim on exit.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorkspaceSnapshot {
    pub show_tools: bool,
    pub show_panels: bool,
    pub show_inspector: bool,
    pub show_toolbar: bool,
    pub presentation: PresentationMode,
}

/// Classifies a logical-point viewport into `(WorkspaceProfile, Orientation)`.
#[must_use]
pub fn classify_viewport(width: f32, height: f32) -> (WorkspaceProfile, Orientation) {
    let orientation = if height > width {
        Orientation::Portrait
    } else {
        Orientation::Landscape
    };
    let short_side = width.min(height);
    let profile = if short_side < 600.0 && width < 768.0 {
        WorkspaceProfile::Phone
    } else if width < 1024.0 {
        WorkspaceProfile::Tablet
    } else {
        WorkspaceProfile::Desktop
    };
    (profile, orientation)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_desktop_tablet_and_phone_viewports() {
        assert_eq!(
            classify_viewport(1360.0, 860.0),
            (WorkspaceProfile::Desktop, Orientation::Landscape)
        );
        assert_eq!(
            classify_viewport(1024.0, 768.0),
            (WorkspaceProfile::Desktop, Orientation::Landscape)
        );
        assert_eq!(
            classify_viewport(768.0, 1024.0),
            (WorkspaceProfile::Tablet, Orientation::Portrait)
        );
        assert_eq!(
            classify_viewport(960.0, 640.0),
            (WorkspaceProfile::Tablet, Orientation::Landscape)
        );
        assert_eq!(
            classify_viewport(390.0, 844.0),
            (WorkspaceProfile::Phone, Orientation::Portrait)
        );
        assert_eq!(
            classify_viewport(844.0, 390.0),
            (WorkspaceProfile::Tablet, Orientation::Landscape)
        );
    }

    #[test]
    fn snapshot_preserves_exact_workspace_visibility() {
        let snap = WorkspaceSnapshot {
            show_tools: true,
            show_panels: false,
            show_inspector: true,
            show_toolbar: false,
            presentation: PresentationMode::Standard,
        };
        let restored = snap;
        assert_eq!(restored, snap);
    }
}
