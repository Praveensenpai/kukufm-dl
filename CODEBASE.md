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

### `src/domain/config.rs` (Role: domain, Lines: 93)
- **Responsibility**: Core domain logic in src/domain/config.rs
- **Imports**: use anyhow :: { bail , Result } , use crate :: domain :: models :: CookieMode 
- **Types & Enums**:
  ```rust
  pub struct CookieSource
  ```
- **Public Functions & Signatures**:
  ```rust
  fn local_default () -> Self
  fn summary (& self) -> String
  fn validate_show_url (url : & str) -> Result < () >
  fn validate_range (from_raw : & str , to_raw : & str) -> Result < (usize , usize) >
  ```

### `src/domain/models.rs` (Role: domain, Lines: 114)
- **Responsibility**: Core domain logic in src/domain/models.rs
- **Imports**: use serde :: Deserialize , use std :: path :: { Path , PathBuf } 
- **Types & Enums**:
  ```rust
  pub struct ShowInfo
  pub struct Episode
  pub enum CookieMode
  pub enum EpisodeStage
  pub enum DownloadEvent
  ```
- **Public Functions & Signatures**:
  ```rust
  fn output_filename (& self) -> String
  fn output_path (& self , base_dir : & Path) -> PathBuf
  fn label (& self) -> & 'static str
  ```

### `src/domain.rs` (Role: domain, Lines: 2)
- **Responsibility**: Core domain logic in src/domain.rs

### `src/infra/audio.rs` (Role: infra, Lines: 98)
- **Responsibility**: Core infra logic in src/infra/audio.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use lofty :: prelude :: * , use lofty :: probe :: Probe , use lofty :: tag :: Tag , use reqwest :: Client , use std :: fs , use std :: io :: Write , use std :: path :: { Path , PathBuf } , use std :: process :: Command , use crate :: domain :: models :: Episode 
- **Types & Enums**:
  ```rust
  pub struct AudioProcessor
  ```
- **Public Functions & Signatures**:
  ```rust
  fn is_ffmpeg_available () -> bool
  fn new (downloader : Client) -> Self
  fn concat_segments (& self , segments : & [PathBuf] , output_path : & Path , temp_dir : & Path ,) -> Result < () >
  async fn tag_audio (& self , episode : & Episode , audio_file : & Path) -> Result < () >
  ```

### `src/infra/client.rs` (Role: infra, Lines: 148)
- **Responsibility**: Core infra logic in src/infra/client.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use reqwest :: cookie :: Jar , use reqwest :: header :: { HeaderMap , HeaderValue , ACCEPT , ACCEPT_LANGUAGE , USER_AGENT } , use reqwest :: { Client , Url } , use std :: fs , use std :: path :: Path , use std :: sync :: Arc , use std :: time :: Duration , use crate :: domain :: config :: CookieSource , use crate :: domain :: models :: CookieMode 
- **Types & Enums**:
  ```rust
  pub struct HttpClientPair
  ```
- **Public Functions & Signatures**:
  ```rust
  fn count_cookie_pairs (raw_text : & str) -> usize
  async fn validate_cookie_source (source : & CookieSource) -> Result < usize >
  async fn new (source : & CookieSource) -> Result < Self >
  ```

### `src/infra/downloader.rs` (Role: infra, Lines: 220)
- **Responsibility**: Core infra logic in src/infra/downloader.rs
- **Imports**: use anyhow :: { Context , Result } , use std :: fs , use std :: path :: { Path , PathBuf } , use std :: sync :: atomic :: { AtomicBool , Ordering } , use std :: sync :: Arc , use std :: time :: Instant , use tokio :: sync :: { mpsc , Semaphore } , use tokio :: task :: JoinSet , use crate :: domain :: models :: { DownloadEvent , Episode , EpisodeStage } , use crate :: infra :: audio :: AudioProcessor , use crate :: infra :: client :: HttpClientPair , use crate :: infra :: m3u8 :: M3U8Parser , use crate :: infra :: utils :: { delete_all_temp_folders , make_dirs } 
- **Types & Enums**:
  ```rust
  pub struct DownloadJob
  ```
- **Public Functions & Signatures**:
  ```rust
  async fn run_download_job (clients : HttpClientPair , job : DownloadJob , tx : mpsc :: UnboundedSender < DownloadEvent > ,)
  ```

### `src/infra/kukufm.rs` (Role: infra, Lines: 138)
- **Responsibility**: Core infra logic in src/infra/kukufm.rs
- **Imports**: use anyhow :: { bail , Context , Result } , use reqwest :: Client , use tokio :: time :: { sleep , Duration } , use crate :: domain :: models :: { ApiResponse , Episode , RawEpisode , ShowInfo } 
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

### `src/infra/m3u8.rs` (Role: infra, Lines: 61)
- **Responsibility**: Core infra logic in src/infra/m3u8.rs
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

### `src/infra/self_update/json.rs` (Role: infra, Lines: 108)
- **Responsibility**: Core infra logic in src/infra/self_update/json.rs

### `src/infra/self_update/tests.rs` (Role: infra, Lines: 82)
- **Responsibility**: Core infra logic in src/infra/self_update/tests.rs
- **Imports**: use super :: * 

### `src/infra/self_update.rs` (Role: infra, Lines: 308)
- **Responsibility**: Core infra logic in src/infra/self_update.rs
- **Imports**: use std :: env , use std :: fs , use std :: io :: Write , use std :: path :: { Path , PathBuf } , use std :: process :: Command , use std :: time :: { SystemTime , UNIX_EPOCH } , use json :: { extract_assets , extract_json_bool , extract_json_string , extract_json_u64 } 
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
  fn install_current_exe (release : & ReleaseInfo) -> Result < PathBuf , String >
  fn install_release_to (release : & ReleaseInfo , target_exe : & Path) -> Result < () , String >
  ```

### `src/infra/utils.rs` (Role: infra, Lines: 41)
- **Responsibility**: Core infra logic in src/infra/utils.rs
- **Imports**: use anyhow :: Result , use std :: fs , use std :: path :: Path 
- **Public Functions & Signatures**:
  ```rust
  fn make_dirs < P : AsRef < Path > > (path : P) -> Result < () >
  fn delete_all_temp_folders < P : AsRef < Path > > (base_path : P) -> Result < () >
  fn human_readable_size (size : u64) -> String
  ```

### `src/infra.rs` (Role: infra, Lines: 7)
- **Responsibility**: Core infra logic in src/infra.rs

### `src/main.rs` (Role: general, Lines: 21)
- **Responsibility**: Core general logic in src/main.rs
- **Imports**: use iced :: { Size , Theme } 

### `src/ui/app/actions.rs` (Role: tui, Lines: 370)
- **Responsibility**: Core tui logic in src/ui/app/actions.rs
- **Imports**: use iced :: widget :: image , use iced :: Task , use std :: fs , use std :: path :: PathBuf , use std :: sync :: atomic :: { AtomicBool , Ordering } , use std :: sync :: { Arc , Mutex } , use tokio :: sync :: mpsc , use crate :: domain :: config :: { validate_range , validate_show_url , CookieSource } , use crate :: domain :: models :: { DownloadEvent , Episode , EpisodeStage } , use crate :: infra :: client :: { validate_cookie_source , HttpClientPair } , use crate :: infra :: downloader :: { run_download_job , DownloadJob } , use crate :: infra :: kukufm :: KuKuClient , use crate :: infra :: self_update :: install_current_exe , use crate :: infra :: utils :: human_readable_size , use crate :: ui :: state :: { AppState , EpisodeRow , FetchedShow , Message } 
- **Public Functions & Signatures**:
  ```rust
  fn pick_cookie_file () -> Task < Message >
  fn pick_output_dir () -> Task < Message >
  fn save_inline_cookies (state : & mut AppState) -> Task < Message >
  fn start_cookie_test (state : & mut AppState) -> Task < Message >
  fn apply_cookie_test (state : & mut AppState , res : Result < usize , String >) -> Task < Message >
  fn open_output_dir (state : & mut AppState) -> Task < Message >
  fn start_fetch_show (state : & mut AppState) -> Task < Message >
  fn apply_show_fetched (state : & mut AppState , res : Result < FetchedShow , String >) -> Task < Message >
  fn start_download (state : & mut AppState) -> Task < Message >
  fn stop_download (state : & mut AppState) -> Task < Message >
  fn drain_events (state : & mut AppState) -> Task < Message >
  fn copy_logs (state : & mut AppState) -> Task < Message >
  fn start_install_update (state : & mut AppState) -> Task < Message >
  fn apply_update_installed (state : & mut AppState , res : Result < PathBuf , String >) -> Task < Message >
  ```

### `src/ui/app.rs` (Role: tui, Lines: 122)
- **Responsibility**: Core tui logic in src/ui/app.rs
- **Imports**: use iced :: { Subscription , Task } , use std :: time :: Duration , use crate :: infra :: audio :: is_ffmpeg_available , use crate :: infra :: self_update :: check_update_if_due , use crate :: ui :: state :: { AppState , Message } 
- **Public Functions & Signatures**:
  ```rust
  fn boot () -> (AppState , Task < Message >)
  fn subscription (state : & AppState) -> Subscription < Message >
  fn update (state : & mut AppState , message : Message) -> Task < Message >
  ```

### `src/ui/icons.rs` (Role: tui, Lines: 39)
- **Responsibility**: Core tui logic in src/ui/icons.rs
- **Imports**: use iced :: widget :: svg , use iced :: { Color , Element , Length } , use crate :: ui :: state :: Message 
- **Public Functions & Signatures**:
  ```rust
  fn icon (data : & 'static [u8] , size : f32 , color : Color) -> Element < 'static , Message >
  ```

### `src/ui/state.rs` (Role: tui, Lines: 150)
- **Responsibility**: Core tui logic in src/ui/state.rs
- **Imports**: use iced :: widget :: image , use std :: path :: PathBuf , use std :: sync :: atomic :: AtomicBool , use std :: sync :: { Arc , Mutex } , use tokio :: sync :: mpsc , use crate :: domain :: config :: CookieSource , use crate :: domain :: models :: { CookieMode , DownloadEvent , Episode , EpisodeStage , ShowInfo } , use crate :: infra :: self_update :: ReleaseInfo 
- **Types & Enums**:
  ```rust
  pub enum View
  pub struct EpisodeRow
  pub struct FetchedShow
  pub enum Message
  pub struct AppState
  ```
- **Public Functions & Signatures**:
  ```rust
  fn new (ffmpeg_ok : bool) -> Self
  fn push_log (& mut self , msg : impl Into < String >)
  fn set_error (& mut self , msg : impl Into < String >)
  fn clear_error (& mut self)
  fn has_episodes (& self) -> bool
  ```

### `src/ui/theme.rs` (Role: tui, Lines: 322)
- **Responsibility**: Core tui logic in src/ui/theme.rs
- **Imports**: use iced :: border :: Radius , use iced :: font :: { Family , Stretch , Style , Weight } , use iced :: theme :: Palette , use iced :: widget :: { button , container , progress_bar , scrollable , text_input } , use iced :: { Background , Border , Color , Font , Shadow , Theme } 
- **Public Functions & Signatures**:
  ```rust
  fn artcraft_theme () -> Theme
  fn canvas_style (_theme : & Theme) -> container :: Style
  fn panel_style (_theme : & Theme) -> container :: Style
  fn sunken_style (_theme : & Theme) -> container :: Style
  fn card_style (_theme : & Theme) -> container :: Style
  fn divider_style (_theme : & Theme) -> container :: Style
  fn status_badge_style (color : Color) -> impl Fn (& Theme) -> container :: Style
  fn filter_tab_style (active : bool) -> impl Fn (& Theme , button :: Status) -> button :: Style
  fn primary_button_style (_theme : & Theme , status : button :: Status) -> button :: Style
  fn secondary_button_style (_theme : & Theme , status : button :: Status) -> button :: Style
  fn destructive_button_style (_theme : & Theme , status : button :: Status) -> button :: Style
  fn input_style (_theme : & Theme , status : text_input :: Status) -> text_input :: Style
  fn progress_style (color : Color) -> impl Fn (& Theme) -> progress_bar :: Style
  fn scrollable_style (_theme : & Theme , _status : scrollable :: Status) -> scrollable :: Style
  ```

### `src/ui/views/activity.rs` (Role: tui, Lines: 88)
- **Responsibility**: Core tui logic in src/ui/views/activity.rs
- **Imports**: use iced :: widget :: { button , column , container , row , scrollable , space , text } , use iced :: { Alignment , Element , Length } , use crate :: ui :: icons , use crate :: ui :: state :: { AppState , Message } , use crate :: ui :: theme 
- **Public Functions & Signatures**:
  ```rust
  fn view (state : & AppState) -> Element < '_ , Message >
  ```

### `src/ui/views/cookies.rs` (Role: tui, Lines: 205)
- **Responsibility**: Core tui logic in src/ui/views/cookies.rs
- **Imports**: use iced :: widget :: { button , column , container , row , space , text , text_input } , use iced :: { Alignment , Element , Length } , use crate :: domain :: models :: CookieMode , use crate :: ui :: icons , use crate :: ui :: state :: { AppState , Message } , use crate :: ui :: theme 
- **Public Functions & Signatures**:
  ```rust
  fn view (state : & AppState) -> Element < '_ , Message >
  ```

### `src/ui/views/download.rs` (Role: tui, Lines: 285)
- **Responsibility**: Core tui logic in src/ui/views/download.rs
- **Imports**: use iced :: widget :: { button , column , container , row , space , text , text_input } , use iced :: { Alignment , Element , Length } , use crate :: ui :: icons , use crate :: ui :: state :: { AppState , Message , View } , use crate :: ui :: theme , use crate :: ui :: views :: episode_list 
- **Public Functions & Signatures**:
  ```rust
  fn view (state : & AppState) -> Element < '_ , Message >
  ```

### `src/ui/views/episode_list.rs` (Role: tui, Lines: 234)
- **Responsibility**: Core tui logic in src/ui/views/episode_list.rs
- **Imports**: use iced :: widget :: { column , container , image , progress_bar , row , scrollable , space , text } , use iced :: { Alignment , Color , ContentFit , Element , Length } , use crate :: domain :: models :: { EpisodeStage , ShowInfo } , use crate :: infra :: utils :: human_readable_size , use crate :: ui :: icons , use crate :: ui :: state :: { AppState , EpisodeRow , Message } , use crate :: ui :: theme 
- **Public Functions & Signatures**:
  ```rust
  fn stage (state : & AppState) -> Element < '_ , Message >
  ```

### `src/ui/views.rs` (Role: tui, Lines: 191)
- **Responsibility**: Core tui logic in src/ui/views.rs
- **Imports**: use iced :: widget :: { button , column , container , row , space , text } , use iced :: { Alignment , Element , Length } , use crate :: infra :: self_update :: current_version , use crate :: ui :: icons , use crate :: ui :: state :: { AppState , Message , View } , use crate :: ui :: theme 
- **Public Functions & Signatures**:
  ```rust
  fn view (state : & AppState) -> Element < '_ , Message >
  ```

### `src/ui.rs` (Role: tui, Lines: 5)
- **Responsibility**: Core tui logic in src/ui.rs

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
