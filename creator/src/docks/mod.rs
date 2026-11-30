pub mod authoring;
pub mod blocks;
pub mod code;
pub mod code_undo;
pub mod console;
pub mod data;
pub mod data_editor;
pub mod data_undo;
#[cfg(feature = "native-ui")]
pub(crate) mod graph_edit;
pub mod help;
pub mod iso_paint;
pub mod log;
pub mod palette;
pub mod particle_preview;
pub mod prefab_nodes;
pub mod prefabs_editor;
pub mod rules_editor;
pub mod text_play;
pub mod tilemap;
pub mod tiles;
pub mod tiles_editor;
pub mod tiles_editor_undo;

pub use crate::prelude::*;
use rusterix::prelude::EldrinDebugModule;

#[derive(Clone, Copy, PartialEq)]
pub enum DockDefaultState {
    Minimized,
    Maximized,
}

#[derive(Clone, Copy, PartialEq)]
pub enum DockMaximizedState {
    Maximized,
    Editor,
}

#[allow(unused)]
pub trait Dock: Send + Sync {
    #[cfg(feature = "native-ui")]
    fn nodes_dock(&mut self) -> Option<&mut nodes::NodesDock> {
        None
    }

    fn new() -> Self
    where
        Self: Sized;

    fn setup(&mut self, ctx: &mut TheContext) -> TheCanvas;

    #[cfg(all(feature = "native-ui", not(target_arch = "wasm32")))]
    fn prefab_editor_dock(&mut self) -> Option<&mut prefabs_editor::PrefabsEditorDock> {
        None
    }


    fn activate(
        &mut self,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &Project,
        server_ctx: &mut CreatorContext,
    ) {
    }

    fn minimized(&mut self, ui: &mut TheUI, ctx: &mut TheContext) {}

    fn supports_actions(&self) -> bool {
        true
    }

    fn default_state(&self) -> DockDefaultState {
        DockDefaultState::Minimized
    }

    fn maximized_state(&self) -> DockMaximizedState {
        DockMaximizedState::Maximized
    }

    /// Dock supports an import operation from JSON.
    fn import(
        &mut self,
        content: String,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &mut Project,
        server_ctx: &mut CreatorContext,
    ) {
    }

    /// Dock supports an export operation to JSON.
    fn export(&self) -> Option<String> {
        None
    }

    fn handle_event(
        &mut self,
        event: &TheEvent,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &mut Project,
        server_ctx: &mut CreatorContext,
    ) -> bool {
        false
    }

    fn prepare_native_view_input(
        &mut self,
        _ui: &mut TheUI,
        _ctx: &mut TheContext,
        _project: &mut Project,
        _server: &mut CreatorContext,
    ) -> bool {
        false
    }
    fn cancel_native_view_gesture(
        &mut self,
        _owner: ProjectContext,
        _ui: &mut TheUI,
        _ctx: &mut TheContext,
        _project: &mut Project,
        _server: &mut CreatorContext,
    ) -> bool {
        false
    }
    /// Apply completed background work owned by this dock. This is polled by
    /// Creator independently of UI event routing so a worker result cannot be
    /// lost when the visible tool/dock changes while it is rendering.
    fn poll_background(
        &mut self,
        _ui: &mut TheUI,
        _ctx: &mut TheContext,
        _project: &mut Project,
        _server_ctx: &mut CreatorContext,
    ) -> bool {
        false
    }

    /// Apply completed authoring drafts before Save, Play or owner transitions.
    /// Errors preserve the current authoring view instead of silently dropping
    /// invalid source. No implementation may initialize a renderer for this.
    fn commit_pending_edits(
        &mut self,
        _ctx: &mut TheContext,
        _project: &mut Project,
        _jobs: &CreatorJobs,
        _reference: &CreatorReference,
        creator_history: &CreatorHistory,
    ) -> Result<bool, String> {
        Ok(false)
    }

    /// Returns true if this dock supports internal undo / redo.
    fn supports_undo(&self) -> bool {
        false
    }

    /// Returns true if this dock has unsaved changes in its undo stack.
    fn has_changes(&self) -> bool {
        false
    }

    /// Mark dock-local undo state as saved.
    fn mark_saved(&mut self) {}

    /// Clear project-bound selections, previews, and undo history before a
    /// different project tab becomes active.
    fn reset_for_project_switch(&mut self) {}

    /// If the dock supports undo, set its current state to the UI.
    fn set_undo_state_to_ui(&self, ctx: &mut TheContext) {}

    /// Undo an action in the current dock
    fn undo(
        &mut self,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &mut Project,
        server_ctx: &mut CreatorContext,
    ) {
    }

    /// Redo an action in the current dock
    fn redo(
        &mut self,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &mut Project,
        server_ctx: &mut CreatorContext,
    ) {
    }

    /// Returns the custom editor tools for this dock.
    /// If None, no custom tools are available.
    fn editor_tools(&self) -> Option<Vec<Box<dyn EditorTool>>> {
        None
    }

    /// Publish immutable source-asset paint for a migrated minimap preview.
    /// None selects the common native map overview or an explicitly empty view.
    /// CPU draw_minimap remains an opt-in reference path.
    #[cfg(feature = "native-ui")]
    fn native_minimap_source(
        &self,
        size: Vec2<i32>,
        project: &Project,
        server_ctx: &CreatorContext,
        sources: &mut crate::minimap::native::Sources,
    ) -> Option<
        std::sync::Arc<dyn theframework::theui::thewidget::therenderview::RenderViewPaintSource>,
    > {
        None
    }

    /// Draw custom minimap content when this dock is active.
    /// Returns true if the dock drew custom content (minimap should not draw default content).
    /// Returns false to let the default minimap drawing proceed.
    #[cfg(any(not(feature = "native-ui"), test))]
    fn draw_minimap(
        &self,
        buffer: &mut TheRGBABuffer,
        project: &Project,
        ctx: &mut TheContext,
        server_ctx: &CreatorContext,
    ) -> bool {
        false
    }

    /// Returns true if this dock animates minimap content (requires soft updates each tick).
    fn supports_minimap_animation(&self) -> bool {
        false
    }

    /// Apply a live Eldrin source debug overlay to the visible dock, if supported.
    fn apply_eldrin_debug_data(
        &mut self,
        ui: &mut TheUI,
        ctx: &mut TheContext,
        project: &Project,
        server_ctx: &CreatorContext,
        debug: &EldrinDebugModule,
    ) {
    }
}

pub mod nodes;
