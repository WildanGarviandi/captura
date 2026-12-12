//! Side-effect orchestration for `wf-recorder` and its notification hook.
//!
//! Keeping these behind dedicated functions keeps the [`crate::update`] logic
//! deterministic and easy to reason about.

use crate::codec::Codec;
use crate::format::Format;
use notify_rust::Notification;
use std::process::Child;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

/// The result of spawning a recording session.
pub struct RecordingStarted {
    pub process: Child,
    /// Shared flag written by the notification thread when the user requests
    /// a stop; the main thread polls it on each [`crate::message::Message::Tick`].
    pub stop_flag: Arc<AtomicBool>,
}

/// Build the `wf-recorder` command for the given settings.
fn recording_command(
    output_path: String,
    fps: u32,
    codec: &Codec,
    region: &Option<String>,
) -> std::process::Command {
    let mut cmd = std::process::Command::new("wf-recorder");
    cmd.arg("-f").arg(&output_path);
    cmd.arg("-r").arg(fps.to_string());
    cmd.arg("-c").arg(codec.wf_arg());
    if let Some(region) = region {
        cmd.arg("-g").arg(region);
    }
    cmd
}

/// Resolve the padded output file path for the current settings.
pub fn output_path(dir: &str, name: &str, format: &Format) -> String {
    format!("{}/{}.{}", dir, name, format.ext())
}

/// Spawn the `wf-recorder` process and a notification that can stop it.
pub fn start(output_dir: &str, filename: &str, format: &Format, fps: u32, codec: &Codec, region: &Option<String>) -> Result<RecordingStarted, String> {
    let path = output_path(output_dir, filename, format);
    let mut cmd = recording_command(path, fps, codec, region);

    let child = cmd
        .spawn()
        .map_err(|e| format!("Failed to start wf-recorder: {}", e))?;

    // Create a shared stop flag for the notification thread.
    let stop_flag = Arc::new(AtomicBool::new(false));
    let thread_flag = stop_flag.clone();

    // Spawn notification with a "Stop" action button.
    std::thread::spawn(move || {
        let mut notification = Notification::new();
        notification
            .summary("Captura - Recording Active")
            .body("Click 'Stop' or the notification to stop recording.")
            .icon("media-record")
            .appname("Captura")
            .timeout(notify_rust::Timeout::Never);

        notification.action("stop", "Stop Recording");

        let handle = notification.show();
        if let Ok(nh) = handle {
            nh.wait_for_action(|action| {
                if action == "default" || action == "stop" {
                    // Kill wf-recorder
                    let _ = std::process::Command::new("pkill")
                        .arg("-INT")
                        .arg("wf-recorder")
                        .status();
                    // Signal the main thread to update GUI state
                    thread_flag.store(true, Ordering::Relaxed);
                }
            });
        }
    });

    Ok(RecordingStarted {
        process: child,
        stop_flag,
    })
}

/// Kill the recording process and wait for it to exit.
pub fn stop_process(mut child: Child) {
    let pid = child.id();
    std::thread::spawn(move || {
        let _ = std::process::Command::new("kill")
            .args(["-INT", &pid.to_string()])
            .status();
        let _ = child.wait();
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn output_path_uses_selected_directory_filename_and_format() {
        assert_eq!(
            output_path("/home/user/Videos", "capture", &Format::MP4),
            "/home/user/Videos/capture.mp4"
        );
        assert_eq!(
            output_path("/tmp", "screen", &Format::WebM),
            "/tmp/screen.webm"
        );
    }

    #[test]
    fn recording_command_builds_wf_recorder_invocation() {
        let cmd = recording_command("/tmp/out.mp4".to_string(), 30, &Codec::H264, &None);
        assert_eq!(cmd.get_program(), "wf-recorder");
        let args: Vec<&std::ffi::OsStr> = cmd.get_args().collect();
        assert_eq!(
            args,
            vec!["-f", "/tmp/out.mp4", "-r", "30", "-c", "libx264"]
        );
    }

    #[test]
    fn recording_command_appends_region_when_selected() {
        let cmd = recording_command(
            "/tmp/out.webm".to_string(),
            60,
            &Codec::VP9,
            &Some("0,0 640x480".to_string()),
        );
        let args: Vec<&std::ffi::OsStr> = cmd.get_args().collect();
        assert_eq!(
            args,
            vec![
                "-f", "/tmp/out.webm",
                "-r", "60",
                "-c", "libvpx-vp9",
                "-g", "0,0 640x480",
            ]
        );
    }
}
