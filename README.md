# meiga

[![CI](https://github.com/NewHouses/meiga/actions/workflows/ci.yml/badge.svg)](https://github.com/NewHouses/meiga/actions/workflows/ci.yml)

A lightweight terminal for Windows, written in Rust, with performance as the top priority.

> **Status:** early development. `meiga.exe` is already a terminal: it runs a program in a pseudoconsole (ConPTY), by default PowerShell 7, shows its output with colours, bold and italic text, underlines, wide characters, a cursor and the title that the program sets, and sends it the keys that you type as the Windows console does, also the dead keys and AltGr of layouts such as the Spanish one. The mouse selects text, which goes to the clipboard, and pastes it, and programs that ask for the mouse, such as vim or htop, get it. The grid follows the size and the scale of the window, with no garbage left on the screen, the scrollback keeps 10 000 lines, with a thin scroll bar, and the text can be zoomed. Each frame presents only the cells that changed, and it uses no CPU while idle or minimized. The first two milestones, a terminal for a single shell and then tabs, have passed their performance gates, and opening a tab no longer waits for Windows to start its program: the writer thread of each session starts it, and the window shows the new tab at once. In a whole working day, with up to eight tabs, most of them running Copilot CLI, meiga used on average 636 times less CPU than Warp in its own real use. Each tab runs its own shell, and the tabs that are not shown only spend what reading the output of their programs costs. A tab bar at the top, which is also the title bar of the window, shows them with the titles of their programs, and the mouse or keyboard shortcuts open, show and close them. Its free parts move the window, and the buttons on its right minimize, maximize and close it, as in any other window of Windows 11, also with the snap layouts. When the tabs do not fit at their narrowest width, the bar scrolls them, with the wheel or with the buttons on its sides; a tab tells, next to its title, that its program ended or could not start, and a hidden one, that its program rang the bell or wrote something. The menu of a tab, with the right button or from the keyboard, duplicates it and closes it, the other tabs or the tabs on its right. The button + opens a tab with the default profile, and the ▾ next to it opens the menu of the profiles: PowerShell 7, Windows PowerShell, Command Prompt, the WSL distributions and Git Bash, which meiga finds without starting any process, and the ones of an optional configuration file. Keyboard shortcuts also show a tab by its place, open a profile or duplicate a tab, and the configuration file can change or free every key that meiga takes. When the program of a tab ends with exit code 0, the tab closes, and the last one closes the window; any other end leaves the tab, which tells how the program ended, and then Enter starts it again, and Ctrl+D closes the tab. When the window closes, meiga waits until the sessions of its tabs have ended before it exits, also a session that gets stuck as it closes, or that was still starting. Ctrl+Shift+E, or the button with a folder at the left of the bar, opens the explorer over the left of the terminal, at the folder of the tab, to go through any folder, also on other drives, with the keyboard or the mouse; a few letters filter its entries, without case nor accents, with the best one first and the letters that match highlighted, and search below its folder too, on a thread in the background, which mixes what it finds with them. Right goes into a folder, and Enter takes the shell of the tab there, or writes the quoted path of a file on its command line, with the quotes of PowerShell, cmd or bash in WSL, but only while that shell, with the shell integration of meiga, waits at its prompt; Ctrl+Enter opens a new tab there instead. In a bash of WSL, the explorer opens at its folder of Linux, through the `\\wsl.localhost` share of its distribution, This PC lists the distributions after the drives, and the paths go between Linux and Windows, as `/mnt/c/…` and `C:\…`. The explorer has passed its performance gate too: from a key to its frame, the panel, its filter and its search stay within their budgets, also through 9P, and no work is left once the panel closes. The tabs can go in groups too, as in Chrome, each one with a name, one of eight colours and whether it is collapsed, and with its tabs always together: the tab bar shows each group with a label of its colour before its tabs and a line below them, and a click on the label collapses or expands it, without ever hiding the tab that is shown. A duplicated tab, or one that Ctrl+Enter opens from the explorer, goes into the group of its tab. The menu of a tab puts it in a new group or in another one, or takes it out of its group; and the menu of a group, with the right button on its label or with Ctrl+Shift+G, renames it in its label, changes its colour, opens a tab in it, collapses or expands it, ungroups it or closes it, after asking. The left button drags a tab along the bar to reorder the tabs, also into a group or out of it, as in Chrome, and a whole group by its label or by its only tab, and only what moves is drawn again. meiga also saves its session in `%LOCALAPPDATA%\meiga\session.toml`, a TOML file that a person can read: where the window is, its tabs, in the order of the bar, with the profile or the command line that each one runs, the name that you gave it and the last folder of its shell, the groups and the tab that is shown. It saves it 2 s after the first change, at most once every 2 s and only when the file would change, on a thread of its own, so that the window never waits for the disk; when the window closes, with all its tabs, or with none when its last tab closes it, as Windows Terminal and Chrome do; and before Windows ends the session of the user. It does not restore it yet.

## Goals

- Tabs like a web browser: rename them and group them.
- Mix different shells in one window, one per tab: PowerShell 7, Windows PowerShell, WSL distributions and cmd.
- A built-in folder and file explorer to change directory without typing `cd`, with recursive search under the current folder.
- Restore the previous session on start: meiga saves it since subphase 7.1, and will restore it from subphase 7.2.
- Stay light: no work while idle, and a CPU renderer that only redraws what changed, so it runs well over Remote Desktop and on machines without a GPU.

## Building

Requirements:

- Windows 10 version 1809 or later.
- [rustup](https://rustup.rs/). The Rust version is pinned in `rust-toolchain.toml`, and rustup installs it automatically.
- The MSVC build tools (Visual Studio or the Build Tools with the "Desktop development with C++" workload).
- [PowerShell 7](https://learn.microsoft.com/powershell/scripting/install/install-powershell-on-windows) (`pwsh`) for the scripts in `tools\`. Windows PowerShell 5.1 does not run them: it only prints the `pwsh` command that does.

```powershell
cargo build --release
```

To build the zip file that is distributed (`dist\meiga-<version>-x86_64-pc-windows-msvc.zip`), install [cargo-about](https://github.com/EmbarkStudios/cargo-about) with `cargo install --locked cargo-about --features cli` and run:

```powershell
.\tools\package.ps1
```

The zip file includes the ConPTY of Windows Terminal (`conpty.dll` and `OpenConsole.exe`), which `package.ps1` takes from `tools\fetch-conpty.ps1`.

Every change must pass these checks ([cargo-deny](https://github.com/EmbarkStudios/cargo-deny) is installed with `cargo install --locked cargo-deny`). CI runs them on every pull request, and a job that is not required also measures the coverage of the tests with [cargo-llvm-cov](https://github.com/taiki-e/cargo-llvm-cov) and keeps its report as an artifact. Run them from PowerShell 7:

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
.\tools\fetch-conpty.ps1
cargo test --workspace
cargo deny check
.\tools\check-docs.ps1
.\tools\check-powershell.ps1
.\tools\check-bash.ps1
.\tools\check-imports.ps1
.\tools\check-window.ps1
.\tools\check-present.ps1
.\tools\check-keyboard.ps1
.\tools\check-mouse.ps1
.\tools\check-resize.ps1
.\tools\check-tabs.ps1
.\tools\check-tabbar.ps1
.\tools\check-menu.ps1
.\tools\check-rename.ps1
.\tools\check-profiles.ps1
.\tools\check-shell.ps1
.\tools\check-state.ps1
.\tools\check-shortcuts.ps1
.\tools\check-exit.ps1
.\tools\check-manytabs.ps1
.\tools\check-titlebar.ps1
.\tools\check-explorer.ps1
.\tools\check-groups.ps1
.\tools\check-groupmenu.ps1
.\tools\check-tabdrag.ps1
.\tools\check-groupdrag.ps1
.\tools\check-session.ps1
.\tools\perf\test-measure.ps1
.\tools\perf\test-scenarios.ps1
```

`fetch-conpty.ps1` downloads the ConPTY that meiga ships, the NuGet package `Microsoft.Windows.Console.ConPTY` at a pinned version, checks its SHA-256 and its Microsoft signatures, and extracts it to `target\conpty\`. It downloads it only once. The tests of `meiga-win` run programs in it, also PowerShell 7 and Windows PowerShell with the shell integration of meiga, which keep their history in a file of their own, and fail with a message that asks for the script when it is missing, cmd with the `PROMPT` of meiga, and, if WSL has a distribution, its bash with the script of meiga, without your files or your history. `.\tools\fetch-conpty.ps1 -CheckLatest` tells whether nuget.org has a newer stable version; CI checks it every Monday.

`check-bash.ps1` checks the script of bash in real interactive shells of bash, without your files or your history: in WSL, and skipped with a warning without a distribution with bash 5.1; on Linux, CI runs it in the bash of the system, after [ShellCheck](https://www.shellcheck.net/).

`check-imports.ps1`, `check-window.ps1`, `check-present.ps1`, `check-keyboard.ps1`, `check-mouse.ps1`, `check-resize.ps1`, `check-tabs.ps1`, `check-tabbar.ps1`, `check-menu.ps1`, `check-rename.ps1`, `check-profiles.ps1`, `check-shell.ps1`, `check-state.ps1`, `check-shortcuts.ps1`, `check-exit.ps1`, `check-manytabs.ps1`, `check-titlebar.ps1`, `check-explorer.ps1`, `check-groups.ps1`, `check-groupmenu.ps1`, `check-tabdrag.ps1`, `check-groupdrag.ps1` and `check-session.ps1` check the release build: build it first with `.\tools\package.ps1`, which also puts the ConPTY of meiga next to it. They start meiga with an empty folder as its `APPDATA`, so that it has its default values, whatever your `config.toml` has, and another one as its `LOCALAPPDATA`, so that your `session.toml` stays as it is; `check-profiles.ps1`, `check-shell.ps1`, `check-state.ps1`, `check-shortcuts.ps1`, `check-exit.ps1`, `check-manytabs.ps1`, `check-titlebar.ps1` and `check-session.ps1` give it a `config.toml` of their own. `check-window.ps1` runs cmd in meiga, and checks that cmd sets the title of the window and ends with it; `check-present.ps1` runs a PowerShell script in meiga that writes to it step by step, and checks the frames; `check-keyboard.ps1` types keys in the window of meiga, with the Spanish or the US keyboard layout, and checks what a PowerShell script in its terminal reads; `check-mouse.ps1` clicks, drags and pastes in the window of meiga, and checks the clipboard and what PowerShell scripts in its terminal read; `check-resize.ps1` resizes the window of meiga, also while the message box that asks before pasting is open, and checks that its screen has the rows of the console buffer of ConPTY, and then checks the scrollback, the scroll bar and the zoom; `check-tabs.ps1` opens, shows and closes tabs in the window of meiga with their shortcuts, and checks what a hidden tab does and does not do; `check-tabbar.ps1` clicks the tab bar of meiga, and checks what each click does and draws, that a program that changes its title nonstop, or gives the same one again and again, does not wake the window up more than 1000 times per second, and that the bar keeps the mouse while one of its buttons is down, also when Ctrl+Tab shows another tab; `check-menu.ps1` opens the menu of a tab of meiga with the right button and from the keyboard, and checks where it opens, what each change draws, what its items do, the keys that it keeps from the program, and when it closes; `check-rename.ps1` double-clicks a tab of meiga, and opens the field of its name from its menu and with Ctrl+Shift+R, and checks what the field draws, the caret that blinks in it, the keys and the clicks that it keeps from the program, the clicks where Windows handles the mouse, which keep the name too, and the name that the window and the copies of the tab take; `check-profiles.ps1` gives meiga a `config.toml` with errors, and checks the message box that tells them, the environment, the command line and the folder of the profiles that meiga finds, and the menu of the profiles, with the keyboard and with the mouse; `check-shell.ps1` starts meiga seven times, and an eighth with WSL, each with a `LOCALAPPDATA` of its own, and checks the scripts of the shell integration that meiga writes there, the command line of its tabs of PowerShell 7 and Windows PowerShell, which load your PowerShell profiles, and, with a command that it types in each of them, that the shell integration is loaded, also with `meiga pwsh -NoLogo`, and that it is not with `shell_integration = false`, that they get no `PROMPT`, and the path of the script of bash in `MEIGA_BASH` and `WSLENV`, instead of the one of another meiga, and none with `shell_integration = false`: PSReadLine keeps the command out of your history, and the check checks that your history file does not change; with a command that it types in tabs of cmd, which run the AutoRun of your registry if it has one, the `PROMPT` that they get: the one of the shell integration, also with `meiga cmd` and a `PROMPT` of its own, and the one that cmd sets with `shell_integration = false`; and, with WSL, in a tab of your first distribution, which reads your `~/.bashrc`, that its bash loads the script, after a line that keeps its history out of your history file; `check-state.ps1` starts meiga with PowerShell 7, Windows PowerShell, cmd and, with WSL, your first distribution, goes to a folder with a space, an apostrophe, an accent and a semicolon, and checks that the window shows its name, that a copy of the tab and its program when it starts again start there, that Ctrl+Shift+W and closing the window ask first while a command runs, and only then, and that the last tab closes the window without asking again, after OK while a command runs, and when its program ends, without changing your histories; `check-shortcuts.ps1` gives meiga a `config.toml` with shortcuts, some of them wrong, and checks the message box that tells the errors, that Ctrl+T, Ctrl+W, AltGr and the keys that the file frees reach the program, and what the shortcuts of the tabs and the profiles do, also while their keys repeat, and that a key that went down for the program keeps reaching it while it repeats with Ctrl down; `check-exit.ps1` gives meiga a `config.toml` whose profiles run a PowerShell script, ends that script with exit codes, and checks which tabs close, also while a message box is open, and that only the menu of a tab closes with it, the line that tells how a program ended, what Enter, Ctrl+D, Restart tab and the other keys do then, a program that cannot start, also because its folder is not there, and that meiga, once its window closes, waits for a session that gets stuck as it closes, and for one that is still starting, and leaves nothing of its tabs; `check-manytabs.ps1` opens 30 tabs in a window where 7 fit, and checks their narrowest width, what the wheel and the buttons that scroll the bar do, also while the left button stays down, that each tab can be shown with a click, that the mouse closes one tab after another without moving, that the keyboard brings the tab that is shown into view, and what a hidden tab tells, and what each of those draws; `check-titlebar.ps1` asks the window of meiga what each point of it is, as Windows does, clicks and double-clicks the buttons of the window and the free parts of the bar, and checks the frame and the band above the tabs, which resize the window, the menu of the window, with the right button and with Alt+Space, maximizing, restoring, minimizing and closing the window, its smallest size, and what the pointer and the focus draw; `check-explorer.ps1` starts meiga in a folder of its own, with folders and files, a hidden one, one that nobody can list and one with 60 files, opens the explorer with its button and with Ctrl+Shift+E, and checks where the panel opens, what each key and each click draw, the folders that they go into and up from, up to This PC, the keys that it keeps from the program, that it stays open when the window changes size or is minimized, and that it closes with a click outside it, which does nothing else, with its tab and with the window; `check-groups.ps1` starts meiga with two groups of tabs from its command line, one with a name and two tabs and one without a name, walks its tab bar with the pointer, and checks the labels of the groups and the room that they leave to the tabs, that a click on a label collapses and expands its group, also the one of the tab that is shown, whose counter of the tabs that it hides expands it too, that Ctrl+1 to Ctrl+9 count only the tabs that the bar shows, that each step of the wheel scrolls the strip a tab or a label when the tabs do not fit, and what each of those draws; `check-groupmenu.ps1` starts meiga with a group of tabs from its command line, and checks the menu of a group, from Ctrl+Shift+G and with the right button on its label or on its counter, with its submenu of colours, which the pointer opens after the pause of Windows, the menus of the groups as a menu bar, the items of the groups in the menu of a tab, the name of a group, which is edited in its label, also when a click on the bar ends it, the label of a group that the strip scrolled out of view, and the question before closing a group, also with all the tabs in it, and what each of those draws; `check-tabdrag.ps1` drags tabs along the bar of meiga, and checks the threshold of Windows, the gap that goes to the nearest place, a tab that goes into a group once it covers more than half of its label, and a tab of a group that goes out of it past its end, Esc, which nothing else gets, also while it repeats, and the loss of the mouse, which put the tab back, a press on a tab that drags nothing once the window moves, a name edited during a drag, and the strip that scrolls by itself while the tab is pushed against one of its sides, but not while it only touches it, and that brings the tab back into view after Esc, and what each of those draws; `check-groupdrag.ps1` drags a group of tabs along the bar of meiga by its label, and checks the threshold of Windows, within which the button that goes up on the label still collapses the group, also once the window moves, the group that collapses while it is dragged, as the other tabs keep their width, Esc, which nothing else gets, and the loss of the mouse, which put the group back, a tab that goes into the group once it leans a quarter of its width into it, and out of it at the end of the tabs, the tab that is shown, which leaves its collapsed group, the only tab of a group, which drags its group, and the other tabs, which keep their width while a group is dragged after the middle button closes a tab, also when Windows says that the pointer left the window, until the pointer leaves the bar after the drop, and what each of those draws; `check-session.ps1` starts meiga three times, with groups of tabs from its command line, and checks, byte by byte, the session that it saves in `%LOCALAPPDATA%\meiga\session.toml`: the first save, 2 s after the start and not before, the name of a tab, the folder that its program gives, a collapsed group and the active tab, the window maximized, minimized and restored, the saves while the window moves without stopping, at most one every 2 s, that nothing is written when nothing that the file keeps changes, a write that fails without a word while the file is kept open, the last save when the window closes, only the window when the last tab closes it, and `WM_QUERYENDSESSION` and `WM_ENDSESSION`, also while a message box asks, and with the window minimized and the folder that a hidden tab gave. Their windows appear for a moment: do not click or type while `check-present.ps1`, `check-keyboard.ps1`, `check-mouse.ps1`, `check-resize.ps1`, `check-tabs.ps1`, `check-tabbar.ps1`, `check-menu.ps1`, `check-rename.ps1`, `check-profiles.ps1`, `check-shell.ps1`, `check-state.ps1`, `check-shortcuts.ps1`, `check-exit.ps1`, `check-manytabs.ps1`, `check-titlebar.ps1`, `check-explorer.ps1`, `check-groups.ps1`, `check-groupmenu.ps1`, `check-tabdrag.ps1`, `check-groupdrag.ps1` or `check-session.ps1` runs. With `-Layout`, `check-keyboard.ps1` may change the keyboard layout of the whole session until it ends. `check-mouse.ps1`, `check-resize.ps1`, `check-tabs.ps1` and `check-exit.ps1` use the clipboard, and put its text back at the end; `check-mouse.ps1`, `check-resize.ps1`, `check-tabbar.ps1`, `check-menu.ps1`, `check-rename.ps1`, `check-profiles.ps1`, `check-shortcuts.ps1`, `check-exit.ps1`, `check-manytabs.ps1`, `check-titlebar.ps1`, `check-explorer.ps1`, `check-groups.ps1`, `check-groupmenu.ps1`, `check-tabdrag.ps1`, `check-groupdrag.ps1` and `check-session.ps1` also move the mouse pointer, and put it back. `test-scenarios.ps1` also checks the bash version of the load scenarios in WSL, and skips it with a warning when WSL has no bash 5. On Linux, CI checks the bash scripts, also the one of the shell integration, with [ShellCheck](https://www.shellcheck.net/) and runs them.

To see what a program sends through the ConPTY, run it in the console example of `meiga-win`. It prints each block of output with the control characters in sight, and sends each line that you type, followed by Enter; Ctrl+Z and Enter close the session:

```powershell
cargo run -p meiga-win --example conpty                     # cmd, in the ConPTY of meiga
cargo run -p meiga-win --example conpty -- --system         # cmd, in the ConPTY of Windows
cargo run -p meiga-win --example conpty -- pwsh -NoLogo     # any command line
```

With `--record <file>`, it also records the output, block by block, and with `--quiet` it only prints the end of the session. The console example of `meiga-core` gives a recording to the terminal of meiga as fast as it can, and prints how fast the terminal read it and, with `--screen`, what it shows at the end, and what the shell said: its folder, the last mark of its prompt and the exit code of its last command (OSC 7, 9;9 and 133):

```powershell
cargo run --release -p meiga-win --example conpty -- --record ola.mrec cmd /c echo ola
cargo run --release -p meiga-core --example replay -- ola.mrec --screen
```

Another console example of `meiga-core` tries the logic of the tabs by hand. Type commands such as `new`, `close b`, `move a 3`, `activate a` or `next`, and it prints the tab bar as text, with the active tab between brackets. It also tries the groups of tabs: `group b`, `join c b`, `rename b logs`, `color b green`, `collapse b`, `movegroup b 1` or `place d 2 b`, which moves a tab and puts it in the group of another one, as a drag on the bar does, and the bar shows each group between parentheses, after its colour and its name, or between braces when it is collapsed; `help` lists the commands:

```powershell
cargo run -p meiga-core --example tabs
```

The console example `field` of `meiga-win` tries the text field that the names of the tabs will use, with the keys of your keyboard and the clipboard of Windows: type, select with Shift, move by words with Ctrl, copy, cut, paste and undo. A line under the field tells what each key did. Enter shows the text, and Esc ends; F5 pastes too, because the terminal where it runs keeps keys such as Ctrl+V and Shift+Insert for itself:

```powershell
cargo run -p meiga-win --example field
cargo run -p meiga-win --example field -- --columns 12 --limit 30 meiga
```

The console example `folders` of `meiga-win` tries the explorer of meiga in the console: it lists a folder, the folders first, in the order of the Explorer of Windows, and goes through the folders with the arrows, Enter and Backspace, also up to This PC, which lists the drives; Ctrl+H shows the hidden entries, F5 reads the folder again, and Esc ends. The second line tells how long each listing took, on its own thread, from the request to the sorted listing:

```powershell
cargo run -p meiga-win --release --example folders
cargo run -p meiga-win --release --example folders -- C:\Windows
```

The latest build of each pull request can be downloaded from the artifacts of its CI run.

## Running

```powershell
.\target\release\meiga.exe                     # the default profile: PowerShell 7 or, if it is not installed, Windows PowerShell
.\target\release\meiga.exe cmd /k title Hello  # any program, with its arguments
.\target\release\meiga.exe pwsh -NoProfile -NoExit -File tools\terminal-sample.ps1
```

The command line is `meiga [--trace-frames <file>] [--marks] [--group <name> <colour> <tabs>]... [--] [<program> [<arguments>]]`: the options of meiga go before the program, everything after the program is for it, and `--` ends the options. `--marks` draws a magenta border around the areas that each frame presents. `--group`, which can be repeated, opens after the first tab that many tabs, from 1 to 100, with the default profile, in a new group of tabs with that name, which can be empty (`""`), and that colour: `blue`, `purple`, `pink`, `red`, `orange`, `yellow`, `green` or `cyan`; for example, `meiga --group build blue 3 --group "" red 2`. The menus of the groups make them too. Type in the window as in any terminal: the keys reach the program as in the Windows console, and Alt+F4 and Alt+Space close the window and open its menu, as in any other window. When the program of a tab ends with exit code 0, as `exit` in PowerShell, its tab closes, and closing the last tab closes the window, so `meiga cmd /c dir` opens and closes. Any other end, or a program that cannot start, leaves the tab, which tells how it ended, or why the program could not start, with a line more when its folder is not there: press Enter to start the program again in the same tab, with the same profile and command line, in the last folder that its shell gave if it can, or Ctrl+D to close the tab. What the last program wrote goes to the scrollback. A new tab shows at once, also the first one, while Windows starts its program: what you type meanwhile reaches the program once it starts. When the window closes, meiga closes the sessions of its tabs, which asks their programs to end, and waits until the sessions have ended before it exits, also the ones whose programs were still starting: a program that had not connected to its console yet would not get the close, so meiga waits for it to connect, a second at most, and then ends it, usually before it runs any code of its own. A session that gets stuck as it closes, because another program was connecting to its console just then, ends its programs once 10 s pass without any of them ending.

The tab bar at the top of the window shows a tab for each shell, with the title that its program sets or, without one, or with only the path of its program, which cmd and PowerShell leave, the name of the folder of its shell (`~` for your home folder), or of its profile. The title of the window does the same. A reset of the screen (`ESC c`) keeps the title, as in Windows Terminal, and the titles that the program saved; a title of more than 1000 characters is ignored. Click a tab to show it, and double-click it to rename it; click its × or middle-click it to close it; and click + to open a tab with the default profile. When the tabs do not fit, they all shrink alike, down to a narrowest width, and then the bar scrolls them: the wheel on the bar scrolls a tab, or a label or a counter of a group, for each notch, and the arrows on both sides of the tabs scroll them too, also while the left button stays down, with the buttons + and ▾ after them, before the buttons of the window. The tab that is shown, and the one whose menu the keyboard opens, scroll into view; so does the tab that is shown when you choose it again, with its shortcut or a click on it, after the wheel or the arrows left it out of view. When the × or the middle button closes a tab, the others keep their width and their place while the pointer stays on the bar, so that the next × is under it. Drag a tab along the bar to move it: once the pointer goes past the drag threshold of Windows, the tab follows it, also when the pointer leaves the bar, and the tabs that it covers by half jump out of its way, to leave a gap where it will drop, also into a group or out of it, as below. Release the button to drop it there, or press Esc to put it back. While the tabs do not fit, pushing the tab against a side of the bar scrolls the tabs, an item at once and another one every 100 ms. Next to its title, a red cross tells that the program of a tab has ended or could not start; on a hidden tab, a bell tells that its program rang the bell, and a dot that it wrote something, until the tab is shown. A group of tabs has a label before its tabs, a chip of its colour with its name, or a square of its colour without one, and a line of its colour below them; the tab that is shown, if it is in the group, has a frame of that colour instead. Click the label to collapse the group, which hides its tabs, and click it again to expand it. The tab that is shown never hides: in a collapsed group, it stays next to the label, followed by a counter of the other tabs, `+N`, which expands the group when you click it. The label of a collapsed group also shows, before its name, the first indicator of the tabs that it hides. A dragged tab goes into a group and out of it as in Chrome: between the label and the tabs of a group, it is in the group, and before the label, out of it; right after the last tab of an expanded group, a tab goes into the group once its left side is a quarter of its width into it, and a tab of the group stays in it until its left side passes the end of the group, but at the end of the tabs, it leaves the group once the pointer wants it further; and it goes past a collapsed group whole. Meanwhile, the line of the group goes below it, and the tab that is shown takes the frame of its colour. The only tab of a group drags the whole group, with its label, never into another group; and the tab that is shown can leave its collapsed group, which stays collapsed. Drag the label to move the whole group: past the drag threshold, the group collapses, and only its label follows the pointer, lighter, over the tabs, which keep their width meanwhile; it goes to the nearest place, never into another group, and the button that goes up drops it there, expanded again if it was, or Esc puts it back. Right-click the label, or the counter, to open the menu of the group, or press Ctrl+Shift+G to open, below its label, the menu of the group of the tab that is shown, or of the nearest group: Rename group edits its name in its label; Colour opens a submenu with the eight colours, the one of the group in bold; New tab in group opens a tab with the default profile at the end of the group, and shows it; Collapse group or Expand group; Ungroup takes its tabs out of it, where they are; and Close group closes the group and its tabs, always after asking, and if the group has all the tabs, a tab with the default profile opens first, out of it. In the menu of a group, Left and Right open the menu of the previous and of the next group, as in a menu bar. Right-click a tab to open its menu, or press the Menu key or Shift+F10 to open the menu of the tab that is shown: Rename tab gives it a name of your own; Duplicate tab opens a tab with the same profile and program right after it, in the last folder that its shell gave if it can, and with its name; Restart tab, once the program of the tab has ended, starts it again in the tab; Add tab to new group puts the tab in a new group, whose name you can type at once, or leave without one with Esc; Add tab to group opens a submenu with the other groups, each with a square of its colour, and puts the tab in the one that you choose; Remove from group takes it out of its group; and Close tab, Close other tabs and Close tabs to the right close tabs. In the menu, the arrows, Home and End move the highlight, Enter chooses, and Esc or a click outside it closes it; Right, Enter or a click on an item with ▸ opens its submenu beside it, and so does the pointer once it rests on the item for a moment, and Left or Esc closes it. Ctrl+Shift+T opens a tab with the default profile, at the end, and shows it, and Ctrl+Shift+1 to Ctrl+Shift+9 open the profile at that place of the menu of the profiles; Ctrl+Tab or Ctrl+Page Down and Ctrl+Shift+Tab or Ctrl+Page Up show the next and the previous tab, Ctrl+1 to Ctrl+8 the tab at that place of the bar, and Ctrl+9 the last one of the bar, without the tabs that a collapsed group hides; Ctrl+Shift+R renames the tab that is shown, Ctrl+Shift+D duplicates it, and Ctrl+Shift+W closes it and ends its programs. Closing the last tab closes the window. While the shell of a tab runs a command, which PowerShell and bash tell with their shell integration, and cmd with its title, closing it, with its × or a shortcut or a menu, also with other tabs, or closing the window asks first, with Cancel chosen; a program without the shell integration never asks, nor does the end of a program. Ctrl+T and Ctrl+W still reach the program, and so does AltGr, which writes characters such as `@` or `€`, and is never a shortcut. Only the first tab, and its copies, run the program of the command line. The programs of the tabs that are not shown keep running, but meiga only draws their titles, and what they tell, in the bar: the window takes the size of a tab when it shows it, if the window changed meanwhile. The zoom is the same for all the tabs.

To rename a tab, its title turns into a field with the text that the tab shows, all of it selected: type the name and press Enter to keep it, or Esc to leave the tab as it was; a click outside the field keeps the name too, and then does what it does: it shows another tab, selects in the terminal, or, on the free part of the bar or on the edges of the window, moves it, maximizes it or resizes it. The name replaces the title of the program in the tab, and in the title of the window while the tab is shown, and stays when the program starts again; the spaces at its ends go away. An empty name, or one of only spaces, gives the tab the titles of its program back, and Enter without changing the text keeps no name. The field edits as the text boxes of Windows: the arrows, Home and End move the caret, with Ctrl by words and with Shift selecting, Ctrl+A selects all, Ctrl+Z and Ctrl+Y undo and redo, and Ctrl+C, Ctrl+X and Ctrl+V copy, cut and paste; the mouse selects too, a word with a double click and all the text with a triple click. While it is open, the keys are for it, as for a menu, and the shortcuts do nothing; the caret blinks as the cursor, which looks as without the focus meanwhile. The name of a group is edited in the same way, in its label, which is as wide as it gets meanwhile; an empty name leaves the group without one.

The tab bar is also the title bar of the window. The buttons on its right minimize, maximize or restore, and close the window, and the pointer on the button to maximize shows the snap layouts of Windows 11. Drag a free part of the bar to move the window, and double-click it to maximize or restore the window; right-click it to open the menu of the window at the pointer, or press Alt+Space to open it below the bar. While the window is not maximized, a thin band above the tabs resizes it, as its other edges do. Between the ▾ and the buttons of the window there is always room to drag it, also with many tabs.

Ctrl+Shift+E, or the button with a folder at the left of the bar, which stays lit meanwhile, opens the explorer: a panel on the left of the window, from the bar to the bottom, a third of its width, over the terminal, which keeps its size. It opens at the last folder of Windows that the shell of the tab gave or, without one, as in a tab of WSL, where its program started; opened again at the folder that it showed, it reads the folder again and keeps the selection. The path goes at the top, and below, the folders first and then the files, in the order of the Explorer of Windows, with their icons; the hidden ones are dimmer. Up and Down, Page Up and Page Down, Home and End move the selection; Right or Enter go into the selected folder, and Left, Backspace or Alt+Up go up, with the folder where you were selected; above the roots, This PC lists the letters of the drives. Ctrl+H shows or hides the hidden entries until meiga ends, F5 reads the folder again, and Esc, Ctrl+Shift+E or the button close the explorer. Click an entry to select it, and double-click a folder to go into it; the wheel and the scroll bar scroll the entries without moving the selection, and a click on a part of the path goes to its folder. While the explorer is open, the keys and the mouse are for it, and a click outside it closes it and does nothing else; it stays open when the window loses the focus, moves or changes its size, and closes with its tab. A folder that takes more than 0.3 s to read shows `Reading…`, one that cannot be read tells why, and an empty one, `This folder is empty.`

Type a few letters to filter the entries of the folder, without case nor accents: the ones that have the letters in order stay, the best one first and selected, with those letters in blue and bold, in a row below the path that also tells how many match, or `No matching entries.` Backspace deletes a letter, Ctrl+V pastes, and Esc deletes the filter, which going to another folder deletes too. The letters also search below the folder, but not in This PC: a thread in the background walks the folders below once, down to 10 folders, 100 000 entries or 5 s, and filters what it walked with each letter. What it finds goes among the entries of the folder, by how well it matches, with its own folder after its name, dimmer; Enter or a double click on a folder found below goes into it, and on a file, to its folder, with the file selected. While it searches, the count ends with `…`, and with `+` if a limit left out folders, and with nothing that matches yet, the explorer says `Searching…`. The search skips the folders `.git`, `.hg`, `.jj`, `.svn`, `.vs`, `bin`, `node_modules`, `obj` and `target`, and the hidden entries unless Ctrl+H shows them, and it does not go into links. The table `[explorer]` of `config.toml` changes the folders that it skips:

```toml
[explorer]
ignore = [".git", "node_modules", "dist"]  # instead of the ones of meiga; [] skips none
```

The ▾ next to the button +, or Ctrl+Shift+Space, opens the menu of the profiles, with the default one in bold: choose one to open it in a tab at the end. meiga finds them without starting any process, each time that the menu opens: PowerShell 7, Windows PowerShell and Command Prompt, which start in your home folder, the WSL distributions that are installed, which start in their Linux home folder, and Git Bash. Their programs get `TERM_PROGRAM=meiga`, `TERM_PROGRAM_VERSION` and `COLORTERM=truecolor`, which `WSLENV` also passes to the programs of WSL, and not the variables of Windows Terminal (`WT_SESSION` and `WT_PROFILE_ID`). An optional file, `%APPDATA%\meiga\config.toml`, changes, hides or adds profiles, and chooses the default one, which the button +, Ctrl+Shift+T and the first tab open:

```toml
default_profile = "Ubuntu"

[[profiles]]
name = "Command Prompt"
hidden = true

[[profiles]]
name = "Build"
command = 'pwsh -NoExit -File "%USERPROFILE%\build.ps1"'
directory = 'C:\src\meiga'
```

An entry with the name of a profile that meiga finds changes its command line or its folder, or hides it; one with a new name and a `command` adds a profile after them; and one without a `command`, nor a profile of its name, is ignored, so the same file works on computers without the same shells. `command` and `directory` expand `%NAME%` variables, and a `directory` of `~` is the home folder. meiga reads the file when it starts. If it has errors, a message box in front of the window tells where each one is, and meiga ignores what is wrong, or the whole file if it is not TOML, and uses its default values instead.

In PowerShell 7 and Windows PowerShell, meiga loads its shell integration after your profiles: a script that meiga carries inside, and writes to `%LOCALAPPDATA%\meiga\meiga.ps1` when it starts, wraps your prompt and tells the terminal the folder of the shell, where its prompt and the output of each command start, and the exit code of each command (OSC 133 and 9;9), without changing what your prompt shows, nor `$?`, `$LASTEXITCODE` or your strict mode; it works with oh-my-posh and starship too. meiga runs `-NoExit -Command "try { . '<the script>' } catch {}"` after the command line of a PowerShell that has no other arguments than `-NoLogo` and `-NoProfile`, as the profiles that it finds, and of `meiga pwsh`, so PowerShell does not show its banner. The script respects the execution policy: with Restricted, which Windows PowerShell has on a desktop Windows that nobody changed, or AllSigned, it does not load, without an error, and `Set-ExecutionPolicy -Scope CurrentUser RemoteSigned` lets it load for your user; in constrained language mode, it does nothing.

In cmd, meiga puts a `PROMPT` in the environment of its tabs, with any arguments, also `meiga cmd`, that tells the terminal the folder (OSC 9;9) and where the prompt starts and ends (OSC 133 A and B): your `PROMPT`, or `$P$G`, the one of cmd, between those sequences, so the prompt looks the same, and the command line of the tab stays as it is. cmd cannot tell the exit code of a command, nor when it starts. A `PROMPT` that already writes some of these sequences, as the recipe of Windows Terminal for the folder, only gets the ones that it lacks, and one that writes them all stays as it is; and an AutoRun, a `prompt` or a `set PROMPT=` that changes the prompt drops them, as well as a prompt of Clink, which writes them itself with `clink set terminal.shell_integration on`. A batch file with `echo on` shows the prompt before each line, also its sequences, which stay in its output if you redirect it to a file.

In bash in WSL, the shell integration loads with a line at the end of your `~/.bashrc`, which you add once in each distribution: in a tab of it in meiga, run

```bash
bash "$MEIGA_BASH"
```

It shows the line, `if [ -r "${MEIGA_BASH-}" ]; then . "$MEIGA_BASH"; fi # meiga`, and adds it only if you answer `y`, or another word that starts with it, as `yes`; to undo it, delete the line. meiga writes the script to `%LOCALAPPDATA%\meiga\meiga.bash` when it starts, and gives all its tabs its path in `MEIGA_BASH`, which WSL translates to a path of Linux, so the line does nothing outside meiga. In an interactive bash 5.1 or newer, the script adds itself at the end of `PROMPT_COMMAND`, after your prompt commands and those of themes such as starship or oh-my-posh, which keep the real `$?`, `PIPESTATUS` and `$_`, and tells the terminal the folder (OSC 7), where the prompt and the output of each command start, and the exit code of each command (OSC 133), without changing what your prompt shows. It starts no process, save at each prompt below a link of Linux, where it asks `pwd -P` in a subshell; but bash reads it from the drive of Windows, and starts about 11 % later. Bash reads `~/.bashrc` in the tabs of WSL through `~/.profile`: a `~/.bash_profile` that does not read it leaves the line without effect, and the installer tells you so. In Git Bash, the script does nothing yet.

To turn the shell integration of the three shells off, write `shell_integration = false` in `config.toml`.

Every key that meiga takes is a shortcut, also the ones that copy, paste, scroll back, zoom and open the menus, and the table `[shortcuts]` of `config.toml` adds, changes or frees them. A shortcut is written as in Windows Terminal: the modifier keys `ctrl`, `alt` and `shift` and a key, joined with `+`, where a key is a letter, a digit, `f1` to `f24`, `numpad0` to `numpad9`, or a name such as `enter`, `tab`, `space`, `pgup`, `pgdn`, `home`, `end`, `left`, `up`, `plus` or `minus`. Keys go by the key and not by the character that it writes, so `ctrl+shift+1` is the same shortcut with any keyboard layout:

```toml
[shortcuts]
"ctrl+t" = "new_tab"            # another shortcut for an action
"ctrl+6" = "none"               # Ctrl+6 reaches the program again
"alt+o" = "close_other_tabs"
```

The actions are `new_tab`, `close_tab`, `next_tab`, `previous_tab`, `tab_1` to `tab_N`, `last_tab`, `profile_1` to `profile_N`, `profile_menu`, `tab_menu`, `rename_tab`, `duplicate_tab`, `close_other_tabs`, `close_tabs_to_the_right`, `explorer`, `group_menu`, `copy`, `paste`, `scroll_up`, `scroll_down`, `scroll_page_up`, `scroll_page_down`, `scroll_to_top`, `scroll_to_bottom`, `zoom_in`, `zoom_out` and `zoom_reset`, and `none` frees the keys, which then reach the program. A shortcut to a tab or a profile that is not there does nothing. A wrong entry, or a second one with the same keys, is an error in the message box, and meiga ignores it.

Drag with the left button to select text, double-click to select a word or a whole path, and triple-click to select a line: the selection goes to the clipboard when the button goes up. Ctrl+C or Ctrl+Shift+C copy the selection and remove it (without a selection, Ctrl+C reaches the program), Esc removes it, and Ctrl+V, Ctrl+Shift+V or a right click paste the clipboard. Before pasting more than one line into a program that did not turn on bracketed paste, such as PowerShell, meiga asks. Programs that ask for the mouse, such as vim or htop, get the clicks and the wheel: hold Shift to select text in them.

The wheel scrolls back through the last 10 000 lines, as do Shift+Page Up and Shift+Page Down (with or without Ctrl), Ctrl+Shift+Up and Ctrl+Shift+Down (a line), and Ctrl+Shift+Home and Ctrl+Shift+End (the top and the bottom). The scroll bar on the right widens under the pointer: drag its thumb, or click above or below it to move a page. Output does not move the view while you read; typing a key for the program, or pasting, brings it back to the bottom. Dragging a selection above or below the window scrolls on its own. On the alternate screen, which full-screen programs use, those keys go to the program. Ctrl with + or - (= and - on a US keyboard, and also those of the numeric keypad), or Ctrl and the wheel, make the text bigger or smaller, from 6 to 72 points, and Ctrl+0 brings it back to 12 points.

meiga uses the `conpty.dll` and `OpenConsole.exe` next to `meiga.exe`, as in the zip file, and the ConPTY of Windows when they are missing. `package.ps1` also copies them next to `target\release\meiga.exe`. `tools\terminal-sample.ps1` writes a sample of colours, styles and wide characters, to check a terminal by eye.

## Measuring

`tools\perf\measure.ps1` measures the CPU, wakeups, memory and threads of a terminal and of the parts of Windows that put it on the screen (the Desktop Window Manager and Remote Desktop). It works with any terminal and does not need administrator rights. The results are printed and saved as CSV in `.perf\`, which is not committed:

```powershell
.\tools\perf\measure.ps1 WindowsTerminal -Duration 60 -Label idle
```

`tools\perf\run-scenario.ps1` measures a terminal while it runs a load scenario: a spinner (`spinner`), an AI tool that streams its answers (`ai-stream`), or printing a 50 MiB file (`bigfile`). Each scenario has a PowerShell and a bash version, for WSL tabs. Run `run-scenario.ps1` from another terminal: it shows the command to run in the measured one, measures 3 windows of 60 s, and prints a summary with a verdict on how stable the results are:

```powershell
.\tools\perf\run-scenario.ps1 spinner WindowsTerminal
.\tools\perf\run-scenario.ps1 ai-stream warp -Shell wsl
```

With `-Start`, it starts a terminal that runs the program of its command line, such as meiga, with the scenario as its program, and closes it at the end. With `-Maximized` too, it starts it maximized:

```powershell
.\tools\perf\run-scenario.ps1 bigfile -Start .\target\release\meiga.exe
.\tools\perf\run-scenario.ps1 spinner -Start .\target\release\meiga.exe -Maximized
```

`tools\perf\measure-startup.ps1` measures how long `meiga.exe` takes to open its window, with its shell started: it starts it 20 times, closes it each time, and prints the median and the 95th percentile of the time until the window is painted:

```powershell
.\tools\perf\measure-startup.ps1
```

`tools\perf\measure-frames.ps1` measures what the frames of meiga cost to meiga, to the Desktop Window Manager and to Remote Desktop: it starts `meiga.exe` maximized with `--bench partial`, which moves a small square without a pause, then with `--bench full`, which changes the whole window at each frame, and then with `--bench text`, which fills the whole window with text that changes at each frame. Do not use the computer while it measures:

```powershell
.\tools\perf\measure-frames.ps1
```

The benchmark of the scanner, which finds in the output what the shell says before the parser reads it, measures what the scanner costs against the terminal with the same output, round after round: five outputs that it makes, the recordings of the tests and, if given, other recordings, whose relative paths are taken from the folder of the repository:

```powershell
cargo bench -p meiga-core --bench scanner
cargo bench -p meiga-core --bench scanner -- --rounds 21 .perf\bigfile.mrec
```

The benchmark of the session measures what saving the session costs on the thread of the window, with 1 tab and with 30: the text of `session.toml`, the comparison with the last one, and the copy that goes to the thread that writes it; and what reading the file costs. It fails if the text does not read as the session:

```powershell
cargo bench -p meiga-core --bench saved
cargo bench -p meiga-core --bench saved -- --rounds 41
```

The benchmark of the listing reads a folder of 5 000 entries that it makes, and `System32`, in each way of Windows and as the explorer reads them, on its own thread: from the request to the sorted listing, which has to take less than 50 ms, also through 9P in WSL, if there is a distribution. Over that budget it fails, as the benchmarks of the filter and of the search do over theirs. It also reads the folders given:

```powershell
cargo bench -p meiga-win --bench listing
cargo bench -p meiga-win --bench listing -- --rounds 41 C:\Windows\WinSxS
```

`tools\perf\measure-explorer.ps1` measures the explorer of `meiga.exe` from a key to the frame that shows its result: opening the panel on a folder of 5 000 entries, each key of its filter, its search below `source\repos`, the same through 9P in WSL, and what meiga uses at rest with the panel open and after closing it, against the budgets of the explorer. It posts its keys to the window, so it also measures with Remote Desktop disconnected: with `-Away`, each part waits until the session has been disconnected or locked for a minute. It prints the results and saves them in `.perf\explorer\`:

```powershell
.\tools\perf\measure-explorer.ps1 -Away
.\tools\perf\measure-explorer.ps1 -Rounds 3 -Unit Open, Filter
```

Run `Get-Help` with `-Detailed` on each script for all the options, for example `Get-Help .\tools\perf\run-scenario.ps1 -Detailed`.

## Documentation

Detailed documentation of the architecture, the technologies and the code, written in Galician, is in [docs/](docs/README.md). The architecture decision records are in [docs/adr/](docs/adr/README.md).

## Contributing

This is a personal project and external contributions are not accepted at the moment.

## Security

See [SECURITY.md](SECURITY.md).

## License

Copyright (c) 2026 Serxio Simons Casasnovas. All rights reserved. See [LICENSE](LICENSE).
