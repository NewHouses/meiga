//! The shells and their command lines, and the shell integration of
//! PowerShell (ADR 0033) and of cmd (ADR 0034).

/// The variable of the prompt of cmd.
pub const PROMPT: &str = "PROMPT";

/// What the `PROMPT` of the shell integration of cmd writes before the
/// prompt of the user, in the codes of `PROMPT`, where `$E` is the escape:
/// the mark A, the start of the prompt, and the folder, `$P`, in quotes, as
/// OSC 9;9. Each sequence ends with ST.
const CMD_BEFORE: &str = r#"$E]133;A$E\$E]9;9;"$P"$E\"#;

/// And after it: the mark B, the start of the command.
const CMD_AFTER: &str = r"$E]133;B$E\";

/// The prompt that cmd shows without a `PROMPT`, or with an empty one: it
/// sets this one.
const CMD_DEFAULT: &str = "$P$G";

/// The OSC sequences that tell a terminal the folder, or where the prompt
/// is: OSC 7, 9;9 and 133, each one as cmd writes it, with its escape.
const SHELL_SEQUENCES: [&str; 3] = ["\x1b]7;", "\x1b]9;9;", "\x1b]133;"];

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
    for c in script.chars() {
        if matches!(c, '\'' | '\u{2018}' | '\u{2019}' | '\u{201A}' | '\u{201B}') {
            load.push(c);
        }
        load.push(c);
    }
    load.push_str("' } catch {}");
    Some(format!("-NoExit -Command {}", quote(&load)))
}

/// The `PROMPT` that makes cmd tell meiga its folder, and where its prompt
/// starts and ends (ADR 0034): `current`, the `PROMPT` of the user, or the
/// one that cmd sets without one, `$P$G`, between the marks A and OSC 9;9
/// before it, and B after it. cmd tells neither the exit code of a command
/// nor when the command starts, so there is no D nor C. `None` if `current`
/// already writes OSC 7, 9;9 or 133, as the `PROMPT` of meiga, in a meiga
/// started from a tab of cmd, or the recipe of Windows Terminal: it already
/// tells the terminal, and meiga leaves it as it is.
pub fn cmd_prompt(current: Option<&str>) -> Option<String> {
    let current = current
        .filter(|prompt| !prompt.is_empty())
        .unwrap_or(CMD_DEFAULT);
    if tells_the_terminal(current) {
        return None;
    }
    Some(format!("{CMD_BEFORE}{current}{CMD_AFTER}"))
}

/// Whether `prompt`, a `PROMPT` of cmd, writes OSC 7, 9;9 or 133: an escape,
/// as `$E` or as it is, then `]` and the code. The codes of `PROMPT` do not
/// distinguish upper and lower case, and `$$` is a `$`.
fn tells_the_terminal(prompt: &str) -> bool {
    let mut written = String::with_capacity(prompt.len());
    let mut chars = prompt.chars();
    while let Some(c) = chars.next() {
        if c == '$' {
            // Any other code writes something that does not start with `]`.
            let escape = matches!(chars.next(), Some('E' | 'e'));
            written.push(if escape { '\x1b' } else { '$' });
        } else {
            written.push(c);
        }
    }
    SHELL_SEQUENCES
        .iter()
        .any(|sequence| written.contains(sequence))
}

/// Whether `command` runs cmd: the name of its program, without its folder
/// and `.exe`, is `cmd`, in any case.
fn is_cmd(command: &str) -> bool {
    program_name(command).eq_ignore_ascii_case("cmd")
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

    /// `prompt` between the marks of the shell integration of cmd.
    fn marked(prompt: &str) -> String {
        format!(r#"$E]133;A$E\$E]9;9;"$P"$E\{prompt}$E]133;B$E\"#)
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
    fn a_prompt_that_already_tells_the_terminal_stays_as_it_is() {
        // The one of meiga, in a meiga started from a tab of cmd.
        let meiga = cmd_prompt(None).unwrap();
        assert_eq!(cmd_prompt(Some(&meiga)), None);
        for prompt in [
            // The recipes of Windows Terminal and of WezTerm, in any case.
            r"$e]9;9;$P$e\$P$G",
            r"$e]133;D$e\$e]133;A$e\$e]9;9;$P$e\$P$G$e]133;B$e\",
            r"$E]7;file://localhost/$P$E\$P$G",
            // With the escape as it is, and BEL.
            "\x1b]133;A\x07$P$G",
        ] {
            assert_eq!(cmd_prompt(Some(prompt)), None, "{prompt:?}");
        }
        // Other sequences, and what only looks like one of them, get the
        // marks.
        for prompt in [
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
