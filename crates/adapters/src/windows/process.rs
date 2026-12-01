use std::path::Path;
use std::process::{Command, Stdio};

use gaming_core::error::{CoreError, CoreResult};

/// Launches an executable directly with explicit argument vectors (no `cmd /c` shell concatenation).
pub fn launch_process(
    executable: &Path,
    args: &[String],
    working_dir: Option<&Path>,
) -> CoreResult<()> {
    let mut cmd = Command::new(executable);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());

    if let Some(dir) = working_dir {
        if dir.is_dir() {
            cmd.current_dir(dir);
        }
    }

    cmd.spawn()
        .map_err(|e| CoreError::LaunchFailed(format!("Failed to spawn process: {e}")))?;
    Ok(())
}
