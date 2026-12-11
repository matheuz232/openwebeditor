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

## Scope note

The current Slint screen is a visual foundation. The property inspector, asset library, viewport sizing, drag-and-drop, selection, resizing, and full theme switching still need their corresponding application logic before they can be considered complete.
