//! The orchestrator: one [`Host`] owns the setup, the engine, the plugin instances and the
//! backend, and is the only thing the window talks to. [`RealHost`] wires them; [`FakeHost`]
//! serves prototype v5's example data with simulated meters, for the app's tests and the
//! look gate, with no audio at all.
//!
//! Every method of [`Host`] runs on the UI thread. The engine's tick runs on the backend's
//! data thread (or, on the null backend, inside [`Host::poll`]); the host reaches it only
//! through `Engine::prepare`, `Engine::reap`, `Engine::set_rate`, `Engine::set_up_again` and
//! the meters, stats, DSP counters and problems it reads.
//!
//! See `docs/reference/host.md`.

mod apps;
mod audio;
mod autosave;
mod fake;
mod host;
mod load;
mod real;
mod undo;

pub use audio::AudioBackend;
pub use fake::{FAKE_BUNDLE_MS, FAKE_SCAN, FakeHost};
pub use host::{
    AppPresence, BackendState, ChannelLevels, Host, HostError, HostEvent, MeterFrame, StatsFrame,
    Stereo, UNDO_TOAST,
};
pub use real::{BootOptions, RealHost, SCAN_PROGRESS_EVERY, answer_scan};
/// An insert playing as a pass-through, and why: what [`Host::problems`] lists.
pub use vixmix_engine::InsertProblem;
/// How [`BootOptions::plugin_scan`] describes a bundle: in process, or through a child command.
pub use vixmix_plugins::{Describe, ScanCommand};
/// What [`HostEvent::PluginScan`] and [`Host::failed_plugins`] carry.
pub use vixmix_plugins::{FailedBundle, ScanProgress};
