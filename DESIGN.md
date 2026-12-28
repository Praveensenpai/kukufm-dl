# DESIGN.md: ArtCraft Brutalist Dark

Source: `storytold/artcraft` (`frontend/apps/artcraft/app/src/styles/base.css` and `tailwind.css`).

All UI screens, components, borders, buttons, inputs, progress bars, and typography in `kukufm-dl` use these exact tokens.

## 1. Palette

| Token | Value | Usage |
| :--- | :--- | :--- |
| `--st-bg` | `#121316` | Main application canvas / content stage |
| `--st-panel` | `#101014` | Header bar, sidebars, inspector panels, modals, show card |
| `--st-sunken` | `#060607` | Text inputs, progress tracks, log wells, empty wells |
| `--st-controls` | `#1E1F22` | Secondary control surfaces, badges, cards |
| `--st-border` | `rgba(255, 255, 255, 0.15)` | Default `1px` hairline borders and dividers |
| `--st-border-hover` | `rgba(255, 255, 255, 0.25)` | Hover `1px` hairline border on controls |
| `--st-control-bg` | `rgba(255, 255, 255, 0.05)` | Idle `.filter-tab` and ghost button background |
| `--st-control-bg-hover` | `rgba(255, 255, 255, 0.07)` | Hover `.filter-tab` and ghost button background |
| `--st-control-disabled-bg` | `rgba(255, 255, 255, 0.03)` | Disabled control fill |
| `--st-fg` | `#F2F1EE` | Primary foreground text |
| `--st-fg-secondary` | `rgba(255, 255, 255, 0.70)` | Secondary text and idle tab labels |
| `--st-fg-muted` | `#A3A3A3` | Muted metadata, captions, placeholders |
| `--st-fg-disabled` | `rgba(255, 255, 255, 0.30)` | Disabled text |
| `--st-primary` | `#2D81FF` | Primary CTA fill, progress bar fill, text selection |
| `--st-primary-hover` | `#408EFF` | Hover state for primary CTA |
| `--st-ring` | `#74AAFF` | Focus border/ring |
| `--st-active-bg` | `#FFFFFF` | Active `.filter-tab` fill |
| `--st-active-fg` | `#000000` | Active `.filter-tab` text |
| `--st-destructive` | `#D92626` | Stop / error state accent |
| `--st-destructive-hover` | `#E03E3E` | Hover state for destructive button |
| `--st-success` | `#3FB950` | Minimal semantic indicator (FFmpeg OK, Completed) |
| `--st-warning` | `#D29922` | Minimal semantic indicator (Queued / Missing warning) |
| `--st-scrollbar-track` | `#0B0B0C` | Scrollbar track |
| `--st-scrollbar-thumb` | `#2C2C2F` | Scrollbar thumb |

## 2. Geometry & Borders

- **Large surfaces** (panels, modals, tables, media/cover tiles, dividers, passive containers): `0px` square corners, `1px` `rgba(255, 255, 255, 0.15)` hairline border.
- **Interactive controls** (buttons, `.filter-tab`, text inputs, selects, steppers): `3px` corner radius, `1px` border.
- **Shadows**: None. Hierarchy is communicated strictly through surface value (`#060607` < `#101014` < `#121316` < `#1E1F22`) and `1px` white/15 hairlines.

## 3. Buttons & Tabs

- **`.filter-tab` (idle)**: `3px` radius, `1px` `rgba(255, 255, 255, 0.15)` border, `rgba(255, 255, 255, 0.05)` fill, `rgba(255, 255, 255, 0.70)` uppercase mono text (`11px`, Semibold).
- **`.filter-tab` (hover)**: `1px` `rgba(255, 255, 255, 0.25)` border, `rgba(255, 255, 255, 0.07)` fill, `#FFFFFF` text.
- **`.filter-tab.active`**: `1px` `#FFFFFF` border, `#FFFFFF` fill, `#000000` text.
- **`.filter-tab:disabled`**: transparent border, `rgba(255, 255, 255, 0.03)` fill, `rgba(255, 255, 255, 0.30)` text.
- **Primary CTA**: `3px` radius, `1px` `#2D81FF` border, `#2D81FF` fill, `#FFFFFF` text.
- **Destructive CTA**: `3px` radius, `1px` `#D92626` border, `#D92626` fill, `#FFFFFF` text.
- **Secondary button**: `3px` radius, `1px` `rgba(255, 255, 255, 0.15)` border, `#1E1F22` fill, `#F2F1EE` text; hover raises border to `rgba(255, 255, 255, 0.25)` and fills `#28292D`.

## 4. Typography & Icons

- **Display / Headings**: Bundled `Archivo Display` (`wght=620`, `wdth=118%`, `assets/fonts/Archivo-Display.ttf`) for brand title, show title, and empty-state heading; `Archivo SemiBold` (`assets/fonts/Archivo-SemiBold.ttf`) for card/panel headings.
- **Body**: Bundled `Archivo Regular` (`assets/fonts/Archivo-Regular.ttf`, default app font, `13px`–`14px`), `#F2F1EE`.
- **Micro-labels (`.hud-label`)**: Bundled `Geist Mono Medium` (`assets/fonts/GeistMono-Medium.ttf`), uppercase, `11px`, `#A3A3A3`.
- **Active tabs / primary CTAs**: Bundled `Geist Mono Bold` (`assets/fonts/GeistMono-Bold.ttf`).
- **Data / logs / counters**: Bundled `Geist Mono Regular` (`assets/fonts/GeistMono-Regular.ttf`), `11px`–`12px`.
- **Icons**: Bundled Lucide SVGs (`assets/icons/*.svg`), rendered monochrome and tinted to palette tokens (`13px`–`18px`, `28px` empty state). Zero Unicode emojis.

## 5. Layout Rules

- Flat split-pane desktop layout with `1px` hairline structural dividers (`0px` radius).
- Generous inner padding (`12px`–`20px`), compact row density (`8px`–`12px` gaps).
- Zero emojis in the UI. Use crisp vector text badges or minimal monospace indicators.
