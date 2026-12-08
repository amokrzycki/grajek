use crate::youtube::MAX_TITLE_CHARS;
use std::time::Duration;

/// What yt-dlp reported about a track, taken from the same extraction as the stream.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TrackInfo {
    pub title: Option<String>,
    pub channel: Option<String>,
    pub duration: Option<Duration>,
    pub seekable: bool,
}

impl TrackInfo {
    /// Normalizes untrusted yt-dlp fields; a missing or nonsensical value becomes `None`.
    pub(super) fn from_ytdlp(
        title: Option<&str>,
        channel: Option<&str>,
        seconds: Option<f64>,
    ) -> Self {
        Self {
            title: normalized_text(title),
            channel: normalized_text(channel),
            duration: seconds
                .and_then(|seconds| Duration::try_from_secs_f64(seconds).ok())
                .filter(|duration| !duration.is_zero()),
            seekable: false,
        }
    }
}

/// Collapses whitespace, drops empty text and caps the length on a character boundary.
fn normalized_text(value: Option<&str>) -> Option<String> {
    value
        .map(|value| value.split_whitespace().collect::<Vec<_>>().join(" "))
        .filter(|value| !value.is_empty())
        .map(|value| {
            if value.chars().count() > MAX_TITLE_CHARS {
                let cut: String = value.chars().take(MAX_TITLE_CHARS).collect();
                format!("{}…", cut.trim_end())
            } else {
                value
            }
        })
}
