---
name: app-design
description: >-
  Pinned design system for this project from storytold/artcraft (brutalist dark). Mandatory for all
  UI components, pages, and style edits so every screen stays visually identical.
---

# Pinned App Design: artcraft

Source: `storytold/artcraft` (`frontend/apps/artcraft/app/src/styles/base.css` and `tailwind.css`).

Always read `DESIGN.md` and use these exact tokens for every component, screen, and layout:

- Surfaces: canvas `#121316`, panel `#101014`, sunken `#060607`, controls `#1E1F22`.
- Borders: `1px` `rgba(255, 255, 255, 0.15)` (`0.25` hover). Focus ring `#74AAFF`.
- Active tab: `#FFFFFF` background, `#000000` text, `#FFFFFF` border.
- Primary CTA: `#2D81FF`, Destructive: `#D92626`.
- Text: primary `#F2F1EE`, secondary `rgba(255, 255, 255, 0.70)`, muted `#A3A3A3`, disabled `rgba(255, 255, 255, 0.30)`.
- Radii: `0px` square on panels, modals, tables, media tiles; `3px` on interactive controls (buttons, tabs, inputs, selects).
- Shadows: none.
- Fonts (bundled in `assets/fonts/`): `Archivo Display` (expanded headings), `Archivo` Regular/SemiBold (body & card headings), `Geist Mono` Regular/Medium/Bold (HUD labels, tabs, buttons, badges, logs).
- Icons (bundled in `assets/icons/`): Lucide SVGs tinted to palette tokens. Zero emojis in UI.
