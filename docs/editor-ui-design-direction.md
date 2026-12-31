# Animcraft Editor UI — Design Direction

## Goal

Build a modern, minimal, approachable 2D animation workspace inspired by the clarity and tool discoverability of established mobile drawing apps, including ibisPaint, while keeping Animcraft's own visual identity. This is a design reference, not a claim of feature implementation.

## Core principles

- Canvas is the visual focus; chrome stays compact.
- Common actions are visible and recognizable through icons plus short labels/tooltips where space allows.
- Keep drawing controls, layer controls, and animation controls in clearly separated areas.
- Avoid dense settings panels. Show advanced settings only when the selected tool or panel needs them.
- Preserve enough canvas area on phones; adapt panels to available width and orientation.
- Use consistent spacing, rounded surfaces, restrained accent color, and strong contrast.
- Do not imitate ibisPaint branding, icons, or exact screen composition.

## Primary editor workspace

### Top app bar
- Back/projects
- Project name
- Undo and redo
- Save/sync status
- Overflow menu for project settings and export

### Main work area
- Large central canvas with a neutral checkerboard or dark workspace surround.
- Compact tool rail for Brush, Eraser, Selection, Transform, Fill, and Hand/Move.
- Selected tool is clearly highlighted.
- Tool properties appear in a contextual strip/panel: size, opacity, color, and tool-specific options.
- Color control opens a dedicated color picker rather than crowding the canvas.

### Layer panel
- Toggleable panel with layer thumbnails, names, visibility, lock, and add-layer action.
- Keep the active layer visually obvious.
- On narrow portrait screens, open as a bottom sheet; on wider screens, use a side panel.

### Animation timeline
- Toggleable bottom panel with playback, current frame, FPS, frame navigation, and track/layer rows.
- Keep the timeline collapsed when the user is drawing to maximize canvas space.
- Frame cells and keyframes should be introduced progressively; avoid overwhelming first-time users.

## Phone layout

- Portrait: top bar, canvas-first center, compact tool rail, contextual tool options, and collapsible bottom drawer for Layers/Timeline.
- Landscape or tablet: canvas center, tool rail at left, Layers at right, timeline along the bottom.
- Panels must not permanently consume the majority of the canvas area.

## First implementation milestones

1. Replace the diagnostic-first entry experience with an editor workspace shell while retaining diagnostics under a developer/diagnostics destination.
2. Implement visible tool selection and contextual property UI.
3. Connect canvas gestures to the existing Rust raster document APIs.
4. Connect layer panel operations to Rust layer APIs.
5. Add the animation timeline after the drawing workspace is stable.

## Scope boundary

The current raster diagnostic controls are verification UI only. They are not the editor, and button-driven sample operations are not equivalent to touch/stylus drawing. The workspace shell must not advertise Brush, Eraser, layers, undo/redo, or timeline as functional until each action is connected and tested end-to-end.
