# OpenWeb Editor — Design System

This document defines the visual language for the desktop application.

## Direction

A focused, professional creative tool: dark graphite surfaces, restrained indigo accents, clear hierarchy, compact controls, and generous canvas space. The interface should feel closer to a professional creative suite than a generic settings window.

## Foundations

- **Primary font:** system UI sans-serif fallback. Bundle a redistributable font only after its license and packaging are verified.
- **Dark theme:** `themes/midnight.json`.
- **Light theme:** `themes/daylight.json`.
- **Icon assets:** `assets/icons/` (SVG, 24 × 24 viewBox, stroke-based).
- **Motion:** 120 ms for feedback, 180 ms for ordinary transitions, 260 ms for larger panel transitions.
- **Corner radii:** 6 px small, 9 px medium, 12 px large.

## Layout

1. Application bar: product identity, project name, save and export actions.
2. Left tool rail: element creation and asset libraries.
3. Center canvas: primary work surface and viewport controls.
4. Right inspector: selected element properties.
5. Bottom status bar: local state and application status.

## Interaction principles

- Use motion to explain state changes, not as decoration.
- Keep important actions visible and label icon-only actions with tooltips when supported.
- Provide clear empty, selected, disabled, loading, success, and error states.
- Preserve keyboard access and visible focus states as interactive controls are implemented.
- Respect operating-system reduced-motion preferences when supported by the target Slint version.

## Animation inventory

- Inspector collapse/expand: 180 ms width transition.
- Hover/pressed feedback: target 120 ms.
- Dialog and popover transitions: target 180 ms.
- Canvas selection and resize feedback: target 120 ms.
- Avoid continuous decorative motion in the editing workspace.

## Functional UI currently wired

- The left palette inserts ten element types and supports internal drag-and-drop into the canvas.
- The layer list selects, duplicates, deletes, and reorders elements; canvas touch areas support one-step drag reordering.
- The asset panel lists imported files and inserts reusable images into the active page.
- The canvas previews content, images, text color, background, typography, padding, margin, radius, and configured widths.
- The inspector edits names, content, links, typography, colors, spacing, dimensions, and visibility.
- Page creation, deletion, selection, and renaming are connected to the project model.
- Desktop, Tablet, and Mobile controls change the preview viewport width.
- Dark/light theme state is stored in the project and updates the main workspace surfaces.
- CSS and JavaScript editor fields are included in the project export.
- Local declarative plugins can add element presets or append project CSS/JavaScript.

## Known boundaries before first compile

Direct mouse resize handles, freeform positioning, native external-file drag-and-drop, keyboard shortcuts, and advanced breakpoint-specific layout controls are not complete yet. Images can be imported with the native file picker; internal palette drag-and-drop is implemented. The first build and UI validation are still pending.
