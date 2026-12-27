//! Low-light, procedural animation for Nocturne.
//!
//! [Scene] selects the drawing. [Frame] reuses an allocation for a sequence
//! of [Stroke] instances. Each instance encodes a line, a point, or a soft glow.
//! Use [Playback] to schedule an entire session, or sample a scene directly.
//!
//! ```
//! use winsaver::{Frame, Playback, Scene, Settings};
//!
//! let mut frame = Frame::default();
//! let session = Playback::new(Settings::default(), 123, Some(Scene::Trefoil));
//! let sample = session.sample(3.0).unwrap();
//! let lines = frame.render(sample.scene, 1920, 1080, sample.time, sample.seed);
//! assert!(!lines.is_empty());
//! // Clear to black, then draw the instances at sample.brightness.
//! assert!(session.sample(600.0).is_none()); // Present black once and idle.
//! ```
//!
//! The geometry and playback modules use the standard library. On Windows
//! the optional drawing step is provided by the Direct3D 11 GPU module.
mod canvas;
#[cfg(windows)]
pub mod gpu;
mod playback;
mod scenes;

pub use canvas::{Frame, Stroke};
pub use playback::{Playback, Sample, Settings};
pub use scenes::Scene;
