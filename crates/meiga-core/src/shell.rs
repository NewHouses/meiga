//! The shells and their command lines, and the shell integration of
//! PowerShell (ADR 0033).

/// The command line of `program` with `args`, quoted so that the program
/// reads the same arguments, or `None` if `program` has a quote, which no
/// file name can have.
///
/// Windows gives a program its command line as one text, and each program
/// splits it: almost all of them with the rules of the C runtime of
/// Microsoft, which `CommandLineToArgvW` also follows. An argument with
/// spaces or tabs, or empty, goes in quotes; a quote inside an argument is
/// written `\"`; and the backslashes before a quote, or before the end of a
/// quoted argument, are doubled. The other backslashes stay as they are, as
/// in `C:\Windows`. The program is only quoted if it has spaces or tabs:
/// `CreateProcessW` reads it up to the first one, or up to the closing quote.
pub fn command_line<S: AsRef<str>>(program: &str, args: &[S]) -> Option<String> {
    if program.contains('"') {
        return None;
    }
    let mut line = String::with_capacity(
        program.len() + args.iter().map(|arg| arg.as_ref().len() + 3).sum::<usize>() + 2,
    );
    if needs_quotes(program) || program.is_empty() {
        line.push('"');
        line.push_str(program);
        line.push('"');
    } else {
        line.push_str(program);
    }
    for arg in args {
        line.push(' ');
        push_argument(&mut line, arg.as_ref());
    }
    Some(line)
}

/// The name of the program of `command_line`, as a tab shows it until the
/// program gives a title: the file name of its first argument, without its
/// folder and without `.exe`. The first argument ends at the first space or
/// tab, or, if it starts with a quote, at the next quote, as
/// `CreateProcessW` reads it.
pub fn program_name(command_line: &str) -> &str {
    let file = split_program(command_line).0;
    let file = file.rsplit_once(['\\', '/']).map_or(file, |(_, file)| file);
    match file.len().checked_sub(4) {
        Some(stem) if file.is_char_boundary(stem) && file[stem..].eq_ignore_ascii_case(".exe") => {
            &file[..stem]
        }
        _ => file,
    }
}

/// The arguments that make `command`, if it is PowerShell 7 or Windows
/// PowerShell, load the shell integration of meiga, the script at
/// `script`, after its profiles (ADR 0033):
/// `-NoExit -Command "try { . '<script>' } catch {}"`, which leaves the
/// shell open, and is silent if the execution policy does not let it load
/// the script. `None` if `command` is another program, or has other
/// arguments than `-NoLogo` and `-NoProfile`, with which it could already
/// run something.
pub fn powershell_integration(command: &str, script: &str) -> Option<String> {
    // A program whose quote does not close: Windows reads its name up to the
    // next quote, which would be one of the arguments.
    if command
        .trim_start_matches([' ', '\t'])
        .strip_prefix('"')
        .is_some_and(|quoted| !quoted.contains('"'))
    {
        return None;
    }
    let name = program_name(command);
    if !name.eq_ignore_ascii_case("pwsh") && !name.eq_ignore_ascii_case("powershell") {
        return None;
    }
    let only_options = split_program(command)
        .1
        .split([' ', '\t'])
        .filter(|arg| !arg.is_empty())
        .all(|arg| {
            ["-NoLogo", "-nol", "-NoProfile", "-nop"]
                .iter()
                .any(|option| arg.eq_ignore_ascii_case(option))
        });
    if !only_options {
        return None;
    }
    // In single quotes, PowerShell takes a path as it is, with each of its
    // single quotes twice: ' and the typographic ones, which it reads as '.
    let mut load = String::with_capacity(script.len() + 32);
    load.push_str("try { . '");
    for c in script.chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            load.push(c);
        }
        load.push(c);
    }
    load.push_str("' } catch {}");
    Some(format!("-NoExit -Command {}", quote(&load)))
}

/// `arg`, quoted as the C runtime reads it, as [`command_line`] quotes
/// each argument.
fn quote(arg: &str) -> String {
    let mut quoted = String::with_capacity(arg.len() + 2);
    push_argument(&mut quoted, arg);
    quoted
}

/// The first argument of `command_line`, without its quotes, and what comes
/// after it.
fn split_program(command_line: &str) -> (&str, &str) {
    let line = command_line.trim_start_matches([' ', '\t']);
    match line.strip_prefix('"') {
        Some(quoted) => quoted.split_once('"').unwrap_or((quoted, "")),
        None => line.split_once([' ', '\t']).unwrap_or((line, "")),
    }
}

fn needs_quotes(arg: &str) -> bool {
    arg.contains([' ', '\t'])
}

/// Adds `arg` to `line`, quoted as the C runtime reads it.
fn push_argument(line: &mut String, arg: &str) {
    let quote = arg.is_empty() || needs_quotes(arg);
    if quote {
        line.push('"');
    }
    let mut backslashes = 0;
    for c in arg.chars() {
        match c {
            '\\' => backslashes += 1,
            '"' => {
                // The backslashes before it, and the quote, are escaped.
                line.extend(std::iter::repeat_n('\\', backslashes + 1));
                backslashes = 0;
            }
            _ => backslashes = 0,
        }
        line.push(c);
    }
    if quote {
        // The closing quote must not be escaped by the backslashes.
        line.extend(std::iter::repeat_n('\\', backslashes));
        line.push('"');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(program: &str, args: &[&str]) -> String {
        command_line(program, args).unwrap()
    }

    #[test]
    fn simple_arguments_stay_as_they_are() {
        assert_eq!(line("pwsh", &[]), "pwsh");
        assert_eq!(
            line("pwsh", &["-NoProfile", "-File", r"C:\perf\spinner.ps1"]),
            r"pwsh -NoProfile -File C:\perf\spinner.ps1"
        );
    }

    #[test]
    fn spaces_tabs_and_empty_arguments_go_in_quotes() {
        assert_eq!(
            line(
                r"C:\Program Files\PowerShell\7\pwsh.exe",
                &["-File", r"C:\my scripts\a b.ps1", "", "a\tb"]
            ),
            "\"C:\\Program Files\\PowerShell\\7\\pwsh.exe\" -File \
             \"C:\\my scripts\\a b.ps1\" \"\" \"a\tb\""
        );
    }

    #[test]
    fn quotes_and_the_backslashes_before_them_are_escaped() {
        assert_eq!(line("x", &[r#"say "ola""#]), r#"x "say \"ola\"""#);
        assert_eq!(line("x", &[r#"a\"b"#]), r#"x a\\\"b"#);
        assert_eq!(line("x", &[r"a\\b"]), r"x a\\b");
        // A quoted argument that ends in backslashes.
        assert_eq!(line("x", &[r"C:\a b\"]), r#"x "C:\a b\\""#);
        assert_eq!(line("x", &[r"C:\a\"]), r"x C:\a\");
    }

    #[test]
    fn a_program_cannot_have_quotes() {
        assert_eq!(command_line::<&str>(r#"a"b"#, &[]), None);
        assert_eq!(command_line::<&str>("", &[]).as_deref(), Some("\"\""));
    }

    #[test]
    fn the_name_of_a_program_is_its_file_without_the_folder_and_exe() {
        assert_eq!(program_name("pwsh"), "pwsh");
        assert_eq!(program_name("cmd /c echo ola"), "cmd");
        assert_eq!(program_name("  wsl.EXE\t-e bash"), "wsl");
        assert_eq!(
            program_name(r#""C:\Program Files\PowerShell\7\pwsh.exe" -NoProfile"#),
            "pwsh"
        );
        assert_eq!(program_name(r"C:\tools\build.cmd x"), "build.cmd");
        assert_eq!(program_name("tools/x.exe"), "x");
        // Only a quote, or nothing.
        assert_eq!(program_name(r#""a b"#), "a b");
        assert_eq!(program_name(""), "");
        assert_eq!(program_name("ñ.exe"), "ñ");
    }

    #[test]
    fn only_a_powershell_without_other_arguments_loads_the_integration() {
        let script = r"C:\a\meiga.ps1";
        for command in [
            "pwsh",
            "pwsh.exe",
            "  PWSH.EXE  ",
            r#""C:\Program Files\PowerShell\7\pwsh.exe""#,
            r"C:\WINDOWS\system32\WindowsPowerShell\v1.0\powershell.exe",
            "powershell -NoLogo",
            "pwsh -nol -NOP",
            "pwsh -NoProfile\t-NoLogo -nologo",
        ] {
            assert!(
                powershell_integration(command, script).is_some(),
                "{command}"
            );
        }
        // Other programs, and arguments that could already run something.
        for command in [
            "cmd.exe",
            "wsl.exe -d Ubuntu",
            r#""C:\Program Files\Git\bin\bash.exe" -i -l"#,
            "pwsh -NoExit",
            "pwsh -Command Get-Date",
            "pwsh -c Get-Date",
            "pwsh -File x.ps1",
            "pwsh -NoLogo -NoProfile -NoExit -File x.ps1",
            "pwsh /NoLogo",
            r#"pwsh "-NoLogo""#,
            "pwsh -NoLogoX",
            "pwsh.cmd",
            r"C:\tools\pwsh-preview.exe",
            "powershell_ise.exe",
            // Without the closing quote, Windows starts it as it is, but not
            // with the arguments after it.
            r#""C:\Program Files\PowerShell\7\pwsh.exe"#,
            r#"  "pwsh"#,
        ] {
            assert_eq!(powershell_integration(command, script), None, "{command}");
        }
    }

    #[test]
    fn the_integration_quotes_the_script_for_powershell_and_for_windows() {
        assert_eq!(
            powershell_integration("pwsh", r"C:\Users\ana\AppData\Local\meiga\meiga.ps1")
                .as_deref(),
            Some(
                r#"-NoExit -Command "try { . 'C:\Users\ana\AppData\Local\meiga\meiga.ps1' } catch {}""#
            )
        );
        // A single quote in the path goes twice, also a typographic one; a
        // space, an accent or a $, as they are.
        assert_eq!(
            powershell_integration("pwsh", r"C:\Users\O'Brien Ó\meiga.ps1").as_deref(),
            Some(r#"-NoExit -Command "try { . 'C:\Users\O''Brien Ó\meiga.ps1' } catch {}""#)
        );
        assert_eq!(
            powershell_integration("pwsh", "C:\\‘a’ ‚b‛ $c\\meiga.ps1").as_deref(),
            Some("-NoExit -Command \"try { . 'C:\\‘‘a’’ ‚‚b‛‛ $c\\meiga.ps1' } catch {}\"")
        );
    }

    #[test]
    fn one_argument_is_quoted_as_in_a_command_line() {
        assert_eq!(quote("-NoLogo"), "-NoLogo");
        assert_eq!(quote("a b"), "\"a b\"");
        assert_eq!(quote(""), "\"\"");
        assert_eq!(quote(r#"say "ola""#), r#""say \"ola\"""#);
    }
}
