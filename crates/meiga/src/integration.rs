//! The scripts of the shell integration of PowerShell (ADR 0033) and of bash
//! (ADR 0035): meiga carries `shell-integration/meiga.ps1` and
//! `shell-integration/meiga.bash` inside, and writes them to
//! `%LOCALAPPDATA%\meiga`, where the shells of its tabs load them from: the
//! PowerShell of a tab, with the arguments that meiga gives it, and bash in
//! WSL, with the line that the installer of `meiga.bash` adds to
//! `~/.bashrc`.
//!
//! meiga writes each one when it starts, unless the configuration turns the
//! shell integration off, if it is not there or is another one: the one of
//! another version of meiga, or one that the user changed. It writes a file
//! of its own next to it, which then takes its place, so that a shell that
//! starts meanwhile reads the old script or the new one, but never half of
//! one. If meiga cannot write it, the shell loads the one that was there, if
//! there is one.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::process;

/// A script of the shell integration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Script {
    /// The name of its file.
    pub name: &'static str,
    /// The script, as it is in the repository.
    pub text: &'static str,
}

/// The script of PowerShell 7 and Windows PowerShell (ADR 0033).
pub const POWERSHELL: Script = Script {
    name: "meiga.ps1",
    text: include_str!("../../../shell-integration/meiga.ps1"),
};

/// The script of bash in WSL (ADR 0035).
pub const BASH: Script = Script {
    name: "meiga.bash",
    text: include_str!("../../../shell-integration/meiga.bash"),
};

/// The path of `script` in `local`, the folder of the local data of the
/// applications of the user, if it is a whole path, as
/// `C:\Users\ana\AppData\Local`.
pub fn path(local: &str, script: Script) -> Option<String> {
    Path::new(local)
        .is_absolute()
        .then(|| format!(r"{local}\meiga\{}", script.name))
}

/// Writes `script` at `path`, unless it is already there. Returns whether
/// the shell has a script to load there: this one or, if meiga could not
/// write it, the one that was there.
pub fn install(path: &Path, script: Script) -> bool {
    if is_installed(path, script) {
        return true;
    }
    write(path, script).is_ok() || path.is_file()
}

/// Whether the file at `path` is `script`. It reads a byte more than the
/// script at most, which is enough to know that it is another file.
fn is_installed(path: &Path, script: Script) -> bool {
    let mut bytes = Vec::with_capacity(script.text.len() + 1);
    File::open(path)
        .and_then(|file| {
            file.take(script.text.len() as u64 + 1)
                .read_to_end(&mut bytes)
        })
        .is_ok_and(|_| bytes == script.text.as_bytes())
}

/// Writes `script` to a file of its own next to `path`, with the identifier
/// of the process of meiga in its name, which then takes the place of
/// `path`.
fn write(path: &Path, script: Script) -> io::Result<()> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    fs::create_dir_all(folder)?;
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".{}.tmp", process::id()));
    let result = fs::write(&temporary, script.text).and_then(|()| fs::rename(&temporary, path));
    if result.is_err() {
        let _ = fs::remove_file(&temporary);
    }
    result
}

#[cfg(test)]
mod tests {
    use std::os::windows::fs::OpenOptionsExt;
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    use super::*;

    /// A folder of its own for each test, empty.
    fn folder(name: &str) -> PathBuf {
        let folder =
            std::env::temp_dir().join(format!("meiga-integration-{}-{name}", process::id()));
        let _ = fs::remove_dir_all(&folder);
        fs::create_dir_all(&folder).unwrap();
        folder
    }

    /// The names of the files in `folder`.
    fn files(folder: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(folder)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn the_scripts_go_in_the_local_data_of_the_user() {
        assert_eq!(
            path(r"C:\Users\ana\AppData\Local", POWERSHELL).as_deref(),
            Some(r"C:\Users\ana\AppData\Local\meiga\meiga.ps1")
        );
        assert_eq!(
            path(r"\\server\ana\Local", BASH).as_deref(),
            Some(r"\\server\ana\Local\meiga\meiga.bash")
        );
        // Never in a folder that depends on the one of meiga.
        for local in ["", "Local", r"\Users\ana", "C:Local"] {
            assert_eq!(path(local, POWERSHELL), None, "{local:?}");
            assert_eq!(path(local, BASH), None, "{local:?}");
        }
    }

    #[test]
    fn it_writes_each_script_with_its_folder_and_only_when_it_is_another() {
        let local = folder("write");
        for (script, written) in [
            (POWERSHELL, &["meiga.ps1"][..]),
            (BASH, &["meiga.bash", "meiga.ps1"]),
        ] {
            let path = local.join("meiga").join(script.name);
            assert!(install(&path, script));
            assert_eq!(fs::read(&path).unwrap(), script.text.as_bytes());
            assert_eq!(files(&local.join("meiga")), written);
            // The same script stays as it is.
            let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
            File::options()
                .write(true)
                .open(&path)
                .unwrap()
                .set_modified(old)
                .unwrap();
            assert!(install(&path, script));
            assert_eq!(fs::metadata(&path).unwrap().modified().unwrap(), old);
            // Another one, or one longer than it, is replaced.
            for other in [
                b"# Another version.\n".to_vec(),
                [script.text.as_bytes(), b"\n"].concat(),
            ] {
                fs::write(&path, other).unwrap();
                assert!(install(&path, script));
                assert_eq!(fs::read(&path).unwrap(), script.text.as_bytes());
                assert_eq!(files(&local.join("meiga")), written);
            }
        }
        fs::remove_dir_all(&local).unwrap();
    }

    #[test]
    fn if_it_cannot_write_the_script_the_shell_loads_the_one_that_is_there() {
        let local = folder("old");
        for script in [POWERSHELL, BASH] {
            let path = local.join("meiga").join(script.name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, "# Another version.\n").unwrap();
            // Another program has it open, and does not let it be replaced.
            let open = fs::OpenOptions::new()
                .read(true)
                .share_mode(0)
                .open(&path)
                .unwrap();
            assert!(install(&path, script));
            drop(open);
            assert_eq!(fs::read(&path).unwrap(), b"# Another version.\n");
        }
        // Without a file of its own left behind.
        assert_eq!(files(&local.join("meiga")), ["meiga.bash", "meiga.ps1"]);
        fs::remove_dir_all(&local).unwrap();
    }

    #[test]
    fn without_a_script_to_load_the_shell_does_not_load_it() {
        let local = folder("none");
        // A file where the folder of meiga goes.
        fs::write(local.join("meiga"), "").unwrap();
        assert!(!install(&local.join(r"meiga\meiga.ps1"), POWERSHELL));
        assert!(!install(&local.join(r"meiga\meiga.bash"), BASH));
        // A folder where the script goes.
        let other = folder("folder");
        fs::create_dir_all(other.join(r"meiga\meiga.bash")).unwrap();
        assert!(!install(&other.join(r"meiga\meiga.bash"), BASH));
        assert_eq!(files(&other.join("meiga")), ["meiga.bash"]);
        fs::remove_dir_all(&local).unwrap();
        fs::remove_dir_all(&other).unwrap();
    }

    #[test]
    fn the_script_of_bash_ends_its_lines_as_linux_does() {
        // bash would read a carriage return as part of each command: a
        // checkout with the line ends of Windows would break it.
        assert!(!BASH.text.contains('\r'));
        assert!(BASH.text.ends_with('\n'));
    }
}
