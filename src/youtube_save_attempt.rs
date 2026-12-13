use std::io::{self, Read};
use std::process::{Command, Output, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread;
use std::time::{Duration, Instant};

pub fn should_retry(result: &io::Result<Output>) -> bool {
    let output = match result {
        Ok(output) if !output.status.success() => output,
        Err(error) => return error.kind() == io::ErrorKind::TimedOut,
        _ => return false,
    };
    let error = String::from_utf8_lossy(&output.stderr).to_ascii_lowercase();
    [
        "requested format is not available",
        "no video formats found",
        "http error 403",
        "http error 404",
        "http error 500",
        "http error 502",
        "http error 503",
        "http error 504",
        "read timed out",
        "connection reset",
        "unable to download video data",
        "downloaded file is empty",
    ]
    .iter()
    .any(|message| error.contains(message))
}

fn capture(mut pipe: impl Read, activity: &AtomicU64) -> io::Result<Vec<u8>> {
    let mut result = Vec::new();
    let mut buffer = [0; 8192];
    loop {
        let count = pipe.read(&mut buffer)?;
        if count == 0 {
            return Ok(result);
        }
        activity.fetch_add(1, Ordering::Relaxed);
        result.extend_from_slice(&buffer[..count]);
        if result.len() > 32768 {
            result.drain(..result.len() - 16384);
        }
    }
}

pub fn run(command: &mut Command, idle_limit: Duration) -> io::Result<Output> {
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    let mut child = command
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    let stdout = child.stdout.take().expect("piped stdout");
    let stderr = child.stderr.take().expect("piped stderr");
    let activity = AtomicU64::new(0);
    thread::scope(|scope| {
        let out = scope.spawn(|| capture(stdout, &activity));
        let err = scope.spawn(|| capture(stderr, &activity));
        let mut seen = 0;
        let mut last_activity = Instant::now();
        loop {
            if let Some(status) = child.try_wait()? {
                return Ok(Output {
                    status,
                    stdout: out
                        .join()
                        .map_err(|_| io::Error::other("stdout reader"))??,
                    stderr: err
                        .join()
                        .map_err(|_| io::Error::other("stderr reader"))??,
                });
            }
            let now = activity.load(Ordering::Relaxed);
            if now != seen {
                seen = now;
                last_activity = Instant::now();
            } else if last_activity.elapsed() >= idle_limit {
                // The macOS bundled executable can launch a child that inherits both pipes.
                #[cfg(unix)]
                Command::new("/bin/kill")
                    .args(["-KILL", &format!("-{}", child.id())])
                    .status()?;
                if child.try_wait()?.is_none() {
                    child.kill()?;
                }
                child.wait()?;
                return Err(io::Error::new(io::ErrorKind::TimedOut, "yt-dlp stalled"));
            }
            thread::sleep(Duration::from_millis(100));
        }
    })
}

pub fn is_video(format: &str) -> bool {
    matches!(format, "mp4" | "avi" | "mov" | "mkv")
}

pub fn configure_streams(
    cmd: &mut Command,
    media: &crate::youtube_playback::Media,
    format: &str,
) -> Result<(), String> {
    cmd.args([
        "-nostdin",
        "-loglevel",
        "error",
        "-xerror",
        "-y",
        "-rw_timeout",
        "15000000",
        "-i",
        &media.primary,
    ]);
    if is_video(format) {
        if let Some(audio) = &media.audio {
            cmd.args([
                "-rw_timeout",
                "15000000",
                "-i",
                audio,
                "-map",
                "0:v:0",
                "-map",
                "1:a:0",
                "-shortest",
            ]);
        } else {
            cmd.args(["-map", "0:v:0", "-map", "0:a:0"]);
        }
    } else {
        cmd.args(["-map", "0:a:0"]);
    }
    configure_output(cmd, format)
}

pub fn configure_output(ffmpeg_command: &mut Command, format: &str) -> Result<(), String> {
    match format {
        "mp3" => {
            ffmpeg_command.args(["-vn", "-c:a", "libmp3lame", "-b:a", "192k"]);
        }
        "mp4" => {
            ffmpeg_command.args(["-c", "copy", "-movflags", "+faststart"]);
        }
        "wav" => {
            ffmpeg_command.args(["-vn", "-c:a", "pcm_s16le", "-f", "wav"]);
        }
        "aiff" => {
            ffmpeg_command.args(["-vn", "-c:a", "pcm_s16be", "-f", "aiff"]);
        }
        "m4a" | "m4b" => {
            ffmpeg_command.args(["-vn", "-c:a", "aac", "-b:a", "192k", "-f", "ipod"]);
        }
        "flac" => {
            ffmpeg_command.args(["-vn", "-c:a", "flac", "-f", "flac"]);
        }
        "avi" => {
            ffmpeg_command.args([
                "-c:v",
                "mpeg4",
                "-q:v",
                "3",
                "-c:a",
                "libmp3lame",
                "-b:a",
                "192k",
                "-f",
                "avi",
            ]);
        }
        "mov" => {
            ffmpeg_command.args([
                "-c:v", "mpeg4", "-q:v", "3", "-c:a", "aac", "-b:a", "192k", "-f", "mov",
            ]);
        }
        "mkv" => {
            ffmpeg_command.args([
                "-c:v", "mpeg4", "-q:v", "3", "-c:a", "aac", "-b:a", "192k", "-f", "matroska",
            ]);
        }
        _ => {
            return Err(format!("Formato YouTube non supportato: {format}"));
        }
    }
    Ok(())
}

#[test]
fn native_maps_require_sound_for_all_video_exports() {
    for format in [
        "mp4", "mov", "mkv", "avi", "mp3", "wav", "aiff", "m4a", "m4b", "flac",
    ] {
        for split in [true, false] {
            let mut media = crate::youtube_playback::Media::from("primary");
            media.audio = split.then(|| "alternate".into());
            let mut command = Command::new("converter");
            configure_streams(&mut command, &media, format).unwrap();
            let args = command
                .get_args()
                .map(|arg| arg.to_str().unwrap())
                .collect::<Vec<_>>();
            let video = ["mp4", "mov", "mkv", "avi"].contains(&format);
            assert_eq!(args.contains(&"0:v:0"), video);
            assert_eq!(args.contains(&"alternate"), video && split);
            assert!(args.contains(&if video && split { "1:a:0" } else { "0:a:0" }));
            assert_eq!(args.contains(&"-vn"), !video);
        }
    }
}
