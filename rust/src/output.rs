//! JSON output types and exit codes.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    InvalidUrl,
    NoYtdlp,
    NoCaptions,
    Timeout,
    Io,
}

impl Code {
    pub fn as_str(self) -> &'static str {
        match self {
            Code::InvalidUrl => "invalid_url",
            Code::NoYtdlp => "no_ytdlp",
            Code::NoCaptions => "no_captions",
            Code::Timeout => "timeout",
            Code::Io => "io",
        }
    }

    pub fn exit_code(self) -> i32 {
        match self {
            Code::InvalidUrl => 2,
            Code::NoYtdlp => 3,
            Code::NoCaptions => 4,
            Code::Timeout => 5,
            Code::Io => 6,
        }
    }
}

/// A failure with a code and a message.
#[derive(Debug)]
pub struct Failure {
    pub code: Code,
    pub message: String,
}

impl Failure {
    pub fn new(code: Code, message: impl Into<String>) -> Self {
        Failure {
            code,
            message: message.into(),
        }
    }

    pub fn io(err: impl std::fmt::Display) -> Self {
        Failure::new(Code::Io, err.to_string())
    }

    pub fn to_json(&self) -> String {
        serde_json::json!({
            "ok": false,
            "code": self.code.as_str(),
            "message": self.message,
        })
        .to_string()
    }
}

#[derive(Debug, Serialize)]
pub struct Stats {
    pub lines: usize,
    pub words: usize,
    pub characters: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Success {
    pub ok: bool,
    pub url: String,
    pub video_id: String,
    pub title: String,
    pub session_dir: String,
    pub vtt_path: String,
    pub transcript_path: String,
    pub note_filename: String,
    pub stats: Stats,
    pub text: String,
}
