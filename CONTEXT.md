# Copyboard - Project Context

## Overview
**Copyboard** is a cross-platform (Windows/Linux) clipboard synchronization application built with **Tauri 2.0**, **React**, and **Rust**. It uses **Dropbox** as the cloud storage backend to sync clipboard content across multiple devices in real-time (~3.2s total sync time).

## Technology Stack

### Frontend
- **Framework**: React 18.3 + TypeScript
- **Build Tool**: Vite 6.0
- **UI Framework**: Tauri 2.0
- **Node**: 24.11.1 (managed via Volta)

### Backend (Rust)
- **Framework**: Tauri 2.0
- **Clipboard**: arboard 3.5.0
- **HTTP Client**: reqwest 0.12.15 (with blocking + json features)
- **HTTP Server**: tiny_http 0.12.0 (for OAuth callback)
- **Serialization**: serde 1.0.219, serde_json 1.0.140
- **Other**: chrono, dirs, dotenv, once_cell, url, urlencoding

## Architecture

### Project Structure
```
copyboard/
├── src/                          # React frontend
│   ├── App.tsx                   # Main React component (basic greet demo)
│   ├── App.css
│   ├── main.tsx
│   └── assets/
├── src-tauri/                    # Rust backend
│   ├── src/
│   │   ├── main.rs              # Entry point (calls lib.rs::run())
│   │   ├── lib.rs               # App setup, tray icon, clipboard init
│   │   ├── commands.rs          # Tauri commands (greet)
│   │   ├── adapters/
│   │   │   └── auth_adapter.rs  # OAuth URL building, token parsing
│   │   ├── api/
│   │   │   └── dropbox.rs       # Dropbox API client (upload, download, longpoll, auth)
│   │   ├── config/
│   │   │   ├── config.rs        # AppConfig struct
│   │   │   ├── globals.rs       # Global CONFIG lazy static
│   │   │   └── local_config.rs  # DROPBOX_KEY & DROPBOX_SECRET (git-ignored)
│   │   ├── models/
│   │   │   ├── clipboard.rs     # Shared clipboard types
│   │   │   ├── token.rs         # TokenData, TokenResponse
│   │   │   └── dropbox_file.rs  # FolderResponse, LongpollResponse
│   │   ├── services/
│   │   │   ├── auth_service.rs  # OAuth flow, token refresh, get_token()
│   │   │   ├── clipboard_service.rs  # Local clipboard monitoring
│   │   │   └── cloud_service.rs      # Dropbox file watcher (longpoll)
│   │   └── utils/
│   │       └── file_utils.rs    # Token file I/O, temp file creation
│   ├── html/
│   │   └── oauth_success.html   # OAuth success page
│   ├── capabilities/
│   │   └── default.json
│   ├── Cargo.toml
│   └── tauri.conf.json          # Window config (hidden on start), tray icon
├── index.html
├── package.json
├── vite.config.ts
└── README.md
```

## Core Functionality

### 1. Authentication (OAuth 2.0 with Dropbox)
**File**: `src-tauri/src/services/auth_service.rs`

- **Flow**:
  1. On app start, check for existing token in `~/.config/copyboard/token.json`
  2. If missing/expired, build OAuth URL via `AuthAdapter`
  3. Start local HTTP server on `localhost:53682` to catch callback
  4. Open browser to Dropbox OAuth consent page
  5. Receive authorization code, exchange for access + refresh token
  6. Save token with expiration timestamp
  7. Auto-refresh token when expired using refresh token

- **Key Functions**:
  - `handle_auth(app: &App)` - Entry point, orchestrates OAuth flow
  - `get_token() -> Result<String, Box<dyn Error>>` - Returns valid access token (auto-refreshes if needed)
  - `listen_for_auth_code()` - Spawns HTTP server thread
  - `log_in(code: String)` - Exchanges code for tokens

### 2. Clipboard Monitoring
**File**: `src-tauri/src/services/clipboard_service.rs`

- **Strategy**: Poll local clipboard every 500ms
- **Logic**:
  1. Compare current clipboard with last known value
  2. If changed, create temp file with content
  3. Upload to Dropbox at `/clipboard.txt` (overwrite mode)
  4. Set `file_pushed` flag to prevent download loop
  
- **Key Functions**:
  - `start_clipboard_watcher(info: &StartClipboardWatcherInfo)` - Spawns monitoring thread
  - `handle_clipboard_iteration()` - Main polling logic
  - `upadate_clipboard()` - Updates local clipboard from remote content

### 3. Cloud Sync (Dropbox Longpoll)
**File**: `src-tauri/src/services/cloud_service.rs`

- **Strategy**: Use Dropbox's longpoll API to detect remote file changes
- **Flow**:
  1. Call `/files/list_folder` to get initial cursor
  2. Call `/files/list_folder/longpoll` with cursor (480s timeout)
  3. On change detected:
     - If `file_pushed` flag is set, skip (local change)
     - Otherwise, download new content and update clipboard
  4. Call `/files/list_folder/continue` to update cursor
  5. Repeat loop

- **Performance**:
  - File update: ~1s
  - Change detection: ~1s
  - File download: ~1.2s
  - **Total sync time**: ~3.2s

### 4. Dropbox API Client
**File**: `src-tauri/src/api/dropbox.rs`

Implements Dropbox HTTP API v2 endpoints:
- `login(code: String)` - OAuth token exchange
- `refresh_token(refresh_token: String)` - Refresh access token
- `upload_file(access_token, file)` - Upload to `/clipboard.txt`
- `download_file(token)` - Download from `/clipboard.txt`
- `get_clipboard_file(token)` - List folder (initial cursor)
- `cursor_continue(token, cursor)` - Update cursor
- `longpoll(cursor)` - Block until changes (480s timeout)

### 5. System Tray Integration
**File**: `src-tauri/src/lib.rs` - `setup_tray()`

- **Menu Items**:
  - Open - Show main window
  - Hide - Hide main window
  - Quit - Exit application

- Main window is **hidden by default** (tray-only app)

## Configuration

### Development Setup
Create `src-tauri/src/config/local_config.rs`:
```rust
pub const DROPBOX_KEY: &str = "<your_app_key>";
pub const DROPBOX_SECRET: &str = "<your_app_secret>";
```

**Note**: This file is git-ignored and required only for development. Get credentials from [Dropbox App Console](https://www.dropbox.com/developers/apps).

### Runtime Config Files
- **Token Storage**: `~/.config/copyboard/token.json` (Windows: `%APPDATA%/copyboard/token.json`)
- **Format**:
  ```json
  {
    "access_token": "...",
    "refresh_token": "...",
    "expires_at": "1731700000"
  }
  ```

## Build & Development

### Commands
```bash
# Development (hot reload)
npm run dev

# Build frontend
npm run build

# Tauri dev mode
npm run tauri dev

# Build production binaries
npm run tauri build
```

### Build Outputs
- **Windows**: `.exe` or `.msi` installers
- **Linux**: `.deb`, `.AppImage`, or `.rpm` packages

## Known Limitations & Roadmap

### Current Limitations
1. **Text Only**: Only plain text clipboard content (no images/rich text)
2. **Single File**: Uses single `/clipboard.txt` file (no history)
3. **No Encryption**: Content stored in plain text on Dropbox
4. **Polling Overhead**: 500ms clipboard polling (CPU usage)
5. **OAuth in Console**: Dropbox console may not work in Chrome

### Planned Features
- [ ] End-to-end encryption for clipboard content
- [ ] Image and rich text clipboard support
- [ ] GUI for configuration and status monitoring
- [ ] Alternative backends (Microsoft Graph) for better real-time performance
- [ ] Clipboard history

## Security Considerations
- Sensitive credentials stored in `local_config.rs` (git-ignored)
- Access tokens auto-refresh via secure refresh tokens
- OAuth callback on `localhost:53682` (local only)
- No credential storage in frontend code
- Token file stored in OS-specific config directory

## Recent Changes (Git History)
```
5ceb8b2 - Add local_config.rs to store sensitive variables
fc7d41d - Cleanup imports
22050dd - Move app key and secret to dotenv (Regenerated them)
e3d21d2 - Add description to Readme
b678aad - Improve performance
```

## Dependencies of Note

### Rust Crates
- **arboard**: Cross-platform clipboard access
- **tiny_http**: Lightweight HTTP server for OAuth callback
- **reqwest**: HTTP client with blocking API (Dropbox calls)
- **serde/serde_json**: JSON serialization for API responses
- **chrono**: Timestamp handling for token expiration
- **dirs**: OS-specific directory paths
- **once_cell**: Lazy static config initialization

### Frontend
- **@tauri-apps/api**: Tauri JavaScript bindings
- **@tauri-apps/plugin-opener**: Open URLs in browser
- **@tauri-apps/plugin-shell**: Shell command execution

## Debugging Tips
1. Check token file: `~/.config/copyboard/token.json`
2. OAuth callback: Watch `localhost:53682` traffic
3. Dropbox API errors logged to stdout with status + message
4. Clipboard watcher runs every 500ms (look for CPU spikes)
5. Longpoll timeouts are normal (480s wait time)

## Code Conventions
- **Rust**: snake_case for functions/variables, PascalCase for types
- **Error Handling**: `Result<T, Box<dyn Error>>` for recoverable errors, `.unwrap()` for infallible operations
- **Threading**: `std::thread::spawn` for background tasks (clipboard watcher, file watcher, OAuth server)
- **Shared State**: `Arc<Mutex<T>>` for clipboard and state sharing across threads
- **Frontend**: Currently minimal (basic Tauri + React demo), main functionality is backend

## Testing & Verification
- No automated tests currently
- Manual testing workflow:
  1. Copy text on Device A
  2. Wait ~3-4 seconds
  3. Verify clipboard on Device B
  4. Check Dropbox for `/clipboard.txt` updates

## Important Notes
- Window starts **hidden** (tray-only by default)
- Main React UI is placeholder (greet demo)
- All core logic in Rust backend
- Requires active Dropbox account
- Cross-device sync requires internet connection
