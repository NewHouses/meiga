//! The shells and their command lines, and the shell integration of
//! PowerShell (ADR 0033) and of cmd (ADR 0034).

/// The variable of the prompt of cmd.
pub const PROMPT: &str = "PROMPT";

/// What the shell integration of cmd writes, in the codes of `PROMPT`, where
/// `$E` is the escape: what turns the kitty keyboard protocol off, if a
/// program left it on (ADR 0065); and the marks, each ended with ST: A, the
/// start of the prompt; the folder, `$P`, in quotes, as OSC 9;9; and B, the
/// start of the command, which says that cmd wrote it, for the explorer (ADR
/// 0041).
const CMD_KEYBOARD: &str = "$E[=0u";
const CMD_START: &str = r"$E]133;A$E\";
const CMD_FOLDER: &str = r#"$E]9;9;"$P"$E\"#;
const CMD_END: &str = r"$E]133;B;meiga=cmd$E\";

/// The prompt that cmd shows without a `PROMPT`, or with an empty one: it
/// sets this one.
const CMD_DEFAULT: &str = "$P$G";

/// The sequences that a `PROMPT` may already write, as cmd writes them, with
/// the escape: the one of the keyboard; the mark A; the folder, with OSC 9;9
/// or OSC 7; and the mark B.
const KEYBOARD: &str = "\x1b[=0u";
const START: &str = "\x1b]133;A";
const FOLDERS: [&str; 2] = ["\x1b]9;9;", "\x1b]7;"];
const END: &str = "\x1b]133;B";

/// What the shell integration of meiga gives the shells of the tabs, unless
/// the configuration turns it off.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Integration<'a> {
    /// The path of the script of PowerShell, if meiga could write it (ADR
    /// 0033).
    pub script: Option<&'a str>,
    /// The `PROMPT` of cmd, from [`cmd_prompt`] (ADR 0034).
    pub prompt: Option<&'a str>,
}

impl Integration<'_> {
    /// The arguments after `command` that make it load the script, as
    /// [`powershell_integration`] gives them, if it is a PowerShell without
    /// other arguments.
    pub fn arguments(&self, command: &str) -> Option<String> {
        self.script
            .and_then(|script| powershell_integration(command, script))
    }

    /// The `PROMPT` that `command` gets in its environment, if it runs cmd,
    /// with any arguments: cmd only uses it to show its prompt.
    pub fn prompt(&self, command: &str) -> Option<String> {
        self.prompt.filter(|_| is_cmd(command)).map(str::to_owned)
    }
}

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
    push_powershell_literal(&mut load, script);
    load.push_str("' } catch {}");
    Some(format!("-NoExit -Command {}", quote(&load)))
}

/// Adds `text` to `out` as it goes between single quotes for PowerShell,
/// which reads it as it is: each of its single quotes twice, ' and the
/// typographic ones, ‘ ’ ‚ ‛, which PowerShell also reads as '.
pub(crate) fn push_powershell_literal(out: &mut String, text: &str) {
    for c in text.chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            out.push(c);
        }
        out.push(c);
    }
}

/// The `PROMPT` that makes cmd tell meiga its folder, and where its prompt
/// starts and ends (ADR 0034): `current`, the `PROMPT` of the user, or the
/// one that cmd sets without one, `$P$G`, with the marks that it does not
/// write yet, as Clink does with its prompt: A and the folder, with OSC 9;9,
/// before it, and B after it, which says that cmd wrote it (ADR 0041). A
/// folder with OSC 7 counts too. cmd tells neither the exit code of a
/// command nor when the command starts, so there is no D nor C. Before the
/// marks, it turns off the kitty keyboard protocol, which cmd does not read,
/// if the last program left it on (ADR 0065). `None` if `current` already
/// writes it all, as the `PROMPT` of meiga, in a meiga started from a tab of
/// cmd. The explorer does not write after a B that says no shell, as the one
/// of the recipe of Windows Terminal.
pub fn cmd_prompt(current: Option<&str>) -> Option<String> {
    let current = current
        .filter(|prompt| !prompt.is_empty())
        .unwrap_or(CMD_DEFAULT);
    let written = written(current);
    let keyboard = !written.contains(KEYBOARD);
    let start = !written.contains(START);
    let folder = !FOLDERS.iter().any(|folder| written.contains(folder));
    let end = !written.contains(END);
    if !(keyboard || start || folder || end) {
        return None;
    }
    let mut prompt = String::with_capacity(current.len() + 56);
    if keyboard {
        prompt.push_str(CMD_KEYBOARD);
    }
    if start {
        prompt.push_str(CMD_START);
    }
    if folder {
        prompt.push_str(CMD_FOLDER);
    }
    prompt.push_str(current);
    if end {
        prompt.push_str(CMD_END);
    }
    Some(prompt)
}

/// What cmd writes for `prompt`, a `PROMPT`, as far as its sequences go: the
/// codes of `PROMPT` do not distinguish upper and lower case, `$E` is the
/// escape and `$$` a `$`. `$+` and `$M`, the depth of `pushd` and the remote
/// name of the drive, can write nothing, so they count as nothing; any other
/// code writes something that does not start with `]`, and counts as a `$`.
fn written(prompt: &str) -> String {
    let mut written = String::with_capacity(prompt.len());
    let mut chars = prompt.chars();
    while let Some(c) = chars.next() {
        if c != '$' {
            written.push(c);
            continue;
        }
        match chars.next() {
            Some('E' | 'e') => written.push('\x1b'),
            Some('+' | 'M' | 'm') => {}
            _ => written.push('$'),
        }
    }
    written
}

/// Whether `command` runs cmd: the name of its program, without its folder
/// and `.exe`, is `cmd`, in any case.
pub fn is_cmd(command: &str) -> bool {
    program_name(command).eq_ignore_ascii_case("cmd")
}

/// What `title`, the title of a tab whose program is `command`, says, if it
/// is the path of that program, which a console leaves as its title, as cmd
/// and PowerShell do (ADR 0036): `Some("")` for the path alone, and the
/// command that cmd runs, which it writes after the path and ` - `. The
/// path starts with a drive or with `\\`; before it, `Administrator: `, as
/// Windows writes it in an elevated console in the language of the user,
/// does not count. `None` for another title.
pub fn program_title<'a>(title: &'a str, command: &str) -> Option<&'a str> {
    let name = program_name(command);
    if name.is_empty() {
        return None;
    }
    let title = match title.split_once(": ") {
        Some((prefix, rest)) if !prefix.contains(['\\', '/', ':']) => rest.trim_start(),
        _ => title,
    };
    if !is_absolute(title) {
        return None;
    }
    // Lower case of ASCII keeps the bytes where they are.
    let lower = title.to_ascii_lowercase();
    let file = format!("{}.exe", name.to_ascii_lowercase());
    lower.match_indices(&file).find_map(|(at, _)| {
        // A whole name, after a folder.
        if at == 0 || !matches!(lower.as_bytes()[at - 1], b'\\' | b'/') {
            return None;
        }
        let after = &title[at + file.len()..];
        if after.is_empty() {
            Some(after)
        } else {
            after.strip_prefix(" - ")
        }
    })
}

/// Whether `path` starts as an absolute path of Windows does: with a drive,
/// as `C:\`, or with the `\\` of a network folder.
fn is_absolute(path: &str) -> bool {
    path.starts_with(r"\\") || matches!(path.as_bytes(), [_, b':', b'\\' | b'/', ..])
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

    #[test]
    fn the_title_that_a_console_leaves_with_the_path_of_its_program_says_so() {
        const CMD: &str = r"C:\WINDOWS\system32\cmd.exe";
        const PWSH: &str = r#""C:\Program Files\PowerShell\7\pwsh.exe""#;
        // As cmd and PowerShell leave it, in another case, with the command
        // that cmd runs, also with `: ` in it, in an elevated console, and
        // from a network folder.
        for (title, command, says) in [
            (r"C:\WINDOWS\system32\cmd.exe", CMD, Some("")),
            (r"c:\windows\SYSTEM32\CMD.EXE", CMD, Some("")),
            (
                r"C:\WINDOWS\system32\cmd.exe - ping  -n 2 127.0.0.1",
                CMD,
                Some("ping  -n 2 127.0.0.1"),
            ),
            (
                r"C:\WINDOWS\system32\cmd.exe - echo a: b",
                CMD,
                Some("echo a: b"),
            ),
            (
                r"Administrator: C:\WINDOWS\system32\cmd.exe - cd  x",
                CMD,
                Some("cd  x"),
            ),
            (
                r"Administrador:  C:\WINDOWS\system32\cmd.exe",
                CMD,
                Some(""),
            ),
            (r"C:\Program Files\PowerShell\7\pwsh.exe", PWSH, Some("")),
            (r"\\server\tools\pwsh.exe", PWSH, Some("")),
            // The program of the command line of meiga, without its folder.
            (
                r"C:\Program Files\PowerShell\7\pwsh.exe",
                "pwsh -NoLogo",
                Some(""),
            ),
            (
                r"C:\WINDOWS\system32\cmd.exe",
                "cmd /k vcvars64.bat",
                Some(""),
            ),
        ] {
            assert_eq!(program_title(title, command), says, "{title}");
        }
        // Other titles: of another program, a name that only ends like it,
        // without a folder, with something else before or after it, or a
        // title of the user.
        for (title, command) in [
            (r"C:\WINDOWS\system32\cmd.exe", PWSH),
            (r"C:\tools\mycmd.exe", CMD),
            ("cmd.exe", CMD),
            (r"Edit C:\WINDOWS\system32\cmd.exe", CMD),
            (r"C:\WINDOWS\system32\cmd.exe!", CMD),
            (r"C:\WINDOWS\system32\cmd.exe -x", CMD),
            ("build: 3 of 5", CMD),
            ("root@ana-pc: ~", r"C:\WINDOWS\system32\wsl.exe -d Ubuntu"),
            (r"C:\WINDOWS\system32\cmd.exe", ""),
        ] {
            assert_eq!(program_title(title, command), None, "{title}");
        }
        assert!(is_cmd(CMD) && is_cmd("CMD /d") && !is_cmd(PWSH));
    }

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

    /// `prompt` with all that the shell integration of cmd writes.
    fn marked(prompt: &str) -> String {
        format!(r#"$E[=0u$E]133;A$E\$E]9;9;"$P"$E\{prompt}$E]133;B;meiga=cmd$E\"#)
    }

    #[test]
    fn the_prompt_of_cmd_goes_between_the_marks() {
        // Without a PROMPT, or with an empty one, the one that cmd sets.
        assert_eq!(cmd_prompt(None), Some(marked("$P$G")));
        assert_eq!(cmd_prompt(Some("")), Some(marked("$P$G")));
        // The one of the user, as it is: with colours, in two lines, with a
        // $, a variable or an escape of its own.
        for prompt in [
            "$P$G",
            "$e[32m$p$e[0m$_$g ",
            "$$ ",
            "[%USERNAME%] $P$G",
            "\x1b[1m$P>",
        ] {
            assert_eq!(cmd_prompt(Some(prompt)), Some(marked(prompt)), "{prompt:?}");
        }
    }

    #[test]
    fn a_prompt_gets_only_the_marks_that_it_does_not_write() {
        // All of them: the one of meiga, in a meiga started from a tab of
        // cmd, and another one, in any case.
        let meiga = cmd_prompt(None).unwrap();
        assert_eq!(cmd_prompt(Some(&meiga)), None);
        let all = "$e[=0u$e]133;A$e\\$e]9;9;$P$e\\$P$G\x1b]133;B$e\\";
        assert_eq!(cmd_prompt(Some(all)), None);
        // The others, what they lack: a B of their own says no shell.
        let (a, folder, b) = (
            r"$E]133;A$E\",
            r#"$E]9;9;"$P"$E\"#,
            r"$E]133;B;meiga=cmd$E\",
        );
        let a_and_folder = format!("{a}{folder}");
        for (prompt, before, after) in [
            // The folder, in the recipes of Windows Terminal and of WezTerm.
            (r"$e]9;9;$P$e\$P$G", a, b),
            (r"$E]7;file://localhost/$P$E\$P$G", a, b),
            // The marks, in the one of Windows Terminal, with all of them.
            (r"$e]133;D$e\$e]133;A$e\$e]9;9;$P$e\$P$G$e]133;B$e\", "", ""),
            // A, with the escape as it is and BEL; B; and both.
            ("\x1b]133;A\x07$P$G", folder, b),
            (r"$P$G$E]133;B$E\", &a_and_folder, ""),
            (r"$E]133;A$E\$P$G$E]133;B$E\", folder, ""),
            // $+ and $M can write nothing.
            (r"$E$+]133;A$E\$P$G$E$m]133;B$E\", folder, ""),
            // None.
            ("$P$G", &a_and_folder, b),
        ] {
            assert_eq!(
                cmd_prompt(Some(prompt)),
                Some(format!("$E[=0u{before}{prompt}{after}")),
                "{prompt:?}"
            );
            // The same, if it already turns the kitty keyboard protocol off.
            let prompt = format!("{prompt}$E[=0u");
            let lacks_some = !(before.is_empty() && after.is_empty());
            assert_eq!(
                cmd_prompt(Some(&prompt)),
                lacks_some.then(|| format!("{before}{prompt}{after}")),
                "{prompt:?}"
            );
        }
        // D, other sequences, and what only looks like one of them, get all
        // the marks.
        for prompt in [
            r"$E]133;D$E\$P$G",
            "$E[=1u$P$G",
            "$E[0u$P$G",
            r"$E]0;title$E\$P$G",
            r"$E]9;4;1$E\$P$G",
            r"$E]1337;x$E\$P$G",
            r"$$E]133;A$P$G",
            r"]133;A$P$G",
            r"$P]9;9;$G",
            "$E",
            "$",
        ] {
            assert_eq!(cmd_prompt(Some(prompt)), Some(marked(prompt)), "{prompt:?}");
        }
    }

    #[test]
    fn only_cmd_gets_the_prompt_and_only_powershell_the_arguments() {
        let integration = Integration {
            script: Some(r"C:\a\meiga.ps1"),
            prompt: Some("P"),
        };
        // With any arguments: cmd only uses it for its prompt.
        for command in [
            "cmd",
            "cmd.exe",
            "  CMD.EXE",
            r"C:\WINDOWS\system32\cmd.exe",
            r#""C:\Windows\System32\cmd.exe" /k vcvars64.bat"#,
            "cmd /c dir",
            "cmd\t/q",
        ] {
            assert_eq!(
                integration.prompt(command).as_deref(),
                Some("P"),
                "{command}"
            );
            assert_eq!(integration.arguments(command), None, "{command}");
        }
        for command in [
            "pwsh",
            "powershell.exe",
            "wsl.exe -d Ubuntu",
            r#""C:\Program Files\Git\bin\bash.exe" -i -l"#,
            "cmd.com",
            "cmd.cmd",
            "cmdx",
            r"C:\cmd\x.exe",
            "",
        ] {
            assert_eq!(integration.prompt(command), None, "{command}");
        }
        assert_eq!(
            integration.arguments("pwsh"),
            powershell_integration("pwsh", r"C:\a\meiga.ps1")
        );
        // Without the shell integration, nothing.
        let off = Integration::default();
        assert_eq!(off.prompt("cmd.exe"), None);
        assert_eq!(off.arguments("pwsh"), None);
    }
}
