# <img src="https://api.iconify.design/lucide/headphones.svg?color=%23DEA584" width="26" height="26" align="absmiddle" alt="" /> kukufm-dl

> Native desktop app for downloading KukuFM episodes offline with parallel workers, live progress bars, and audio metadata.

[![Latest release](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/kukufm-dl/releases/latest)
[![Quick start](https://img.shields.io/badge/Quick_Start-Setup-a6e3a1?style=for-the-badge&logo=rocket&logoColor=1e1e2e)](#quick-start)
[![Views](https://img.shields.io/badge/App-Views-cba6f7?style=for-the-badge&logo=readthedocs&logoColor=1e1e2e)](#app-views)
[![Report issue](https://img.shields.io/badge/Support-Report_Bug-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/kukufm-dl/issues)

[![Release](https://img.shields.io/github/v/release/Praveensenpai/kukufm-dl?style=flat-square&color=cba6f7)](https://github.com/Praveensenpai/kukufm-dl/releases/latest)
[![License](https://img.shields.io/badge/License-MIT-a6e3a1?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/Built_with-Rust_%2B_iced-DEA584?style=flat-square&logo=rust&logoColor=white)](Cargo.toml)

---

## <img src="https://api.iconify.design/lucide/layers.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" alt="" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/layout-panel-left.svg?color=%2389b4fa" width="16" height="16" alt="" /> | Native desktop UI | Brutalist dark interface built with Rust and iced (`DESIGN.md`). |
| <img src="https://api.iconify.design/lucide/gauge.svg?color=%23f9e2af" width="16" height="16" alt="" /> | Parallel queue | Fetches multiple episodes at once with per-episode progress and cancel. |
| <img src="https://api.iconify.design/lucide/disc-3.svg?color=%23a6e3a1" width="16" height="16" alt="" /> | Audio metadata | Embeds title, artist, album, and cover art into each `.m4a` file. |
| <img src="https://api.iconify.design/lucide/key-round.svg?color=%23cba6f7" width="16" height="16" alt="" /> | Cookie manager | Loads and tests cookies from a local file, remote URL, or pasted text. |
| <img src="https://api.iconify.design/lucide/refresh-cw.svg?color=%23DEA584" width="16" height="16" alt="" /> | In-app updates | Checks GitHub Releases every 24 hours and offers one-click updates. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" alt="" /> Quick start

1. Install `ffmpeg` and make sure it is available on your `PATH`.
2. Launch `kukufm-dl`. The top bar displays `FFMPEG OK` when ready.
3. Open the Cookies view to pick `cookies.txt`, paste a remote cookie URL, or paste your inline browser cookie string.
4. Return to Download, paste a KukuFM show URL, click `FETCH SHOW`, choose your episode range and worker count, and click `START DOWNLOAD`.

<details>
<summary>Build from source (developers)</summary>

```bash
git clone https://github.com/Praveensenpai/kukufm-dl.git
cd kukufm-dl
git checkout feat/gui
cargo build --release
./target/release/kukufm-dl
```

</details>

---

## <img src="https://api.iconify.design/lucide/app-window.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" alt="" /> App views

- **Download.** Left panel holds show URL, episode range (`0` downloads all remaining episodes), worker selector (`1` to `6`), output folder picker and open button, download/stop button, and auth summary. Right panel shows cover art, episode queue, progress bars, status badges, and file sizes.
- **Cookies.** Switch between local file, remote HTTP/HTTPS URL, and inline cookie string. Includes file browser, live validation, save-to-`cookies.txt`, and browser copy instructions (`copy(document.cookie)`).
- **Activity.** Monospace log console recording fetches, completed episodes, errors, and update checks, with copy and clear actions.

### Updating

The app checks GitHub Releases once every 24 hours and shows an `UPDATE` button in the header when a newer version is available. Set `KUKUFM_DL_NO_UPDATE_CHECK=1` to disable the check.

---

## Disclaimer

This tool is for personal, educational, and offline archival use. You are responsible for complying with applicable laws and KukuFM's terms of service. All audio content, titles, and trademarks belong to their respective owners.

---

## License

Licensed under the [MIT License](LICENSE). Copyright (c) 2026 Praveensenpai.
