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
