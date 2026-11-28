//! The shell integration of PowerShell (ADR 0033): meiga carries the script
//! `shell-integration/meiga.ps1` inside, and writes it to
//! `%LOCALAPPDATA%\meiga\meiga.ps1`, where the PowerShell of its tabs loads
//! it from.
//!
//! meiga writes it when it starts, unless the configuration turns the shell
//! integration off, if it is not there or is another one: the one of
//! another version of meiga, or one that the user changed. It writes a file
//! of its own next to it, which then takes its place, so that a PowerShell
//! that starts meanwhile reads the old script or the new one, but never
//! half of one. If meiga cannot write it, PowerShell loads the one that was
//! there, if there is one.

use std::fs::{self, File};
use std::io::{self, Read};
use std::path::Path;
use std::process;

/// The script, as it is in the repository.
pub const SCRIPT: &str = include_str!("../../../shell-integration/meiga.ps1");

/// The path of the script in `local`, the folder of the local data of the
/// applications of the user, if it is a whole path, as
/// `C:\Users\ana\AppData\Local`.
pub fn path(local: &str) -> Option<String> {
    Path::new(local)
        .is_absolute()
        .then(|| format!(r"{local}\meiga\meiga.ps1"))
}

/// Writes the script at `path`, unless it is already there. Returns whether
/// PowerShell has a script to load there: this one or, if meiga could not
/// write it, the one that was there.
pub fn install(path: &Path) -> bool {
    if is_installed(path) {
        return true;
    }
    write(path).is_ok() || path.is_file()
}

/// Whether the file at `path` is the script. It reads a byte more than the
/// script at most, which is enough to know that it is another file.
fn is_installed(path: &Path) -> bool {
    let mut bytes = Vec::with_capacity(SCRIPT.len() + 1);
    File::open(path)
        .and_then(|file| file.take(SCRIPT.len() as u64 + 1).read_to_end(&mut bytes))
        .is_ok_and(|_| bytes == SCRIPT.as_bytes())
}

/// Writes the script to a file of its own next to `path`, with the
/// identifier of the process of meiga in its name, which then takes the
/// place of `path`.
fn write(path: &Path) -> io::Result<()> {
    let folder = path
        .parent()
        .ok_or_else(|| io::Error::from(io::ErrorKind::InvalidInput))?;
    fs::create_dir_all(folder)?;
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(".{}.tmp", process::id()));
    let result = fs::write(&temporary, SCRIPT).and_then(|()| fs::rename(&temporary, path));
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
    fn the_script_goes_in_the_local_data_of_the_user() {
        assert_eq!(
            path(r"C:\Users\ana\AppData\Local").as_deref(),
            Some(r"C:\Users\ana\AppData\Local\meiga\meiga.ps1")
        );
        assert_eq!(
            path(r"\\server\ana\Local").as_deref(),
            Some(r"\\server\ana\Local\meiga\meiga.ps1")
        );
        // Never in a folder that depends on the one of meiga.
        for local in ["", "Local", r"\Users\ana", "C:Local"] {
            assert_eq!(path(local), None, "{local:?}");
        }
    }

    #[test]
    fn it_writes_the_script_with_its_folder_and_only_when_it_is_another() {
        let local = folder("write");
        let script = local.join(r"meiga\meiga.ps1");
        assert!(install(&script));
        assert_eq!(fs::read(&script).unwrap(), SCRIPT.as_bytes());
        assert_eq!(files(&local.join("meiga")), ["meiga.ps1"]);
        // The same script stays as it is.
        let old = SystemTime::UNIX_EPOCH + Duration::from_secs(1_600_000_000);
        File::options()
            .write(true)
            .open(&script)
            .unwrap()
            .set_modified(old)
            .unwrap();
        assert!(install(&script));
        assert_eq!(fs::metadata(&script).unwrap().modified().unwrap(), old);
        // Another one, or one longer than it, is replaced.
        for other in [
            b"# Another version.\n".to_vec(),
            [SCRIPT.as_bytes(), b"\n"].concat(),
        ] {
            fs::write(&script, other).unwrap();
            assert!(install(&script));
            assert_eq!(fs::read(&script).unwrap(), SCRIPT.as_bytes());
            assert_eq!(files(&local.join("meiga")), ["meiga.ps1"]);
        }
        fs::remove_dir_all(&local).unwrap();
    }

    #[test]
    fn if_it_cannot_write_the_script_powershell_loads_the_one_that_is_there() {
        let local = folder("old");
        let script = local.join(r"meiga\meiga.ps1");
        fs::create_dir_all(script.parent().unwrap()).unwrap();
        fs::write(&script, "# Another version.\n").unwrap();
        // Another program has it open, and does not let it be replaced.
        let open = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&script)
            .unwrap();
        assert!(install(&script));
        drop(open);
        assert_eq!(fs::read(&script).unwrap(), b"# Another version.\n");
        // Without a file of its own left behind.
        assert_eq!(files(&local.join("meiga")), ["meiga.ps1"]);
        fs::remove_dir_all(&local).unwrap();
    }

    #[test]
    fn without_a_script_to_load_powershell_does_not_load_it() {
        let local = folder("none");
        // A file where the folder of meiga goes.
        fs::write(local.join("meiga"), "").unwrap();
        assert!(!install(&local.join(r"meiga\meiga.ps1")));
        // A folder where the script goes.
        let other = folder("folder");
        fs::create_dir_all(other.join(r"meiga\meiga.ps1")).unwrap();
        assert!(!install(&other.join(r"meiga\meiga.ps1")));
        assert_eq!(files(&other.join("meiga")), ["meiga.ps1"]);
        fs::remove_dir_all(&local).unwrap();
        fs::remove_dir_all(&other).unwrap();
    }
}
