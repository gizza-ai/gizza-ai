//! ffmpeg via the system binary, implementing the shared FfmpegService trait.
use std::sync::Arc;

use gizza_ai_block_utils::ffmpeg::{ExecArgs, ExecResult, FfmpegError, FfmpegService};

pub struct NativeFfmpegService;

impl NativeFfmpegService {
    pub fn arc() -> Arc<dyn FfmpegService> {
        Arc::new(NativeFfmpegService)
    }
}

#[async_trait::async_trait]
impl FfmpegService for NativeFfmpegService {
    async fn exec(&self, args: ExecArgs) -> Result<ExecResult, FfmpegError> {
        let dir = tempfile::tempdir()
            .map_err(|e| FfmpegError::Bridge(format!("tempdir: {e}")))?;
        for (name, bytes) in &args.inputs {
            std::fs::write(dir.path().join(name), bytes)
                .map_err(|e| FfmpegError::Bridge(format!("write {name}: {e}")))?;
        }
        // ExecArgs.args is the ffmpeg argv WITHOUT the leading "ffmpeg" binary name
        // (the skill block builds e.g. ["-i","in.png","-vf","scale=...","out.png"]).
        let output = std::process::Command::new("ffmpeg")
            .args(&args.args)
            .current_dir(dir.path())
            .output();
        let output = match output {
            Ok(o) => o,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(FfmpegError::Bridge(
                    "`ffmpeg` not found on PATH — install ffmpeg to use this tool".into(),
                ))
            }
            Err(e) => return Err(FfmpegError::Bridge(format!("spawn ffmpeg: {e}"))),
        };
        let out_bytes = std::fs::read(dir.path().join(&args.output)).unwrap_or_default();
        // ffmpeg exits 0 when it was asked for a file but had nothing to put in it
        // (a frame past the end of the clip). That is a failure, not an empty
        // success. Analysis runs (`-f null -`) never name `args.output`.
        let wanted_file = args.args.contains(&args.output);
        if output.status.success() && wanted_file && out_bytes.is_empty() {
            return Ok(ExecResult {
                exit_code: 1,
                output: out_bytes,
                log: "ffmpeg produced no output: the requested time, range or stream may not exist in the input".into(),
            });
        }
        let mut log = String::from_utf8_lossy(&output.stderr).into_owned();
        if !output.status.success() && wanted_file {
            log = error_lines(&log);
        }
        Ok(ExecResult {
            exit_code: output.status.code().unwrap_or(-1),
            output: out_bytes,
            log,
        })
    }
}

/// The last few lines of a failed run's log. ffmpeg opens with a long version
/// banner, and callers show only the start of the log, so the actual error at the
/// end was never visible.
fn error_lines(log: &str) -> String {
    let lines: Vec<&str> = log.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    lines[lines.len().saturating_sub(3)..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn exec(args: &[&str], output: &str) -> Option<ExecResult> {
        // The tools need a system ffmpeg; so does this test.
        std::process::Command::new("ffmpeg").arg("-version").output().ok()?;
        let args = ExecArgs {
            args: args.iter().map(|s| s.to_string()).collect(),
            inputs: Default::default(),
            output: output.into(),
        };
        let rt = tokio::runtime::Builder::new_current_thread().build().unwrap();
        Some(rt.block_on(NativeFfmpegService.exec(args)).unwrap())
    }
    const CLIP: [&str; 4] = ["-f", "lavfi", "-i", "color=red:s=16x16:d=1"];

    #[test]
    fn seeking_past_the_end_is_a_failure() {
        let run = |t: &str| {
            let mut a = CLIP.to_vec();
            a.extend(["-ss", t, "-frames:v", "1", "out.png"]);
            exec(&a, "out.png")
        };
        let Some(ok) = run("0") else { return };
        assert_eq!(ok.exit_code, 0);
        assert!(ok.output.starts_with(b"\x89PNG"));
        let past = run("9999").unwrap();
        assert_ne!(past.exit_code, 0);
        assert!(past.log.contains("no output"), "{}", past.log);
    }

    #[test]
    fn analysis_runs_without_a_file_still_succeed() {
        let mut a = CLIP.to_vec();
        a.extend(["-f", "null", "-"]);
        if let Some(r) = exec(&a, "") {
            assert_eq!(r.exit_code, 0);
            assert!(!r.log.is_empty());
        }
    }

    #[test]
    fn failures_report_the_error_not_the_banner() {
        if let Some(r) = exec(&["-i", "missing.png", "out.png"], "out.png") {
            assert_ne!(r.exit_code, 0);
            assert!(!r.log.contains("ffmpeg version"), "{}", r.log);
            assert!(r.log.contains("missing.png"), "{}", r.log);
        }
    }
}
