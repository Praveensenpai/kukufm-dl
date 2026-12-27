---
name: opendesignmd
description: >-
  Enforces consistent app and web UI design using opendesignmd.com. Before creating or
  modifying any app or web UI, checks for a pinned DESIGN.md / app-design skill, or
  recommends styles from https://opendesignmd.com/api/designs.json, asks the user to
  choose, and pins the chosen DESIGN.md as a local skill so all future changes match.
---

# `opendesignmd` Skill: Pinned App & Web Design System

Prevents UI hallucination and style drift across edits. Every screen, component, and page follows one pinned `DESIGN.md` sourced from [opendesignmd.com](https://opendesignmd.com).

---

## 1. Mandatory Pre-UI Workflow

Before writing or modifying UI code for any app or web app (HTML/CSS/JS, React, Astro, Next.js, Tauri, Android/Compose, Flutter, etc.):

### Step 1: Check for an Existing Pinned Design
Look for either file in the project root:
- `./DESIGN.md`
- `./.agents/skills/app-design/SKILL.md`

- **If present**: Read it completely BEFORE editing any UI code. Use its exact color hexes, font families, type scale, spacing, radii, shadows, and surface rules. Skip Step 2 unless the user explicitly asks to switch themes.
- **If missing**: Proceed to Step 2 before creating any UI files or components.

### Step 2: Recommend & Ask Using `opendesignmd.com`
Fetch the live catalog:

```bash
curl -fsSL https://opendesignmd.com/api/designs.json
```

Filter entries by matching `category`, `tags`, `mode` (`light`/`dark`), and `description` for the app's domain (for example: `developer-tools`, `productivity`, `media`, `portfolio`, `minimal`, `editorial`).

Present **3 to 5 matching options** (marking the best fit `(Recommended)`) with:
- `slug` and `name`
- `mode` (`light` / `dark`) and `fonts`
- Primary `palette` hexes
- 1-line `description`

Ask the user to pick a `slug` (or provide a custom style) **before writing UI code**.

### Step 3: Pin the Chosen Design as a Project Skill
Once the user picks `<slug>`, download its authoritative specification:

```bash
curl -fsSL "https://opendesignmd.com/designs/<slug>/DESIGN.md" -o DESIGN.md
```

Then create `./.agents/skills/app-design/SKILL.md` containing:

```markdown
---
name: app-design
description: >-
  Pinned design system for this project from opendesignmd (<slug>). Mandatory for all
  UI components, pages, and style edits so every screen stays visually identical.
---

# Pinned App Design: <slug>

Source: https://opendesignmd.com/designs/<slug>/DESIGN.md

Always read `DESIGN.md` and use these exact tokens for every component, screen, and layout:

<full contents of DESIGN.md>
```

---

## 2. Zero-Hallucination UI Rules

1. **Exact Tokens Only**: Never invent off-palette hex colors, random fonts, arbitrary border radii, or generic AI gradients not defined in `DESIGN.md`.
2. **Component Parity**: Match existing spacing, surface elevation, button styles, and typographic hierarchy across all screens.
3. **Single Source of Truth**: If the user requests a visual change, update `DESIGN.md` and `.agents/skills/app-design/SKILL.md` together so future sessions stay aligned.
