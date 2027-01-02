//! Speech to text through the host's `whisper-server` (`docs/AI_INTERVIEWER.md` §1.4, C1).
//!
//! Only the segment-timestamp mode is used: with timestamps off (`-nt`, or `no_timestamps`
//! in the request) whisper.cpp dropped a whole sentence at every 30-second window boundary in
//! the §1.4 measurement. So the request always says `no_timestamps=false` (it overrides a
//! server started with `-nt`) and a reply whose segments lack `start`/`end` is refused.
//!
//! The audio is passed through as recorded (`--convert` on the server runs ffmpeg). It is
//! never stored or logged (decision 5): only its kind and size are.

use std::fmt::Write as _;

use serde::{Deserialize, Serialize};

/// Largest recording: 10 min 30 s at the browser's opus/AAC bitrates with room to spare (§4 T5).
pub const MAX_AUDIO_BYTES: usize = 12 * 1024 * 1024;
/// Longest talk accepted (seconds): the 10-minute slot plus 30 s.
pub const MAX_AUDIO_SECONDS: f64 = 630.0;

/// The container formats `MediaRecorder` produces on iOS (`audio/mp4`) and Chrome/Firefox
/// (`audio/webm`, `audio/ogg`), plus WAV for tests and uploads. Checked by magic bytes, not
/// only by the declared type.
#[must_use]
pub fn audio_kind(bytes: &[u8], content_type: &str) -> Option<&'static str> {
    let declared = content_type
        .split(';')
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase();
    let sniffed = if bytes.starts_with(&[0x1A, 0x45, 0xDF, 0xA3]) {
        "webm"
    } else if bytes.len() >= 12 && &bytes[4..8] == b"ftyp" {
        "mp4"
    } else if bytes.starts_with(b"OggS") {
        "ogg"
    } else if bytes.len() >= 12 && bytes.starts_with(b"RIFF") && &bytes[8..12] == b"WAVE" {
        "wav"
    } else {
        return None;
    };
    let matches = match sniffed {
        "webm" => declared == "audio/webm",
        "mp4" => matches!(declared.as_str(), "audio/mp4" | "audio/x-m4a" | "audio/aac"),
        "ogg" => declared == "audio/ogg",
        _ => matches!(
            declared.as_str(),
            "audio/wav" | "audio/x-wav" | "audio/wave"
        ),
    };
    matches.then_some(sniffed)
}

/// `multipart/form-data` for whisper-server's `/inference`: the file and the fixed options.
/// Built by hand (four fields) rather than pulling in reqwest's multipart feature.
#[must_use]
pub fn multipart(audio: &[u8], kind: &str) -> (String, Vec<u8>) {
    let boundary = boundary_for(audio);
    let mut head = String::new();
    for (name, value) in [
        ("response_format", "verbose_json"),
        ("no_timestamps", "false"),
        ("temperature", "0"),
        ("language", "ko"),
    ] {
        let _ = write!(
            head,
            "--{boundary}\r\nContent-Disposition: form-data; name=\"{name}\"\r\n\r\n{value}\r\n"
        );
    }
    let _ = write!(
        head,
        "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"talk.{kind}\"\r\n\
         Content-Type: application/octet-stream\r\n\r\n"
    );
    let mut body = head.into_bytes();
    body.extend_from_slice(audio);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

/// A boundary that does not occur in `audio`: derived from its hash, and checked.
fn boundary_for(audio: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let mut seed = Sha256::digest(audio).to_vec();
    loop {
        let hex: String = seed.iter().take(16).fold(String::new(), |mut s, b| {
            let _ = write!(s, "{b:02x}");
            s
        });
        let b = format!("study-stt-{hex}");
        if !audio.windows(b.len()).any(|w| w == b.as_bytes()) {
            return b;
        }
        seed = Sha256::digest(&seed).to_vec();
    }
}

/// One timed piece of the transcript.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Segment {
    pub start: f64,
    pub end: f64,
    pub text: String,
}

/// What the recording said and when.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Transcript {
    /// Length of the recording in seconds (whisper's, after conversion).
    pub duration: f64,
    pub segments: Vec<Segment>,
}

impl Transcript {
    /// The whole text, one segment per line.
    #[must_use]
    pub fn text(&self) -> String {
        self.segments
            .iter()
            .map(|s| s.text.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    }
}

#[derive(Deserialize)]
struct VerboseJson {
    duration: f64,
    #[serde(default)]
    text: String,
    #[serde(default)]
    segments: Vec<VerboseSegment>,
}

/// `start`/`end` are required: a server in no-timestamp mode leaves them out, and that mode
/// loses sentences (module docs).
#[derive(Deserialize)]
struct VerboseSegment {
    start: f64,
    end: f64,
    text: String,
}

/// Parses and checks a `verbose_json` reply.
///
/// # Errors
///
/// A short reason when the reply has no timestamps, times that go backwards or past the
/// end, or text without segments.
pub fn parse_verbose(body: &[u8]) -> Result<Transcript, String> {
    let v: VerboseJson = serde_json::from_slice(body).map_err(|e| {
        if e.to_string().contains("missing field `start`")
            || e.to_string().contains("missing field `end`")
        {
            "segments without timestamps (whisper-server in -nt mode?)".to_owned()
        } else {
            format!(
                "bad verbose_json at line {} column {}",
                e.line(),
                e.column()
            )
        }
    })?;
    if !v.duration.is_finite() || v.duration <= 0.0 {
        return Err("no duration".into());
    }
    let segments: Vec<Segment> = v
        .segments
        .into_iter()
        .map(|s| Segment {
            start: s.start,
            end: s.end,
            text: s.text.trim().chars().filter(|c| !c.is_control()).collect(),
        })
        .filter(|s| !s.text.is_empty())
        .collect();
    if segments.is_empty() && !v.text.trim().is_empty() {
        return Err("text without segments".into());
    }
    let mut last = 0.0_f64;
    for s in &segments {
        let ok = s.start.is_finite()
            && s.end.is_finite()
            && s.start >= last - 0.05
            && s.end >= s.start
            && s.end <= v.duration + 1.0;
        if !ok {
            return Err("segment times out of order".into());
        }
        last = s.end;
    }
    // A last segment may end a little past the recording: clamp, so speech ≤ length.
    let segments = segments
        .into_iter()
        .map(|s| Segment {
            start: s.start.min(v.duration),
            end: s.end.min(v.duration),
            text: s.text,
        })
        .collect();
    Ok(Transcript {
        duration: v.duration,
        segments,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn audio_is_sniffed_and_must_match_its_declared_type() {
        let webm = [0x1A, 0x45, 0xDF, 0xA3, 0, 0, 0, 0];
        let mp4 = *b"\0\0\0\x18ftypM4A \0\0\0\0";
        assert_eq!(audio_kind(&webm, "audio/webm;codecs=opus"), Some("webm"));
        assert_eq!(audio_kind(&mp4, "audio/mp4"), Some("mp4"));
        assert_eq!(audio_kind(b"OggS\0\0", "audio/ogg"), Some("ogg"));
        assert_eq!(
            audio_kind(b"RIFF\0\0\0\0WAVEfmt ", "audio/wav"),
            Some("wav")
        );
        assert_eq!(
            audio_kind(&webm, "audio/mp4"),
            None,
            "declared type must match"
        );
        assert_eq!(audio_kind(b"GIF89a......", "audio/webm"), None);
    }

    #[test]
    fn the_request_always_asks_for_timestamps() {
        let (ct, body) = multipart(b"AUDIO", "webm");
        let text = String::from_utf8_lossy(&body);
        let boundary = ct.split("boundary=").nth(1).unwrap();
        assert!(text.contains("name=\"response_format\"\r\n\r\nverbose_json\r\n"));
        assert!(text.contains("name=\"no_timestamps\"\r\n\r\nfalse\r\n"));
        assert!(text.contains("filename=\"talk.webm\""));
        assert!(text.ends_with(&format!("AUDIO\r\n--{boundary}--\r\n")));
    }

    #[test]
    fn replies_without_timestamps_are_refused() {
        // What whisper-server returns with no_timestamps=true (measured, §1.4).
        let nt = br#"{"duration": 8.4, "text": " a", "segments": [{"id": 0, "text": " a"}]}"#;
        assert!(parse_verbose(nt).unwrap_err().contains("-nt"));
        let no_segments = br#"{"duration": 8.4, "text": " a"}"#;
        assert!(parse_verbose(no_segments).is_err());
        let backwards = br#"{"duration": 9, "segments": [{"start": 3, "end": 4, "text": "a"}, {"start": 1, "end": 2, "text": "b"}]}"#;
        assert!(parse_verbose(backwards).is_err());
        let ok = br#"{"duration": 8.4, "text": "a b", "segments": [{"start": 0.0, "end": 3.9, "text": " a"}, {"start": 4.4, "end": 8.0, "text": " b\u0007"}]}"#;
        let t = parse_verbose(ok).unwrap();
        assert_eq!(t.text(), "a\nb");
        assert!((t.duration - 8.4).abs() < 1e-9);
        // A last segment a little past the end is clamped to the recording.
        let past = br#"{"duration": 10, "segments": [{"start": 9.5, "end": 10.8, "text": "a"}]}"#;
        assert!((parse_verbose(past).unwrap().segments[0].end - 10.0).abs() < 1e-9);
    }
}
