//! (chat) Elements an app draws in and around a code editor's text, without
//! the editor knowing what they mean:
//!
//! - gutter slots: one outermost in the gutter, one between the gutter's
//!   columns and the text, each an element the app builds per visible line;
//! - an element drawn in the spacer rows above a line (a diff's removed
//!   lines, say), spanning the editor's width, gutter included. The rows
//!   themselves are the editor's spacers, from a [`super::SpacerProvider`];
//! - an element after the end of one line's text (blame, say).
//!
//! The elements are laid out in the editor's prepaint and painted with it, so
//! they scroll with the text and take clicks in the same frame.
use std::rc::Rc;

use gpui::{AnyElement, App, Context, Pixels, Window, px};

use super::{EditorMode, InputBaseState};

/// Builds a gutter slot's element for a line, or nothing.
pub type GutterBuilder = Rc<dyn Fn(GutterRow, &mut Window, &mut App) -> Option<AnyElement>>;
/// Builds what's drawn in a line's spacer rows, or after its end.
pub type RowBuilder = Rc<dyn Fn(BlockRow, &mut Window, &mut App) -> AnyElement>;

/// What a gutter builder is told about the line it builds for.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct GutterRow {
    /// The buffer line, 0-based.
    pub row: usize,
    /// The line the cursor is on.
    pub current: bool,
}

/// What a row builder is told.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub struct BlockRow {
    /// The buffer line, 0-based.
    pub row: usize,
    /// How far right of the element's left edge the text column begins, so
    /// spacer rows can line their own text up with the editor's.
    pub text_left: Pixels,
    pub line_height: Pixels,
}

/// A gutter slot: its width, and what it draws per line.
#[derive(Clone)]
pub struct GutterSlot {
    width: Pixels,
    build: GutterBuilder,
}

impl GutterSlot {
    /// A slot `width` wide, drawing what `build` returns for each line.
    pub fn new(width: Pixels, build: GutterBuilder) -> Self {
        Self { width, build }
    }

    /// The slot's width.
    pub fn width(&self) -> Pixels {
        self.width
    }

    pub(crate) fn build(&self, row: GutterRow, window: &mut Window, cx: &mut App) -> Option<AnyElement> {
        (self.build)(row, window, cx)
    }
}

#[derive(Clone, Default)]
pub(crate) struct AppElements {
    /// The outermost slot of the gutter.
    pub(crate) outer: Option<GutterSlot>,
    /// The slot between the gutter's columns and the text.
    pub(crate) inner: Option<GutterSlot>,
    /// What's drawn in the spacer rows above a line.
    pub(crate) spacer: Option<RowBuilder>,
    /// The line with an element after its end, and what draws it.
    pub(crate) line_end: Option<(usize, RowBuilder)>,
}

impl AppElements {
    /// The widths of the outer and inner gutter slots.
    pub(crate) fn slot_widths(&self) -> (Pixels, Pixels) {
        let width = |slot: &Option<GutterSlot>| slot.as_ref().map_or(px(0.), |s| s.width);
        (width(&self.outer), width(&self.inner))
    }
}

impl InputBaseState<EditorMode> {
    /// Set the gutter's outermost slot and the slot between its columns and
    /// the text; `None` takes a slot away.
    ///
    /// Like the other app elements, it's read at the next layout and doesn't
    /// notify, so an app can set them on every render of its own.
    pub fn set_gutter_slots(&mut self, outer: Option<GutterSlot>, inner: Option<GutterSlot>) {
        self.app_elements.outer = outer;
        self.app_elements.inner = inner;
    }

    /// Set what's drawn in the spacer rows above a line, or `None` for only
    /// their background.
    pub fn set_spacer_renderer(&mut self, render: Option<RowBuilder>) {
        self.app_elements.spacer = render;
    }

    /// Set an element after the end of a line's text, or `None` for none.
    pub fn set_line_end(&mut self, line_end: Option<(usize, RowBuilder)>) {
        self.app_elements.line_end = line_end;
    }

    /// Scroll buffer line `row` into view: centered, or a few rows below the
    /// top. False before the editor has been laid out.
    pub fn scroll_to_row(&mut self, row: usize, center: bool, cx: &mut Context<Self>) -> bool {
        let Some(last_layout) = self.last_layout.as_ref() else {
            return false;
        };
        let line_height = last_layout.line_height;
        let display_row = self.display_map.buffer_line_to_display_row(row);
        let (above, _) = self.display_map.spacer_rows_beside(row);
        let y = line_height * (display_row + above) as f32;
        let height = self.input_bounds.size.height;
        let top = if center { y - (height - line_height) / 2. } else { y - line_height * 3. };
        let mut offset = self.scroll_offset();
        offset.y = (-top).min(px(0.));
        self.set_scroll_offset(offset, cx);
        true
    }
}
