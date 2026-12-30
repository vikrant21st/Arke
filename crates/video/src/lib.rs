//! arke-video: what Arke and the process that plays its videos share (#37).
//!
//! Videos playing in Quick Look are decoded in a process of their own, never in Arke's: a decoder
//! that crashes or hangs costs only its video. That process is `arke.exe --video-host` (Media
//! Foundation); the app's `video_host.rs` starts, keeps and ends it.
//!
//! - [`protocol`]: the messages, one JSON object per line.
//! - [`host`]: the host's loop, which plays what Arke asks with a [`host::Player`].

// Tests may unwrap.
#![cfg_attr(
    test,
    expect(clippy::unwrap_used, reason = "a failing test should stop right there")
)]

pub mod host;
pub mod protocol;
