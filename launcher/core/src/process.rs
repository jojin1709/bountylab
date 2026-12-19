//! Process helpers shared by the launcher.
//!
//! The desktop app is a windowed program: any child process spawned
//! without `CREATE_NO_WINDOW` would flash (or keep) a console window on
//! Windows. Every command goes through [`hidden`].

use std::process::Command;

/// Spawn the command without opening a console window on Windows.
/// A no-op on other platforms.
pub fn hidden(command: &mut Command) -> &mut Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        /// The process is not associated with a console window.
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    command
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hidden_runs_a_command() {
        let output = hidden(Command::new("cmd").args(["/c", "echo hi"]))
            .output()
            .expect("cmd runs");
        assert!(output.status.success());
        assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), "hi");
    }
}
