# <img src="https://api.iconify.design/lucide/headphones.svg?color=%23DEA584" width="26" height="26" align="absmiddle" alt="" /> kukufm-dl

> Download KukuFM episodes for offline listening with parallel downloads, progress bars, and audio metadata.

[![Latest release](https://img.shields.io/badge/Download-Latest_Release-89b4fa?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/kukufm-dl/releases/latest)
[![Quick start](https://img.shields.io/badge/Quick_Start-Setup-a6e3a1?style=for-the-badge&logo=rocket&logoColor=1e1e2e)](#quick-start)
[![Usage](https://img.shields.io/badge/Usage-Options-cba6f7?style=for-the-badge&logo=readthedocs&logoColor=1e1e2e)](#usage)
[![Report issue](https://img.shields.io/badge/Support-Report_Bug-f38ba8?style=for-the-badge&logo=github&logoColor=1e1e2e)](https://github.com/Praveensenpai/kukufm-dl/issues)

[![Release](https://img.shields.io/github/v/release/Praveensenpai/kukufm-dl?style=flat-square&color=cba6f7)](https://github.com/Praveensenpai/kukufm-dl/releases/latest)
[![License](https://img.shields.io/badge/License-MIT-a6e3a1?style=flat-square)](LICENSE)
[![Rust](https://img.shields.io/badge/Built_with-Rust-DEA584?style=flat-square&logo=rust&logoColor=white)](Cargo.toml)

---

## <img src="https://api.iconify.design/lucide/layers.svg?color=%23cba6f7" width="18" height="18" align="absmiddle" alt="" /> Features

| | Feature | What it does |
| :---: | :--- | :--- |
| <img src="https://api.iconify.design/lucide/gauge.svg?color=%23f9e2af" width="16" height="16" alt="" /> | Parallel downloads | Downloads multiple episodes at the same time. |
| <img src="https://api.iconify.design/lucide/activity.svg?color=%23a6e3a1" width="16" height="16" alt="" /> | Progress bars | Shows live download status in the terminal. |
| <img src="https://api.iconify.design/lucide/disc-3.svg?color=%2389b4fa" width="16" height="16" alt="" /> | Audio metadata | Embeds title, artist, album, and cover art. |
| <img src="https://api.iconify.design/lucide/key-round.svg?color=%23cba6f7" width="16" height="16" alt="" /> | Cookie options | Reads cookies from a local file, a URL, or a CLI argument. |
| <img src="https://api.iconify.design/lucide/refresh-cw.svg?color=%23DEA584" width="16" height="16" alt="" /> | Self-update | Checks for new releases and updates the binary in place. |

---

## <img src="https://api.iconify.design/lucide/download.svg?color=%2389b4fa" width="18" height="18" align="absmiddle" alt="" /> Quick start

[![Linux x86_64](https://img.shields.io/badge/Linux-x86__64-FCC624?style=for-the-badge&logo=linux&logoColor=black)](https://github.com/Praveensenpai/kukufm-dl/releases/latest)
[![macOS x86_64](https://img.shields.io/badge/macOS-x86__64-cdd6f4?style=for-the-badge&logo=apple&logoColor=black)](https://github.com/Praveensenpai/kukufm-dl/releases/latest)
[![Windows x86_64](https://img.shields.io/badge/Windows-x86__64-0078D4?style=for-the-badge&logo=data:image/svg+xml;base64,PHN2ZyB4bWxucz0iaHR0cDovL3d3dy53My5vcmcvMjAwMC9zdmciIHZpZXdCb3g9IjAgMCAyNCAyNCIgZmlsbD0id2hpdGUiPjxwYXRoIGQ9Ik0wIDBoMTEuM3YxMS4zSDB6bTEyLjcgMEgyNHYxMS4zSDEyLjd6TTAgMTIuN2gxMS4zVjI0SDB6bTEyLjcgMEgyNFYyNEgxMi43eiIvPjwvc3ZnPg%3D%3D)](https://github.com/Praveensenpai/kukufm-dl/releases/latest)

1. Install `ffmpeg` and make sure it is available in your `PATH`.
2. Download the archive for your OS and extract it into a folder. Each archive includes `kukufm-dl` (or `kukufm-dl.exe`), `cookies_example.txt`, and `README.md`.
3. Add your KukuFM cookies using one of the options below.
4. Run `kukufm-dl` with a show URL. Episodes are saved to the `downloads/` folder.

```bash
# Linux and macOS
./kukufm-dl --url https://kukufm.com/show/example-show --from-ep 1 --to-ep 10 --parallel-downloads 3
```

```powershell
# Windows
.\kukufm-dl.exe --url https://kukufm.com/show/example-show --from-ep 1 --to-ep 10 --parallel-downloads 3
```

<details>
<summary>Build from source (developers)</summary>

```bash
git clone https://github.com/Praveensenpai/kukufm-dl.git
cd kukufm-dl
cargo build --release
```

Place `cookies.txt` in the repository root when using `cargo run -- --url <URL>`, or in your working directory when running `./target/release/kukufm-dl`.

</details>

---

## <img src="https://api.iconify.design/lucide/cookie.svg?color=%23f9e2af" width="18" height="18" align="absmiddle" alt="" /> Cookie setup

KukuFM requires active subscription cookies to download premium episodes.

### Local file (default)

1. Sign in at [kukufm.com](https://kukufm.com) in your browser.
2. Open Developer Tools (`F12`, `Ctrl+Shift+I`, or `Cmd+Option+I`).
3. In the Console tab, run `copy(document.cookie)`.
4. Rename `cookies_example.txt` to `cookies.txt` in the same folder as `kukufm-dl`, paste the copied value, and save.

### Remote URL or inline string

You can also load cookies from a URL or pass them directly. On Linux and macOS, wrap inline cookies in single quotes so the shell does not expand `$`, `!`, or `&`.

```bash
# Custom local cookie file
./kukufm-dl --url https://kukufm.com/show/example-show -c /path/to/cookies.txt

# Remote cookie URL
./kukufm-dl --url https://kukufm.com/show/example-show -c https://example.com/cookies.txt

# Inline cookie string
./kukufm-dl --url https://kukufm.com/show/example-show --cookie 'session=xyz123; token=abc456'
```

---

## <img src="https://api.iconify.design/lucide/terminal.svg?color=%23a6e3a1" width="18" height="18" align="absmiddle" alt="" /> Usage

| Option | Short | Default | Description |
| :--- | :---: | :---: | :--- |
| `--url` | | Required | KukuFM show URL containing `/show/`. |
| `--from-ep` | | `1` | First episode number (`>= 1`). |
| `--to-ep` | | `0` | Last episode number (`0` downloads all remaining episodes). |
| `--parallel-downloads` | | `1` | Number of concurrent episode downloads (`>= 1`). |
| `--cookie-file` | `-c` | `cookies.txt` | Local cookie file path or HTTP/HTTPS URL. |
| `--cookie` | | | Inline cookie string or HTTP/HTTPS URL. |
| `--version` | `-v`, `-V` | | Prints version information. |

### Updating

On interactive terminals, `kukufm-dl` checks GitHub Releases once every 24 hours. To disable that check, set `KUKUFM_DL_NO_UPDATE_CHECK=1`.

```bash
# Prompt before installing a new release (requires curl and tar)
./kukufm-dl update

# Skip the confirmation prompt
./kukufm-dl update --yes
```

---

## Disclaimer

This tool is for personal, educational, and offline archival use. You are responsible for complying with applicable laws and KukuFM's terms of service. All audio content, titles, and trademarks belong to their respective owners.

---

## License

Licensed under the [MIT License](LICENSE). Copyright (c) 2026 Praveensenpai.
