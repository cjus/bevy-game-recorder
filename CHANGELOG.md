# Changelog

All notable changes to this project are documented here. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/), and the project uses [Semantic Versioning](https://semver.org/).

## [Unreleased]

- Add `RecordingConfig::request_permission` (off by default) and `RecordingSession::request_permission()`: ask macOS for the Screen & System Audio Recording permission, so its prompt appears and the app is listed in System Settings. The message shown without the permission now says what to do for a rebuilt app too.
- Add `Recorder::record()`: start a recording while the game runs, as often as wanted, one at a time. `RecordingSession::start()` no longer refuses a second recording once the first is finished or has failed. The demo records again with **R**.
- Add `Recorder::hold()` and `Recorder::start()`: a game can keep the recording from starting by itself and start it when it is ready, so loading stays out of the video.
- Fix a recording with sound but almost no picture on macOS 27: with a capture queue of three frames the stream delivered four frames and then none, without an error. The queue is now eight, ScreenCaptureKit's default and maximum.

## [0.1.1]

- Build the API docs on docs.rs for Linux. The 0.1.0 build targeted macOS and failed because a dependency's C build script passed Apple compiler flags to Linux's `cc`. No code changes.

## [0.1.0]

First public release.

- `RecordingSession` and `RecordingConfig`: record one window of the current process, with its application's audio, to an H.264 MP4 through ScreenCaptureKit's `SCRecordingOutput` (macOS 15+).
- `RecorderPlugin` and `Recorder` for Bevy 0.20: opt-in recording, visible state in the window title, `stop()` and `quit()`.
- The video shows the window's content without its title bar, in the window's shape within the configured size, and follows resizes and full screen.
- Window close, ⌘Q, the Dock's Quit, logout and Ctrl+C all finalize the MP4 before the app quits.
- Staged output with non-overwriting publication; failures are reported and partial output is kept for inspection.
- Demo app, permission preflight example and a script to build a signed demo bundle.

[Unreleased]: https://github.com/cjus/bevy-game-recorder/compare/v0.1.1...HEAD
[0.1.1]: https://github.com/cjus/bevy-game-recorder/compare/v0.1.0...v0.1.1
[0.1.0]: https://github.com/cjus/bevy-game-recorder/releases/tag/v0.1.0
