---
name: aesthetic-readme-craft
description: >-
  Crafts minimal, clean, non-dev-friendly README.md files using crisp icons and clickable
  image/badge buttons instead of Unicode emojis or plain text links.
---

# `aesthetic-readme-craft` Skill: Minimal & Icon-Driven READMEs

Standardizes `README.md` files into clean, minimal, non-dev-friendly pages using **icons** and **clickable buttons** instead of Unicode emojis or plain `"download here"` links.

---

## 1. Core Design Philosophy

A great `README.md` looks like a finished product, not a developer scratchpad. Anyone should understand what the project does in 10 seconds.

1. **Icons Over Emojis**: Never use Unicode emojis (`🚀`, `✨`, `⚡`, `🛡️`, `🌸`) in titles, headings, bullets, or callouts. Use crisp SVG icons (e.g., Iconify / Simple Icons / repo `assets/` SVGs) or Shields.io icon badges instead.
2. **Buttons Over Plain Links**: Never write `"Download link here"` or plain text links for primary actions. Use clickable **image/icon buttons** (`[![Label](badge-or-icon-url)](target-url)`).
3. **Minimal & Non-Dev-Friendly**: Write short, plain-language copy for everyday users. Never include ASCII/Mermaid architecture diagrams, internal function names (e.g. `mod::fn()`), chunk sizes, or database schemas.
4. **Less Info Per Item**: Keep every feature, step, and section short—1 concise line per item.
5. **Effortless Quickstart**: Show the Download/Install button and 1–3 simple usage examples up front. Collapse developer build steps inside `<details>`.

---

## 2. Two Clean Layout Archetypes

### Archetype A: Centered Hero (Apps, Bots, Services)
- `<div align="center">` hero block
- Clean project icon/logo (`<img>`) + `# <Name>` heading (no emojis)
- 1–2 sentence plain-language summary
- Row of clickable **icon buttons** (Download, Releases, Usage, Support)
- Compact status/platform badge row (`style=for-the-badge` or `style=flat-square`)

### Archetype B: Left-Aligned Minimal (CLIs, Desktop Tools)
- Clean `# <Name>` header (optional inline `<img src="..." width="24" align="absmiddle">` icon)
- Bold 1-sentence blockquote value proposition
- Clickable action buttons + compact badges
- Short plain-language summary and quickstart

---

## 3. Icons & Clickable Buttons Guide

### 3.1 Clickable Action Buttons (Mandatory for Links)
Replace plain links (`[Download here](...)`) with clickable **Shields.io icon buttons** using `style=for-the-badge` and `logo=<simple-icon-slug>`:

```markdown
<div align="center">

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/<owner>/<repo>/releases/latest)
[![Quick Start](https://img.shields.io/badge/Quick_Start-Guide-a6e3a1?style=for-the-badge&logo=rocket&logoColor=1e1e2e)](#-quick-start)
[![Documentation](https://img.shields.io/badge/Docs-Read_More-cba6f7?style=for-the-badge&logo=readthedocs&logoColor=1e1e2e)](#-usage)
[![Report Issue](https://img.shields.io/badge/Support-Report_Bug-f38ba8?style=for-the-badge&logo=githubactions&logoColor=1e1e2e)](https://github.com/<owner>/<repo>/issues)

</div>
```

For platform-specific downloads or external links (Telegram, Releases, Linux, Windows, Android), use matching icon buttons:

```markdown
[![Linux Binary](https://img.shields.io/badge/Linux-x86__64-FCC624?style=for-the-badge&logo=linux&logoColor=black)](https://github.com/<owner>/<repo>/releases/latest)
[![Android APK](https://img.shields.io/badge/Android-Download_APK-3DDC84?style=for-the-badge&logo=android&logoColor=black)](https://github.com/<owner>/<repo>/releases/latest)
[![Telegram](https://img.shields.io/badge/Telegram-Open_Bot-26A5E4?style=for-the-badge&logo=telegram&logoColor=white)](https://t.me/<bot>)
```

### 3.2 Crisp Icons Instead of Emojis
When adding visual markers next to titles, sections, or features, use clean SVG icons (`16px`–`20px`) via `https://api.iconify.design/` or local `assets/*.svg` files—never raw Unicode emojis:

```markdown
### <img src="https://api.iconify.design/lucide/sparkles.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/zap.svg?color=%23f9e2af" width="16" height="16" /> | **Instant Setup** | Starts working immediately with zero config. |
| <img src="https://api.iconify.design/lucide/shield-check.svg?color=%23a6e3a1" width="16" height="16" /> | **Safe by Default** | Keeps your existing files and settings intact. |
| <img src="https://api.iconify.design/lucide/search.svg?color=%2389b4fa" width="16" height="16" /> | **Fast Search** | Finds what you need in milliseconds. |
```

If external icon URLs are undesirable, use clean **icon-free headings** paired with **Shields.io badge buttons**—never fall back to Unicode emojis.

### 3.3 Cohesive Catppuccin / Dark-Friendly Palette
| Tone | Hex | Use Case |
| :--- | :--- | :--- |
| **Lavender** | `cba6f7` | Release / Version button |
| **Blue** | `89b4fa` | Primary Download / Docs button |
| **Mint** | `a6e3a1` | Quick Start / Passing status |
| **Peach / Rust** | `DEA584` | Rust / Core tech badge |
| **Pink** | `f38ba8` | Issues / Community button |
| **Linux Yellow** | `FCC624` | Linux download button |

### 3.4 Showcase & Screenshots (For Visual Apps)
When an app has a visual UI (mobile, desktop, web, TUI, or bot flows), include a clean **Showcase** section with enough real screenshots to cover all key pages and usage flows—not excessive, just enough so a user can see every main screen at a glance.

Arrange screenshots in a compact Markdown grid (2–3 columns for mobile/portrait, 1–2 for desktop/web):

```markdown
## Showcase

| Home | Search | Settings |
| :---: | :---: | :---: |
| <img src="assets/home.png" width="220" alt="Home screen" /> | <img src="assets/search.png" width="220" alt="Search screen" /> | <img src="assets/settings.png" width="220" alt="Settings screen" /> |
```

### 3.5 What to Skip (Hard Rules)
- **Zero Unicode emojis**: No emojis in headings, feature bullets, callouts, or footers.
- **No plain text action links**: Never write `"Download link here"` or `"Click here to install"`; use a clickable icon button.
- **No ASCII/Mermaid architecture diagrams**: Never draw flowcharts or pipelines showing internal calls, cache hits/misses, chunk sizes, or database tables.
- **No dev-internal jargon**: Do not mention internal function names, buffer sizes, or storage schemas unless the repo is strictly a developer library.

---

## 4. Minimal Installation & Usage Template

````markdown
## Quick Start

[![Download Latest](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/<owner>/<repo>/releases/latest)

```bash
curl -fsSL https://raw.githubusercontent.com/<owner>/<repo>/main/install.sh | bash
```

<details>
<summary>Build from source (developers)</summary>

```bash
git clone https://github.com/<owner>/<repo>.git
cd <repo> && cargo build --release
```

</details>

---

## Usage

```bash
<tool> <real-example>
```
````

---

## 5. Configuration (Optional)

Skip this section if defaults work out of the box. If needed, show only the few settings users actually touch:

````markdown
## Configuration

Edit `~/.config/<repo>/config.toml` if needed:

```toml
# Auto-detect target on startup
host = "auto"

# Automatically dismiss popups
auto_dismiss_prompts = true
```
````

---

## 6. License

End with a clean license badge/line without emojis:

```markdown
---

## License

Dual-licensed under [Apache-2.0](LICENSE) or [MIT](LICENSE) (or link separate `LICENSE-APACHE` / `LICENSE-MIT` files if present). Copyright Author ([@handle](https://github.com/handle))
```

---

## 7. Pre-Flight Quality Checklist

Before finalizing any `README.md`:
- [ ] **Zero Emojis**: Are all headings, features, callouts, and links completely free of Unicode emojis?
- [ ] **Icons & Image Buttons**: Are primary actions (Download, Releases, Usage, Support) rendered as clickable image/icon buttons rather than plain text links?
- [ ] **Scannable in 10 Seconds**: Is every section minimal with less info per item?
- [ ] **Non-Dev-Friendly**: Plain language throughout, with build-from-source collapsed in `<details>`?
- [ ] **Visual Showcase (If UI App)**: Does it include enough clean screenshots to cover all main pages and usage flows?
- [ ] **No Diagrams / Internals**: Free of ASCII/Mermaid flowcharts, function names, chunk sizes, and DB schemas?
