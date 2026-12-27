---
name: systematic-code-verification
description: >-
  Enforces real usage verification before declaring any task complete. Defines verification
  strictly as using the running app, binary, CLI, or UI to exercise the changed behavior and
  observe real results. Static checks, cargo fmt/check/clippy, cargo test/unit test files, and
  karakuri digest are quality gates, NOT verification.
---

# `systematic-code-verification` Skill: Real Usage Verification Protocol

Eliminates fire-and-forget completion. Verification means proving the changed behavior works by actually using the built app, binary, CLI, or UI like a real user, not by running static checks or test files.

---

## 1. Core Definition: What Counts as Verification

> [!IMPORTANT]
> **Verification = actively running the built app/binary/feature and exercising the changed behavior through its real user-facing surface, then observing the actual result.**

Verification MUST match what changed:
- **UI changed** (desktop, mobile, web, TUI): launch the real UI, open the changed screen/state, interact with the changed controls, and inspect the rendered result (screenshot, DOM/accessibility tree, PTY capture, device screen). Check empty/loading/error states and resize/font/theme behavior where relevant. Compiling, tests, or reading JSX/QML/Compose/SwiftUI code does not verify UI.
- **Functionality changed** (CLI, backend, API, config, file I/O): run the real binary/command/endpoint with realistic inputs, follow the changed path end to end, and inspect exit codes, stdout/stderr, HTTP responses, generated/modified files, logs, or database side effects. Exercise at least one failure or edge case.
- **Bug fix**: reproduce the original bug using the real app/command before the fix when possible, then run the same reproduction after the fix and show before/after evidence.
- **Skills, rules, docs, or config only**: run the real consumer (CLI installer/loader/parser) and inspect what it emits, installs, or renders. A diff, `karakuri digest .`, or `karakuri audit .` is not verification.

### Explicitly NOT Verification (Quality Gates Only)

The following are useful gates but are NOT verification and MUST NOT be presented as "Verification":
- `cargo fmt`, `cargo check`, `cargo clippy`, `cargo build`, lint, typecheck, or compile success.
- `cargo test`, `test.rs`, `pytest`, `test.ts`, `go test`: unit and integration test files run in vitro, not the real app.
- `karakuri digest .`, `karakuri audit .`, `karakuri ensure .`, `CODEBASE.md` sync, or README/doc updates.
- Reading code, running `--help` alone, or a green CI workflow.
- Assuming the code "looks correct".

If a completion report lists only the items above, verification has NOT happened.

---

## 2. Mandatory Sequence: Gates First, Then Real Verification

Every code change, bug fix, or feature implementation must run through these gates, then finish with real verification:
1. **Gate 1 — Static Checks** (compile, format, lint, typecheck)
2. **Gate 2 — Automated Tests** (unit and integration suites)
3. **Gate 3 — Docs & Index Sync** (`karakuri digest .`, README/SKILL updates)
4. **Verification — Exercise the Real App/Binary/UI** (mandatory, non-negotiable)

### Gate 1: Static Checks
Code must build cleanly with zero warnings and zero errors:

| Language / Stack | Mandatory Static Check Commands |
| :--- | :--- |
| **Rust** | `rbuild --check` / `rbuild --clippy` (or CI)<br>Local fallback: `cargo check --all-targets`, `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check` |
| **Python** | `uv run ruff check`<br>`uv run mypy .`<br>`uv run ruff format --check` |
| **TypeScript / JS** | `npx tsc --noEmit`<br>`npm run lint` or `npx eslint .` |
| **Go** | `go vet ./...`<br>`golangci-lint run` |
| **Bash / Shell** | `shellcheck -x <script.sh>` |
| **C / C++** | `cmake --build build -- -Wall -Wextra -Werror` |

### Gate 2: Automated Tests
Run automated test suites to catch regressions:
- **Rust**: Prefer `rbuild --test` or GitHub Actions CI (`cargo test --all-targets`) to minimize local CPU usage; run local `cargo test --all-targets` only if remote/CI is unavailable.
- **Python**: `uv run pytest -v`
- **TypeScript / JS**: `npm test` or `pnpm test` or `bun test`
- **Go**: `go test -v ./...`
- **Coverage**: If modifying existing logic or fixing a bug, verify existing tests pass. If no test covers the modified path, add a targeted unit or integration test.
- **Limitation**: Automated tests only validate isolated logic in vitro. Passing them NEVER replaces live verification.

### Gate 3: Docs & Index Sync
Run `karakuri digest .` when modules, types, or signatures change. Update `README.md` and affected `.md` files (`SKILL.md`, `DESIGN.md`). These keep documentation honest; they do not prove the change works.

### Verification: Exercise the Real App/Binary/UI

| Change Surface | Must Actually Do | Evidence to Show |
| :--- | :--- | :--- |
| **UI** (desktop, mobile, web, TUI) | Launch the real build; open the changed screen; click, type, scroll, or use changed keybindings; trigger changed states; watch for runtime/console errors | Screenshot path, DOM/accessibility snapshot, PTY screen capture, or exact observed UI state |
| **CLI / binary** | Run the real binary with realistic flags and inputs; test the happy path plus an edge or negative case; inspect side effects | Command, exit code, stdout/stderr, generated or modified files |
| **API / service** | Start the real server; send real requests; inspect status, headers, body; check logs or stored state | Request command plus response and side-effect proof |
| **Bug fix** | Reproduce the bug before the fix, then repeat the same steps after the fix | Before/after commands or interactions and observed results |
| **Library / functionality** | Run a real consumer or harness using the built artifact with real inputs | Command plus output and side effects |
| **Skills, rules, docs, config** | Run the real installer/loader/parser with the changed content and inspect what it produces or installs | Command plus inspected installed/rendered output |

Rules for real verification:
1. **Run the changed path, not just startup**: `--help`, a splash screen, or process exit 0 is insufficient when a specific feature changed.
2. **Use realistic inputs**: representative user data, real files, real flags, real viewport/terminal size, or a device/emulator.
3. **Check both success and failure**: at least one boundary or negative case when the surface supports it.
4. **Inspect side effects**: `cat`, `ls -la`, `git diff`, logs, or screenshots proving the change took effect.
5. **UI specifics**:
   - Web: start the real app server or built assets; drive a real browser (Playwright/Chrome) to navigate, interact, and capture changed screens; check console errors.
   - Desktop: launch the actual app window on a display or under `xvfb`, interact, and capture a screenshot.
   - Android: install the real APK on an emulator and physical device, input events via `adb`, and capture screenshots/logcat.
   - TUI: launch the binary in a PTY (tmux/script/expect) at realistic sizes, send keystrokes, capture screen output, and test resize/small-terminal behavior.
6. **No display/device available**: use headless alternatives (`xvfb`, headless browser, PTY, emulator) first. If live verification is truly impossible, report `NOT VERIFIED / BLOCKED` with the exact missing capability and do not claim the task complete. Never substitute static checks or test files.

---

## 3. Evidence-Based Completion Standard

An agent must **never** claim success with bare assertions like *"I have updated the code and fixed the issue"*, *"all tests pass"*, or *"Phase 3: verified"*.

Every completion report must keep quality gates separate from verification evidence:
1. **Quality Gates (NOT Verification)**: Optionally list fmt/check/clippy/test/digest commands and their output under this label.
2. **Live Verification (Real Usage)**: Show the exact commands, interactions, or steps used against the real app/binary/UI and the actual observed output, exit codes, screenshots, or side effects.
3. **Not Verified**: If anything could not be exercised live, state it with the blocker.

#### Example Report:
```text
Quality gates (not verification):
  cargo fmt --check -> exit 0
  cargo clippy --all-targets -- -D warnings -> exit 0, 0 warnings
  cargo test --all-targets -> 18 passed, 0 failed
  karakuri digest . -> CODEBASE.md updated

Live verification (real usage):
  Changed surface: CLI `digest` output format
  Command: ./target/debug/karakuri digest . --stdout | head -40
  Observed: exit 0; heading reads "## 5. Build, Test & Lint Gates (Not Runtime Verification)"
  Side effect: verified generated CODEBASE.md contains the updated heading and modules

  UI change example:
  Command: xvfb-run -a ./target/debug/app & playwright screenshot --wait-for-selector "#settings" http://127.0.0.1:8080 /tmp/settings.png
  Observed: screenshot /tmp/settings.png shows the new toggle; clicking it persisted state and recorded no console errors
```

---

## 4. Autonomous Closed-Loop Self-Healing

> [!NOTE]
> **Zero Permission-Seeking on Failures**: Once a task or fix has been approved by the user, the agent owns the outcome end-to-end.

If a gate or live verification fails:
1. **Do NOT stop and ask the user**: Never ask *"I encountered an error / the test failed, may I fix it?"*.
2. **Diagnose Autonomously**: Read the compiler error, test failure, runtime panic, server log, or reproduce the UI defect.
3. **Remediate in Place**: Fix the root cause in the source code.
4. **Re-Run the Full Cycle**: Re-run the failed gate and all live verification steps until gates are green and the real app/binary/UI proves the behavior.

---

## 5. Prohibited Excuses & Antipatterns

| Prohibited Phrase / Excuse | Why It Is Rejected | Required Action |
| :--- | :--- | :--- |
| *"`cargo fmt`, `cargo check`, `cargo clippy`, and `cargo test` all pass, so it's verified."* | These are static/test quality gates, not real usage verification. | Run the real app/binary/UI and exercise the changed behavior. |
| *"`karakuri digest .` synchronized CODEBASE.md."* | Documentation/index housekeeping does not prove behavior. | Verify by running the real binary/UI/consumer affected by the change. |
| *"All tests passed in test.rs/test.py/test.ts so it works."* | Test files run in vitro with mocks and synthetic inputs. | Execute the real binary/command/UI flow end to end. |
| *"The UI change compiles and tests pass, so the UI is fine."* | Rendering and interaction are untested. | Launch the UI, navigate to the changed screen, interact, and inspect screenshots/output. |
| *"Phase 3 verified." (without evidence)* | Claiming verification without observed output is an assumption. | Show exact commands/interactions and actual output, screenshots, or side effects. |
| *"This should work now."* | "Should" expresses unverified hope. | Run the real behavior and prove it with evidence. |
| *"The code looks correct theoretically."* | Visual inspection does not catch runtime or UI bugs. | Exercise the real binary/UI and show observed results. |
| *"You can test it by running `command`."* | Passes the burden to the user when the agent can execute it. | Run the command/interaction yourself. |
| *"Modifying tests to make them pass trivially."* | Masks failures by weakening assertions. | Fix the implementation to satisfy the original contract. |
