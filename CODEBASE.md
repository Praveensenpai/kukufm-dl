# CODEBASE.md: kukufm-dl Semantic Digest

> **Notice**: AI-optimized semantic index. Do not write narrative prose. Keep token density high.

## 1. System Topology & Data Flow
```text
Entrypoint ──> CLI/Parser ──> Domain Logic ──> Infra/IO
```

## 2. Global Constraints & Architecture Patterns
- **Primary Language**: Rust 2021 edition
- **Architectural Paradigm**: Role-based (domain/, infra/, api/cli/, tui/)
- **Hard Constraints**: <400 lines/file, <60 lines/fn, zero production unwrap(), 0 warnings.
- **Target Distribution**: Linux x86_64 standalone binary

## 3. Module & Interface Skeleton

### `src/audio.rs` (Role: general, Lines: 95)
- **Responsibility**: Core general logic in src/audio.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use lofty :: prelude :: * , use lofty :: probe :: Probe , use lofty :: tag :: Tag , use reqwest :: Client , use std :: fs , use std :: io :: Write , use std :: path :: { Path , PathBuf } , use std :: process :: Command , use crate :: models :: Episode 
- **Types & Enums**:
  ```rust
  pub struct AudioProcessor
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (downloader : Client) -> Self
  fn concat_segments (& self , segments : & [PathBuf] , output_path : & Path , temp_dir : & Path ,) -> Result < () >
  async fn tag_audio (& self , episode : & Episode , audio_file : & Path) -> Result < () >
  ```

### `src/client.rs` (Role: cli, Lines: 144)
- **Responsibility**: Core cli logic in src/client.rs
- **Imports**: use anyhow :: { Context , Result } , use reqwest :: cookie :: Jar , use reqwest :: header :: { HeaderMap , HeaderValue , ACCEPT , ACCEPT_LANGUAGE , USER_AGENT } , use reqwest :: { Client , Url } , use std :: fs , use std :: path :: Path , use std :: sync :: Arc , use std :: time :: Duration 
- **Types & Enums**:
  ```rust
  pub struct HttpClientPair
  ```
- **Public Functions & Signatures**:
  ```rust
  async fn new (cookie_input : Option < & str > , cookie_file : Option < & Path >) -> Result < Self >
  ```

### `src/downloader.rs` (Role: general, Lines: 209)
- **Responsibility**: Core general logic in src/downloader.rs
- **Imports**: use anyhow :: { Context , Result } , use console :: style , use indicatif :: { MultiProgress , ProgressBar , ProgressStyle } , use std :: fs , use std :: path :: PathBuf , use std :: sync :: Arc , use std :: time :: Instant , use tokio :: sync :: Semaphore , use tokio :: task :: JoinSet , use crate :: audio :: AudioProcessor , use crate :: client :: HttpClientPair , use crate :: kukufm :: KuKuClient , use crate :: m3u8 :: M3U8Parser , use crate :: models :: Episode , use crate :: utils :: human_readable_size 
- **Types & Enums**:
  ```rust
  pub struct DownloaderConfig
  pub struct Downloader
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (config : DownloaderConfig , clients : HttpClientPair) -> Self
  async fn run (& self) -> Result < () >
  ```

### `src/kukufm.rs` (Role: general, Lines: 134)
- **Responsibility**: Core general logic in src/kukufm.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use reqwest :: Client , use tokio :: time :: { sleep , Duration } , use crate :: models :: { ApiResponse , Episode , ShowInfo } 
- **Types & Enums**:
  ```rust
  pub struct KuKuClient
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (client : Client) -> Self
  fn parse_show_slug (url : & str) -> Result < String >
  async fn get_show (& self , slug : & str) -> Result < ShowInfo >
  async fn fetch_episodes (& self , slug : & str , from_ep : usize , to_ep : usize ,) -> Result < (ShowInfo , Vec < Episode >) >
  ```

### `src/m3u8.rs` (Role: general, Lines: 65)
- **Responsibility**: Core general logic in src/m3u8.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use m3u8_rs :: Playlist , use reqwest :: Client , use std :: path :: PathBuf , use tokio :: fs :: File , use tokio :: io :: AsyncWriteExt 
- **Types & Enums**:
  ```rust
  pub struct M3U8Parser
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (client : Client , downloader : Client) -> Self
  async fn get_stream_urls (& self , hls_url : & str) -> Result < Vec < String > >
  async fn download_segment (& self , url : & str , target_path : PathBuf) -> Result < PathBuf >
  ```

### `src/main.rs` (Role: general, Lines: 94)
- **Responsibility**: Core general logic in src/main.rs
- **Imports**: use anyhow :: { bail , Result } , use clap :: Parser , use std :: path :: PathBuf , use client :: HttpClientPair , use downloader :: { Downloader , DownloaderConfig } , use utils :: { delete_all_temp_folders , make_dirs } 

### `src/models.rs` (Role: general, Lines: 63)
- **Responsibility**: Core general logic in src/models.rs
- **Imports**: use serde :: Deserialize , use std :: path :: PathBuf 
- **Types & Enums**:
  ```rust
  pub struct ShowInfo
  pub struct Episode
  ```
- **Public Functions & Signatures**:
  ```rust
  fn output_filename (& self) -> String
  fn output_path (& self , base_dir : & std :: path :: Path) -> PathBuf
  ```

### `src/self_update/json.rs` (Role: general, Lines: 108)
- **Responsibility**: Core general logic in src/self_update/json.rs

### `src/self_update/tests.rs` (Role: general, Lines: 82)
- **Responsibility**: Core general logic in src/self_update/tests.rs
- **Imports**: use super :: * 

### `src/self_update.rs` (Role: general, Lines: 370)
- **Responsibility**: Core general logic in src/self_update.rs
- **Imports**: use std :: env , use std :: fs , use std :: io :: { self , IsTerminal , Write } , use std :: path :: { Path , PathBuf } , use std :: process :: Command , use std :: sync :: mpsc :: { self , Receiver } , use std :: thread , use std :: time :: { SystemTime , UNIX_EPOCH } , use json :: { extract_assets , extract_json_bool , extract_json_string , extract_json_u64 } 
- **Types & Enums**:
  ```rust
  pub struct UpdateState
  pub struct ReleaseInfo
  ```
- **Public Functions & Signatures**:
  ```rust
  fn current_version () -> & 'static str
  fn parse_semver (raw : & str) -> Option < (u64 , u64 , u64) >
  fn is_newer_version (current : & str , candidate : & str) -> bool
  fn update_state_path () -> PathBuf
  fn load_update_state (path : & Path) -> UpdateState
  fn save_update_state (path : & Path , state : & UpdateState) -> Result < () , String >
  fn should_check_for_update (state : & UpdateState , now : u64) -> bool
  fn parse_release_json (raw : & str , os : & str , arch : & str) -> Result < ReleaseInfo , String >
  fn fetch_latest_release () -> Result < ReleaseInfo , String >
  fn check_update_if_due () -> Option < ReleaseInfo >
  fn spawn_background_check () -> Option < Receiver < ReleaseInfo > >
  fn report_if_ready (rx : Option < Receiver < ReleaseInfo > >)
  fn install_release_to (release : & ReleaseInfo , target_exe : & Path) -> Result < () , String >
  fn run_update_cli (auto_yes : bool) -> Result < () , String >
  ```

### `src/utils.rs` (Role: utils, Lines: 41)
- **Responsibility**: Core utils logic in src/utils.rs
- **Imports**: use anyhow :: Result , use std :: fs , use std :: path :: Path 
- **Public Functions & Signatures**:
  ```rust
  fn make_dirs < P : AsRef < Path > > (path : P) -> Result < () >
  fn delete_all_temp_folders < P : AsRef < Path > > (base_path : P) -> Result < () >
  fn human_readable_size (size : u64) -> String
  ```

## 4. Execution Lifecycle Trace
1. **Startup**: Entrypoint parses CLI flags & dispatches command.
2. **Execution**: Core domain logic processes inputs and evaluates rules.
3. **Persistence / I/O**: Domain logic calls infra for disk/terminal I/O.
4. **Exit**: Graceful termination with standard exit codes.

## 5. Build, Test & Lint Gates (Not Runtime Verification)
```bash
cargo build --release --target x86_64-unknown-linux-gnu
cargo test --all-targets
cargo clippy --all-targets -- -D warnings && cargo fmt --check
# Gates only; verify changed behavior by running the app/binary/UI.
```
