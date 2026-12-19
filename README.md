# AERO AI Native

AERO AI is a native Windows desktop assistant written in Rust. Its interface is rendered directly by egui and wgpu. The application contains no browser, WebView, HTML, JavaScript or Node.js runtime.

## Install

Download the Windows setup executable from [Releases](https://github.com/dilmandilan367-pixel/aero-ai-/releases). Run the wizard and launch AERO AI. The installer is unsigned, so Windows may show a SmartScreen warning.

On first launch, enter your TokenRouter API key, discover models and select one. Keys are stored in Windows Credential Manager. Conversations and preferences are stored locally in the application data directory. Existing web-version conversations are not migrated automatically.

## Use

Click the floating pill or press Ctrl+Space to open or collapse AERO. Right-click the pill for settings and quit. Alt+V starts voice input when the global shortcut is available. Voice input and speech output use the Windows System.Speech components and the installed speech language. Microphone access is requested only when listening is started.

Chat supports streaming, model selection, text and image attachments, editing, regeneration, history, export and system prompts. Image support depends on the selected model. A compatible HTTPS API base can be configured in Connection settings.

## Build

Install the stable Rust toolchain and, for Windows packaging, NSIS 3. Run

```powershell
cargo test --locked
cargo build --release --locked
New-Item -ItemType Directory -Force dist
makensis installer.nsi
```

The executable is in `target/release` and the installer is in `dist`. Windows requires a supported graphics driver for wgpu. CI builds and smoke-tests installation, launch and removal.

## Architecture

- `src/app.rs` manages the native window, application state and chat.
- `src/artwork.rs` draws the AERO icon, landscape and waveform.
- `src/provider.rs` handles HTTPS model discovery and streaming.
- `src/storage.rs` stores preferences and uses Windows Credential Manager.
- `src/speech.rs` bridges to installed Windows speech components.
- `src/widgets.rs` renders native controls and Markdown.

## Contributing

Run `cargo fmt` and `cargo test --locked` before submitting changes. Never commit API keys. Report security issues through private GitHub Security Advisories.

MIT licensed.
