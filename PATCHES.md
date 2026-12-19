# Chat's patches to GPUI Kit

This is blackmann/gpui-kit, a fork of longbridge/gpui-kit, used by chat as a
submodule (`vendor/gpui-kit`) on the `chat` branch. Chat patches `gpui-base`,
`gpui-component`, `gpui-component-macros` and `gpui-kit-assets` in from here
through `[patch.crates-io]`. Each patch is a commit on top of the release tag
(`git log v1.0.0..chat`), and changes in code are marked `(chat)`. To upgrade,
rebase `chat` onto the new tag:

```sh
git fetch upstream --tags
git rebase --onto vX.Y.Z vOLD chat
```

## Each crate names its workspace root

`workspace = "../.."` in the `[package]` of base, component, component-macros,
assets and kit. A checkout nested inside another workspace (a submodule)
otherwise inherits `workspace = true` fields from that outer workspace.

## The code editor: elements an app draws in and around the text

`crates/base/src/input/editor/app_elements.rs`, set on an `EditorState`:

- `set_gutter_slots(outer, inner)`: a slot outermost in the gutter and one
  between the gutter's columns and the text, each a `GutterSlot` (a width and
  an element per visible line, told the line and whether the cursor is on it);
- `set_spacer_renderer`: an element filling the spacer rows above a line,
  gutter included. The rows are the editor's own spacers, from a
  `SpacerProvider`, so the cursor, hit-testing and scrolling account for them;
- `set_line_end`: an element after the end of one line's text;
- `scroll_to_row(row, center)`.

The setters don't notify: the app sets them on every render. In
`base/element.rs` the gutter is wider by the slots (`LastLayout::app_slot_widths`,
counted in `gutter_column`), `layout_app_elements` lays the elements out in
prepaint, and paint draws them (the line end with the text, the rest over the
gutter).

What 1.0 does itself, chat uses as is: line backgrounds
(`LineDecorationProvider`), text styles over byte ranges
(`TextDecorationCollection`), and `hit_test`, which the app uses to see presses
over the text before the editor does.

## The editor's find bar floats over its corner

`crates/component/src/input/search.rs` and `input.rs`: a small bar over the
editor's top right corner, drawn after the text so it's above it, in place of a
strip across the top that covers the first line. It has the `search-panel`
debug selector chat's tests look for.

## No longer patched

- The webview (dropped from gpui-component 1.0): chat keeps its own copy, with
  its changes, in `src/workspace/webview.rs`.
- `actions` being public: chat uses `gpui_base::actions`.
- Query predicates reading the wrong text in the highlighter: 1.0 rewrote its
  `TextProvider`, which reads the node's own bytes.
