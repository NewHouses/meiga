<#
.SYNOPSIS
Checks what meiga.exe does with what the shell of each tab says (ADR 0036): a
copy of a tab, and its program when it starts again, start in the folder of
its shell; the window shows the name of that folder while the program gives
no title, or only its own path; and closing a tab, or the window, while a
command runs in it asks first.

.DESCRIPTION
Starts meiga.exe once for each shell, with an APPDATA of its own, whose
config.toml makes that shell the default profile, and a LOCALAPPDATA of its
own: PowerShell 7, Windows PowerShell, cmd and, with WSL, the first
distribution that meiga finds, if the login shell of its user is bash 5.1 or
newer, in which the shell integration works. Without WSL, as in CI, the
check says so and leaves it out. With each one, it checks that:

1. the shell starts in the home folder, which the window shows as ~, the one
   of Windows, or for bash, the one of Linux, where it started; and it goes
   to a folder of the check, "secret O'Brien á;b", with a space, an
   apostrophe, an accent and a semicolon, and the title of the window
   becomes its name. Before that, PowerShell runs cmd /c, after which the
   console leaves the path of PowerShell as its title, and cmd leaves its
   own path at its prompt: neither counts as a title. The first line in bash
   gives it a prompt without a title, unlike the one of Ubuntu;
2. Ctrl+Shift+D opens a copy of the tab, whose shell starts in that folder:
   the check asks it to write its folder to a file. The command line of the
   copy is the one of the first tab, but for WSL, whose copy gets the folder
   as --cd;
3. when the program of the copy ends with exit code 3, the tab stays, and
   Enter starts it again in that folder, with its name as the title of the
   window;
4. while a command runs in that tab, Ctrl+Shift+W asks first, in a message
   box of meiga, "A command is running in this tab. Close it?": Cancel keeps
   the tab, with its shell, and OK closes it; the window shows the first tab
   again;
5. Ctrl+Shift+W closes, without asking, a new copy of the first tab at its
   prompt, after a command that went to another folder, idle: once the
   window shows its name, meiga has read the end of the command too;
6. while a command runs in the first tab, hidden behind a copy of it, at its
   prompt in idle, closing the window asks "A command is running in one of
   the tabs. Close them?": Cancel keeps the window, with both shells, and OK
   closes it; meiga.exe ends with exit code 0;
7. in another start, while a command runs in the only tab, after a cd to
   idle, Ctrl+Shift+W asks first, and after OK the window closes without
   asking again; and in a third start, when the program of the only tab
   ends with exit code 0, after exit, which PowerShell marks as a command
   that runs, and cmd says in its title, the window closes without asking.
   meiga.exe ends with exit code 0 both times.

The check knows that a command runs, and that meiga knows it, once the
window shows the title that the command gives first, or for cmd, the one
that cmd gives while it runs ping. The first line that the check types in
each PowerShell tells PSReadLine to save no line from then on, and has a
string with a secret, which keeps it out of the history file; bash gets
/dev/null as its HISTFILE, and the first line that the check types in each
one unsets it. At the end, the check checks that the history file of
PSReadLine of the user, and the history of bash in the distribution, did not
change.

The check types the characters as an IME gives them, without their keys, as
check-shell.ps1 does, so that the keyboard layout does not matter, and the
shortcuts with the state of their keys, as check-exit.ps1 does.

Before each start, the check deletes the session that the last one saved
in its LOCALAPPDATA, which meiga would restore (ADR 0050).

It needs PowerShell 7 (pwsh), and Windows PowerShell, which every Windows
has.

.PARAMETER Path
The executable to check. Defaults to target\release\meiga.exe.

.PARAMETER TimeoutSeconds
How long to wait for the window, for each shell to start, to answer and to
end, for each title and message box, and for meiga.exe to end.
#>
[CmdletBinding()]
param(
    [string]$Path,

    [ValidateRange(1, 600)]
    [int]$TimeoutSeconds = 30
)

# Windows PowerShell 5.1 can read this file but not run it: tell how to run
# it with PowerShell 7. tools/check-powershell.ps1 checks that this works.
if ($PSVersionTable.PSVersion.Major -lt 7) {
    $command = "pwsh -File $(Resolve-Path -Relative $PSCommandPath)"
    if ($PSBoundParameters.Count -gt 0) { $command += ' <the same parameters>' }
    Write-Host "This script needs PowerShell 7. Run it with: $command" -ForegroundColor Yellow
    exit 1
}

$ErrorActionPreference = 'Stop'
Set-StrictMode -Version Latest

# Not in param(): there, Windows PowerShell 5.1 leaves $PSScriptRoot empty and
# fails before the check above.
if (-not $Path) {
    $Path = Join-Path $PSScriptRoot '..\target\release\meiga.exe'
}
$Path = $ExecutionContext.SessionState.Path.GetUnresolvedProviderPathFromPSPath($Path)
if (-not (Test-Path -LiteralPath $Path -PathType Leaf)) {
    throw "$Path does not exist. Build it first with: cargo build --release"
}
$exe = Split-Path -Leaf $Path

# A distribution of WSL that meiga finds, as check-shell.ps1 chooses it.
$distribution = Get-ChildItem 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Lxss' -ErrorAction Ignore |
    ForEach-Object { Get-ItemProperty -LiteralPath $_.PSPath } |
    Where-Object {
        $_.PSObject.Properties['DistributionName'] -and $_.PSObject.Properties['State'] -and
        $_.State -eq 1 -and $_.DistributionName -notmatch '^(docker|rancher)-desktop'
    } |
    Select-Object -First 1 -ExpandProperty DistributionName

if (-not ('Meiga.Tools.StateCheck' -as [type])) {
    Add-Type -Namespace Meiga.Tools -Name StateCheck -MemberDefinition @'
[StructLayout(LayoutKind.Sequential)]
public struct MSG { public IntPtr hwnd; public uint message; public UIntPtr wParam; public IntPtr lParam; public uint time; public int x, y; }

public delegate bool EnumProc(IntPtr window, IntPtr parameter);

[DllImport("user32.dll")]
public static extern uint GetWindowThreadProcessId(IntPtr window, out uint process);

[DllImport("kernel32.dll")]
public static extern uint GetCurrentThreadId();

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PeekMessageW(out MSG message, IntPtr window, uint first, uint last, uint remove);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool AttachThreadInput(uint thread, uint to, [MarshalAs(UnmanagedType.Bool)] bool attach);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool SetKeyboardState(byte[] state);

[DllImport("user32.dll")]
public static extern IntPtr GetKeyboardLayout(uint thread);

[DllImport("user32.dll")]
public static extern uint MapVirtualKeyExW(uint code, uint type, IntPtr layout);

[DllImport("user32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool PostMessageW(IntPtr window, uint message, UIntPtr wParam, IntPtr lParam);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
public static extern bool IsWindow(IntPtr window);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool IsWindowVisible(IntPtr window);

[DllImport("user32.dll")]
public static extern IntPtr GetWindow(IntPtr window, uint command);

[DllImport("user32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool EnumThreadWindows(uint thread, EnumProc callback, IntPtr parameter);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int GetClassNameW(IntPtr window, System.Text.StringBuilder name, int count);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern uint GetDlgItemTextW(IntPtr dialog, int id, System.Text.StringBuilder text, int count);

[DllImport("user32.dll", CharSet = CharSet.Unicode)]
static extern int GetWindowTextW(IntPtr window, System.Text.StringBuilder text, int count);

[DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
static extern uint GetLongPathNameW(string path, System.Text.StringBuilder longPath, uint length);

[DllImport("kernel32.dll", SetLastError = true)]
static extern IntPtr OpenThread(uint access, [MarshalAs(UnmanagedType.Bool)] bool inherit, uint id);

[DllImport("kernel32.dll")]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool CloseHandle(IntPtr handle);

[DllImport("kernel32.dll", SetLastError = true)]
static extern uint SuspendThread(IntPtr thread);

[DllImport("kernel32.dll")]
static extern uint ResumeThread(IntPtr thread);

[DllImport("kernel32.dll", SetLastError = true)]
[return: MarshalAs(UnmanagedType.Bool)]
static extern bool GetThreadContext(IntPtr thread, IntPtr context);

// Posts messages to a window, as in check-exit.ps1: each one is three
// numbers, the message, its wParam and its lParam. The thread of the window
// is suspended meanwhile, so it reads all of them before the input that
// Windows makes, and gets `state` as its key state, which this thread
// shares: the key state changes as the thread reads its input, so it is set
// while the thread is suspended, for the keys of the messages.
public static void PostAll(IntPtr window, uint thread, long[] messages, byte[] state)
{
    // THREAD_SUSPEND_RESUME | THREAD_GET_CONTEXT
    IntPtr handle = OpenThread(0x0002 | 0x0008, false, thread);
    if (handle == IntPtr.Zero) throw new System.ComponentModel.Win32Exception();
    // A CONTEXT of x64: 1232 bytes, aligned to 16.
    IntPtr memory = Marshal.AllocHGlobal(1232 + 16);
    try
    {
        if (SuspendThread(handle) == uint.MaxValue) throw new System.ComponentModel.Win32Exception();
        try
        {
            // SuspendThread does not wait until the thread stops; reading its
            // context does. ContextFlags: CONTEXT_CONTROL of x64.
            IntPtr context = new IntPtr((memory.ToInt64() + 15) & ~15L);
            Marshal.WriteInt32(context, 0x30, 0x00100001);
            if (!GetThreadContext(handle, context)) throw new System.ComponentModel.Win32Exception();
            if (!SetKeyboardState(state)) throw new System.ComponentModel.Win32Exception();
            for (int i = 0; i + 2 < messages.Length; i += 3)
            {
                if (!PostMessageW(window, (uint)messages[i], new UIntPtr((ulong)messages[i + 1]), new IntPtr(messages[i + 2])))
                    throw new System.ComponentModel.Win32Exception();
            }
        }
        finally { ResumeThread(handle); }
    }
    finally
    {
        Marshal.FreeHGlobal(memory);
        CloseHandle(handle);
    }
}

static string ClassOf(IntPtr window)
{
    var name = new System.Text.StringBuilder(256);
    GetClassNameW(window, name, name.Capacity);
    return name.ToString();
}

// The visible dialog boxes of the thread `thread`, as a message box.
public static IntPtr[] DialogsOf(uint thread)
{
    var dialogs = new System.Collections.Generic.List<IntPtr>();
    EnumThreadWindows(thread, (window, parameter) =>
    {
        if (ClassOf(window) == "#32770" && IsWindowVisible(window)) dialogs.Add(window);
        return true;
    }, IntPtr.Zero);
    return dialogs.ToArray();
}

// The text of a message box: the one of its control 0xFFFF.
public static string MessageOf(IntPtr dialog)
{
    var text = new System.Text.StringBuilder(4096);
    GetDlgItemTextW(dialog, 0xFFFF, text, text.Capacity);
    return text.ToString();
}

// The title of a window. For a window of another process, Windows gives the
// text that it keeps, without a message to the window, which can be in a
// message box meanwhile.
public static string TitleOf(IntPtr window)
{
    var text = new System.Text.StringBuilder(4096);
    GetWindowTextW(window, text, text.Capacity);
    return text.ToString();
}

// The long form of the path of a folder that exists: with the long names of
// the folders that have a short one too, as RUNNER~1.
public static string LongPathOf(string path)
{
    var longPath = new System.Text.StringBuilder(32768);
    uint length = GetLongPathNameW(path, longPath, (uint)longPath.Capacity);
    if (length == 0 || length >= longPath.Capacity) throw new System.ComponentModel.Win32Exception();
    return longPath.ToString();
}
'@
}
$api = [Meiga.Tools.StateCheck]

$WM_CLOSE = 0x0010
$WM_KEYDOWN = 0x0100
$WM_KEYUP = 0x0101
$WM_CHAR = 0x0102
$WM_COMMAND = 0x0111
$MAPVK_VK_TO_VSC = 0
$GW_OWNER = 4
$IDOK = 1
$IDCANCEL = 2
$VK_RETURN = 0x0D
# The modifier keys of the shortcuts: the key whose messages go down and up,
# and the keys that they set down in the key state.
$chordKeys = @{
    Ctrl = @{ Code = 0x11; Down = 0x11, 0xA2 }
    Shift = @{ Code = 0x10; Down = 0x10, 0xA0 }
}

$work = Join-Path ([IO.Path]::GetTempPath()) "meiga-check-state-$PID"
Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
$null = New-Item -ItemType Directory -Force -Path $work
# The long form, which the shells keep and write.
$work = $api::LongPathOf($work)
$folderName = "secret O'Brien $([char]0x00E1);b"
$folder = Join-Path $work $folderName
$null = New-Item -ItemType Directory -Force -Path $folder
$null = New-Item -ItemType Directory -Force -Path (Join-Path $work 'idle')
$local = Join-Path $work 'local'
$null = New-Item -ItemType Directory -Force -Path $local

# The history file of PSReadLine, as check-shell.ps1 reads it.
$history = Join-Path ([Environment]::GetFolderPath('ApplicationData')) 'Microsoft\Windows\PowerShell\PSReadLine\ConsoleHost_history.txt'
function Get-HistoryState {
    $file = Get-Item -LiteralPath $history -Force -ErrorAction Ignore
    if ($file -and $file.Length) { "$($file.Length) bytes, written $($file.LastWriteTimeUtc.ToString('o'))" } else { 'empty' }
}
$historyBefore = Get-HistoryState

# $Text in single quotes for PowerShell: each of its single quotes twice,
# also the typographic ones, which PowerShell reads as single quotes.
function Get-SingleQuoted([string]$Text) {
    $quoted = [Text.StringBuilder]::new("'")
    foreach ($character in $Text.ToCharArray()) {
        if ("'$([char]0x2018)$([char]0x2019)$([char]0x201A)$([char]0x201B)".Contains($character)) {
            $null = $quoted.Append($character)
        }
        $null = $quoted.Append($character)
    }
    $null = $quoted.Append("'")
    $quoted.ToString()
}

# $Text in single quotes for bash, which cannot have one inside them: each
# one closes them, goes escaped, and opens them again.
function Get-BashQuoted([string]$Text) {
    "'" + $Text.Replace("'", "'\''") + "'"
}

# What the check types in a shell of $Kind, for $What, with the file of its
# answer, $File, and the folder where it goes, $Folder, as paths of that
# shell:
# - cd: it goes to the folder, and writes it to the file; PowerShell runs
#   cmd /c first, which leaves its path as the title of the console;
# - where: it writes its folder to the file;
# - exit: it ends with exit code 3;
# - sleep: it gives a title, which tells the check that the command runs,
#   or cmd gives one, and waits for two minutes.
# PSReadLine keeps out of its history file a line with a string with a
# secret, but for some, as the arguments of a method: the first line of
# each PowerShell turns its history file off (Test-Shell), and the others
# have one too.
function Get-Line([string]$Kind, [string]$What, [string]$File, [string]$Folder) {
    switch ($Kind) {
        'PowerShell' {
            $where = "`$null = 'secret'; [IO.File]::WriteAllText($(Get-SingleQuoted $File), (Get-Location).ProviderPath)"
            switch ($What) {
                'cd' { "Set-Location -LiteralPath $(Get-SingleQuoted $Folder); cmd.exe /c 'rem secret'; $where" }
                'where' { $where }
                'exit' { "`$null = 'secret'; exit 3" }
                'sleep' { "`$Host.UI.RawUI.WindowTitle = 'secret sleeps'; Start-Sleep 120" }
            }
        }
        'cmd' {
            # The internal commands of a cmd with /u write UTF-16 to a file:
            # the code page of the console, which chcp would change, counts
            # only from the next line.
            $where = "cmd /d /u /c cd > `"$File`""
            switch ($What) {
                'cd' { "cd /d `"$Folder`" & $where" }
                'where' { $where }
                'exit' { 'exit 3' }
                'sleep' { 'ping -n 120 127.0.0.1 >nul' }
            }
        }
        'bash' {
            $where = "pwd > $(Get-BashQuoted $File)"
            switch ($What) {
                'cd' { "cd $(Get-BashQuoted $Folder) && $where" }
                'where' { $where }
                'exit' { 'exit 3' }
                'sleep' { "printf '\033]0;sleeps\007'; sleep 120" }
            }
        }
    }
}

# Whether $Title, the one of the window, is the one that the command of
# 'sleep' gives in a shell of $Kind.
function Test-Sleeping([string]$Kind, [string]$Title) {
    switch ($Kind) {
        'PowerShell' { $Title -ceq 'secret sleeps' }
        'cmd' { $Title -clike '* - ping *' }
        'bash' { $Title -ceq 'sleeps' }
    }
}

# Whether $Title, the one of the window, is the name of a folder, $Name, as
# the title of the tab.
function Test-FolderTitle([string]$Name, [string]$Title) {
    $Title -ceq $Name
}

# Waits until $Condition is true, or throws what $Failure says.
function Wait-For([scriptblock]$Condition, [scriptblock]$Failure) {
    $deadline = [DateTime]::UtcNow.AddSeconds($TimeoutSeconds)
    while (-not (& $Condition)) {
        if ($process.HasExited) {
            # The condition may wait for the end of meiga, which can come
            # right after it was looked at: look at it once more, if meiga
            # ended well, and not when it failed, which ends its shells too.
            if ($process.ExitCode -eq 0 -and (& $Condition)) { return }
            throw "$exe ended with exit code $($process.ExitCode): $(& $Failure)"
        }
        if ([DateTime]::UtcNow -gt $deadline) { throw (& $Failure) }
        Start-Sleep -Milliseconds 50
    }
}

# Shares the input of this thread with the one of the window, whose key
# state Send-Keys sets, as check-exit.ps1 does. This thread needs a message
# queue, which PeekMessageW creates.
function Join-Input {
    $message = [Meiga.Tools.StateCheck+MSG]::new()
    $null = $api::PeekMessageW([ref]$message, [IntPtr]::Zero, 0, 0, 0)
    if (-not $api::AttachThreadInput($api::GetCurrentThreadId(), $thread, $true)) {
        throw "AttachThreadInput failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    $script:attached = $true
}

# Stops sharing the input with the thread of the window, with no key down.
function Split-Input {
    if ($script:attached) {
        $null = $api::SetKeyboardState([byte[]]::new(256))
        $null = $api::AttachThreadInput($api::GetCurrentThreadId(), $thread, $false)
        $script:attached = $false
    }
}

# The message of $Code going down, or up: the message, its wParam and its
# lParam, with the scan code of the key.
function Get-Key([int]$Code, [bool]$Down) {
    $scan = $api::MapVirtualKeyExW($Code, $MAPVK_VK_TO_VSC, $layout)
    [long]$bits = 1 -bor ($scan -shl 16)
    if ($Down) {
        $WM_KEYDOWN, $Code, $bits
    }
    else {
        # The key was down (bit 30), and goes up (bit 31).
        $WM_KEYUP, $Code, ($bits -bor 0xC0000000L)
    }
}

# Posts key messages at once, with the keys of $Down down and no other one.
# If meiga has ended, it says so, instead of the error of its thread, which
# is not there any more.
function Send-Keys([long[]]$Messages, [int[]]$Down = @()) {
    $state = [byte[]]::new(256)
    foreach ($key in $Down) { $state[$key] = 0x80 }
    try {
        $api::PostAll($window, $thread, $Messages, $state)
    }
    catch {
        if ($process.WaitForExit(2000)) {
            throw "$exe ended with exit code $($process.ExitCode), and the check could not post its keys to its window."
        }
        throw
    }
}

# Types $Chord, as "Ctrl+Shift+D" or "Enter": its modifier keys go down, its
# key goes down and up, and its modifier keys go up, the other way round.
function Send-Chord([string]$Chord) {
    $parts = $Chord -split '\+'
    $modifiers = @(foreach ($part in ($parts | Select-Object -SkipLast 1)) { $chordKeys[$part] })
    $key = $parts[-1]
    $code = if ($key -cmatch '^[A-Z]$') { [int][char]$key } else { [int][ConsoleKey]$key }
    $reversed = @(for ($index = $modifiers.Count - 1; $index -ge 0; $index--) { $modifiers[$index] })
    $messages = @(
        foreach ($modifier in $modifiers) { Get-Key $modifier.Code $true }
        Get-Key $code $true
        Get-Key $code $false
        foreach ($modifier in $reversed) { Get-Key $modifier.Code $false }
    )
    Send-Keys ([long[]]$messages) @($modifiers | ForEach-Object { $_.Down })
}

# Types $Text in the window: each character as an IME gives it, with
# WM_CHAR and without its key, and then Enter, which goes down and up.
function Send-Line([string]$Text) {
    $messages = @(
        foreach ($character in $Text.ToCharArray()) { $WM_CHAR, [int]$character, 1 }
        Get-Key $VK_RETURN $true
        Get-Key $VK_RETURN $false
    )
    Send-Keys ([long[]]$messages)
}

# The shells of the tabs: the processes of $Program that meiga started. A
# process that ended before meiga started may have had a process with the
# same number as its parent.
function Get-Shells {
    @(Get-CimInstance Win32_Process -Filter "ParentProcessId = $($process.Id) AND Name = '$($shell.Program)'" |
            Where-Object { $_.CreationDate -ge $started })
}

# The consoles of the tabs: the one of the ConPTY of meiga, or the one of
# Windows if the ConPTY is not next to meiga.exe. Each one ends once meiga
# closes the session of its tab, also when it learns that its program ended
# without a clean end.
function Get-Consoles {
    @(Get-CimInstance Win32_Process -Filter "ParentProcessId = $($process.Id)" |
            Where-Object { $_.Name -in 'OpenConsole.exe', 'conhost.exe' -and $_.CreationDate -ge $started })
}

# Waits for a shell that is not one of $Known, which $What started, and
# returns it.
function Wait-NewShell([int[]]$Known, [string]$What) {
    $new = $null
    Wait-For {
        $script:new = Get-Shells | Where-Object { $_.ProcessId -notin $Known } | Select-Object -First 1
        $null -ne $script:new
    } { "$What did not start a new $($shell.Program) within $TimeoutSeconds s." }
    $script:new
}

function Test-Running([int]$Id) {
    $null -ne (Get-Process -Id $Id -ErrorAction Ignore)
}

# Waits until the shell $Id has ended, as $What says it should.
function Wait-Gone([int]$Id, [string]$What) {
    Wait-For { -not (Test-Running $Id) } { "$What, but its $($shell.Program) was still running $TimeoutSeconds s later." }
}

# Waits until $Test is true of the title of the window, as $What says it
# should be.
function Wait-Title([scriptblock]$Test, [string]$What) {
    Wait-For { & $Test ($api::TitleOf($window)) } { "$What, but the title of the window is '$($api::TitleOf($window))'." }
}

# Waits until the shell writes $Expected, its folder, to $File, after the
# check typed what $What says: cmd in UTF-16, and the others in UTF-8.
function Wait-Answer([string]$File, [string]$Expected, [string]$What) {
    $encoding = if ($shell.Kind -eq 'cmd') { 'unicode' } else { 'utf8' }
    $said = $null
    Wait-For {
        $script:said = Get-Content -LiteralPath $File -Raw -Encoding $encoding -ErrorAction Ignore
        $null -ne $script:said -and $script:said.Trim()
    } { "The shell did not write its folder within $TimeoutSeconds s, after $What." }
    $said = $script:said.TrimEnd("`r", "`n")
    if ($said -cne $Expected) {
        throw "After $What, the shell is in '$said', instead of '$Expected'."
    }
}

# Waits for the message box of meiga that says $Text, owned by its window,
# which $What opened, and returns it.
function Wait-Dialog([string]$Text, [string]$What) {
    Wait-For { @($api::DialogsOf($thread)).Count -gt 0 } { "$What did not open a message box." }
    $dialogs = @($api::DialogsOf($thread))
    if ($dialogs.Count -ne 1) {
        throw "$What opened $($dialogs.Count) message boxes instead of one."
    }
    $dialog = $dialogs[0]
    $owner = $api::GetWindow($dialog, $GW_OWNER)
    if ($owner -ne $window) {
        throw "The owner of the message box is the window $owner, instead of the one of $exe, $window."
    }
    $said = $api::MessageOf($dialog)
    if ($said -cne $Text) {
        throw "$What opened a message box that says '$said', instead of '$Text'."
    }
    $dialog
}

# Chooses the button $Button of the message box $Dialog, and waits until it
# closes.
function Close-Dialog([IntPtr]$Dialog, [int]$Button) {
    if (-not $api::PostMessageW($Dialog, $WM_COMMAND, [UIntPtr]::new([uint32]$Button), [IntPtr]::Zero)) {
        throw "PostMessageW failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
    }
    Wait-For { -not $api::IsWindow($Dialog) } { "The message box did not close within $TimeoutSeconds s." }
}

function Assert-NoDialog([string]$What) {
    $dialogs = @($api::DialogsOf($thread))
    if ($dialogs.Count -gt 0) {
        throw "$What opened a message box that says '$($api::MessageOf($dialogs[0]))'."
    }
}

# Checks a shell, as the description says, in a meiga.exe whose default
# profile is that shell.
function Test-Shell {
    $kind = $shell.Kind
    $name = $shell.Name
    $here = if ($kind -eq 'bash') { $linuxFolder } else { $folder }
    # The first line in each shell: in a PowerShell, PSReadLine saves no
    # line from then on, and keeps this one out of the history file, as it
    # does with a string with a secret on the right of an assignment (but
    # not with one in the arguments of a method); in bash, without HISTFILE,
    # with a prompt that gives no title, as the one of Ubuntu does, and
    # without the title that it gave, and with the shell integration, as the
    # line of its installer loads it.
    $first = switch ($kind) {
        'PowerShell' { "`$null = 'secret'; Set-PSReadLineOption -HistorySaveStyle SaveNothing; " }
        'bash' { " unset HISTFILE; PS1='\$ '; printf '\033]0;\007'; . `"`$MEIGA_BASH`"; " }
        default { '' }
    }
    $idleHere = if ($kind -eq 'bash') { "$linuxWork/idle" } else { Join-Path $work 'idle' }
    # The file of answer $Number, as a path of Windows and of the shell.
    function Get-AnswerFile([int]$Number) {
        $file = "secret-$($shell.Run)-$Number.txt"
        $inShell = if ($kind -eq 'bash') { "$linuxWork/$file" } else { Join-Path $work $file }
        [pscustomobject]@{ Windows = Join-Path $work $file; Shell = $inShell }
    }

    $appdata = Join-Path $work "appdata-$($shell.Run)"
    $null = New-Item -ItemType Directory -Force -Path (Join-Path $appdata 'meiga')
    $config = '# Written by tools/check-state.ps1.', "default_profile = `"$($shell.Profile)`""
    [IO.File]::WriteAllText((Join-Path $appdata 'meiga\config.toml'), ($config -join "`n") + "`n", [Text.UTF8Encoding]::new($false))
    try {
        Start-Meiga $appdata

        # 1. The home folder, where the shell starts, as ~, and the folder of
        # the check, where it goes, with its name, as the title of the window.
        $one = Wait-NewShell @() 'The first tab'
        if ($first) { Send-Line $first.TrimEnd(' ', ';') }
        Wait-Title { param($title) Test-FolderTitle '~' $title } 'The shell of the first tab started in the home folder'
        $file = Get-AnswerFile 1
        Send-Line (Get-Line $kind 'cd' $file.Shell $here)
        Wait-Answer $file.Windows $here 'the check typed a cd in the first tab'
        Wait-Title { param($title) Test-FolderTitle $folderName $title } "The shell of the first tab went to $here"
        Write-Host "OK: the first tab of $name starts in the home folder, which the window shows as ~, and when its shell goes to $here, the window shows '$($api::TitleOf($window))' as its title."

        # 2. A copy, in that folder.
        Send-Chord 'Ctrl+Shift+D'
        $two = Wait-NewShell @($one.ProcessId) 'Ctrl+Shift+D'
        if ($kind -eq 'bash') {
            $expected = "`"$(Join-Path ([Environment]::SystemDirectory) 'wsl.exe')`" --cd `"$linuxFolder`" -d $distribution"
            if ($two.CommandLine -cne $expected) {
                throw "The copy of the tab of $name runs '$($two.CommandLine)', instead of '$expected'."
            }
        }
        elseif ($two.CommandLine -cne $one.CommandLine) {
            throw "The copy of the tab of $name runs '$($two.CommandLine)', instead of '$($one.CommandLine)', the command line of the first tab."
        }
        $file = Get-AnswerFile 2
        Send-Line ($first + (Get-Line $kind 'where' $file.Shell $here))
        Wait-Answer $file.Windows $here 'Ctrl+Shift+D opened a copy of the first tab'
        Wait-Title { param($title) Test-FolderTitle $folderName $title } 'Ctrl+Shift+D opened a copy of the first tab'
        Write-Host "OK: Ctrl+Shift+D opens a copy of the tab of $name, which runs $($two.CommandLine), and starts in $here."

        # 3. Its program ends with exit code 3, and starts again in the folder.
        # Enter starts it again only once meiga knows that it ended: then it
        # closes its session, and its console ends.
        $consoles = @(Get-Consoles).Count
        Send-Line (Get-Line $kind 'exit' '' '')
        Wait-Gone $two.ProcessId 'The check typed exit 3 in the copy'
        Wait-For { @(Get-Consoles).Count -lt $consoles } {
            "The program of the copy of the tab of $name ended, but its console was still running $TimeoutSeconds s later."
        }
        Send-Chord 'Enter'
        $three = Wait-NewShell @($one.ProcessId) 'Enter, once the program of the copy had ended,'
        $line = if ($kind -eq 'bash') { $expected } else { $one.CommandLine }
        if ($three.CommandLine -cne $line) {
            throw "Enter starts again '$($three.CommandLine)' in the copy of the tab of $name, instead of '$line'."
        }
        $file = Get-AnswerFile 3
        Send-Line ($first + (Get-Line $kind 'where' $file.Shell $here))
        Wait-Answer $file.Windows $here 'Enter started again the program of the copy'
        Wait-Title { param($title) Test-FolderTitle $folderName $title } 'Enter started again the program of the copy'
        Write-Host "OK: when the program of the copy ends with exit code 3, Enter starts it again in $here, with '$($api::TitleOf($window))' as the title of the window."

        # 4. Ctrl+Shift+W, while a command runs: Cancel keeps the tab, OK closes it.
        Send-Line (Get-Line $kind 'sleep' '' '')
        Wait-Title { param($title) Test-Sleeping $kind $title } 'The check typed a command that gives a title in the copy'
        $question = 'A command is running in this tab. Close it?'
        Send-Chord 'Ctrl+Shift+W'
        $dialog = Wait-Dialog $question 'Ctrl+Shift+W, while a command ran in the tab,'
        Close-Dialog $dialog $IDCANCEL
        # The tab stays: the window takes its events again, and a frame shows
        # it, after the box.
        Start-Sleep -Milliseconds 500
        if (-not (Test-Running $three.ProcessId)) {
            throw "Cancel, in the message box of Ctrl+Shift+W, closed the tab of $name."
        }
        Send-Chord 'Ctrl+Shift+W'
        $dialog = Wait-Dialog $question 'Ctrl+Shift+W, again,'
        Close-Dialog $dialog $IDOK
        Wait-Gone $three.ProcessId 'OK, in the message box of Ctrl+Shift+W, closed the tab'
        Wait-Title { param($title) Test-FolderTitle $folderName $title } 'The copy closed, and the window shows the first tab'
        Assert-NoDialog 'Closing the copy'
        Write-Host "OK: while a command runs in a tab of $name, Ctrl+Shift+W asks first, '$question': Cancel keeps the tab, and OK closes it."

        # 5. Ctrl+Shift+W, at the prompt, after a command: it closes at once.
        # The command goes to another folder, whose name shows once meiga has
        # read the prompt after it, with the end of the command.
        Send-Chord 'Ctrl+Shift+D'
        $four = Wait-NewShell @($one.ProcessId) 'Ctrl+Shift+D, again,'
        $file = Get-AnswerFile 4
        Send-Line ($first + (Get-Line $kind 'cd' $file.Shell $idleHere))
        Wait-Answer $file.Windows $idleHere 'the check typed a cd in another copy'
        Wait-Title { param($title) Test-FolderTitle 'idle' $title } "The shell of another copy went to $idleHere"
        Send-Chord 'Ctrl+Shift+W'
        Wait-For { -not (Test-Running $four.ProcessId) -or @($api::DialogsOf($thread)).Count -gt 0 } {
            "Ctrl+Shift+W, in a copy at its prompt, did not close it within $TimeoutSeconds s."
        }
        Assert-NoDialog 'Ctrl+Shift+W, in a copy at its prompt,'
        Write-Host "OK: Ctrl+Shift+W closes, without asking, a copy of the tab of $name at its prompt, after a command."

        # 6. The window, while a command runs in a hidden tab.
        Send-Line (Get-Line $kind 'sleep' '' '')
        Wait-Title { param($title) Test-Sleeping $kind $title } 'The check typed a command that gives a title in the first tab'
        Send-Chord 'Ctrl+Shift+D'
        $five = Wait-NewShell @($one.ProcessId) 'Ctrl+Shift+D, while a command ran,'
        $file = Get-AnswerFile 5
        Send-Line ($first + (Get-Line $kind 'cd' $file.Shell $idleHere))
        Wait-Answer $file.Windows $idleHere 'the check typed a cd in the copy of a tab that ran a command'
        Wait-Title { param($title) Test-FolderTitle 'idle' $title } "The shell of the copy of a tab that ran a command went to $idleHere"
        $question = 'A command is running in one of the tabs. Close them?'
        # As the button of the window, Alt+F4 or the taskbar.
        if (-not $api::PostMessageW($window, $WM_CLOSE, [UIntPtr]::Zero, [IntPtr]::Zero)) {
            throw "PostMessageW failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
        }
        $dialog = Wait-Dialog $question 'Closing the window, while a command ran in a hidden tab,'
        Close-Dialog $dialog $IDCANCEL
        Start-Sleep -Milliseconds 500
        if ($process.HasExited -or -not (Test-Running $one.ProcessId) -or -not (Test-Running $five.ProcessId)) {
            throw "Cancel, in the message box of the window, closed the window or one of its tabs."
        }
        if (-not $api::PostMessageW($window, $WM_CLOSE, [UIntPtr]::Zero, [IntPtr]::Zero)) {
            throw "PostMessageW failed: error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())."
        }
        $dialog = Wait-Dialog $question 'Closing the window, again,'
        Split-Input
        Close-Dialog $dialog $IDOK
        if (-not $process.WaitForExit($TimeoutSeconds * 1000)) {
            throw "$exe was still running $TimeoutSeconds s after OK, in the message box of its window."
        }
        if ($process.ExitCode -ne 0) {
            throw "$exe ended with exit code $($process.ExitCode) instead of 0."
        }
        Write-Host "OK: while a command runs in a hidden tab of $name, closing the window asks first, '$question': Cancel keeps it, with its tabs, and OK closes it; $exe ends with exit code 0."
        $process.Dispose()

        # 7. The last tab closes the window without asking again: when
        # Ctrl+Shift+W closes it while a command runs, after OK; and when its
        # program ends, also after a command started, as exit does. Before
        # the command, the shell starts as in step 1, and goes to idle: once
        # the window shows its name, the shell has read its lines.
        Start-Meiga $appdata
        $one = Wait-NewShell @() 'The first tab, in another start,'
        if ($first) { Send-Line $first.TrimEnd(' ', ';') }
        Wait-Title { param($title) Test-FolderTitle '~' $title } 'The shell of the only tab of another start started in the home folder'
        $file = Get-AnswerFile 6
        Send-Line (Get-Line $kind 'cd' $file.Shell $idleHere)
        Wait-Answer $file.Windows $idleHere 'the check typed a cd in the only tab of another start'
        Wait-Title { param($title) Test-FolderTitle 'idle' $title } "The shell of the only tab of another start went to $idleHere"
        Send-Line (Get-Line $kind 'sleep' '' '')
        Wait-Title { param($title) Test-Sleeping $kind $title } 'The check typed a command that gives a title in the last tab'
        $question = 'A command is running in this tab. Close it?'
        Send-Chord 'Ctrl+Shift+W'
        $dialog = Wait-Dialog $question 'Ctrl+Shift+W, while a command ran in the last tab,'
        Split-Input
        Close-Dialog $dialog $IDOK
        Wait-For { $process.HasExited -or @($api::DialogsOf($thread)).Count -gt 0 } {
            "OK, in the message box of Ctrl+Shift+W, did not close the last tab of $name and the window within $TimeoutSeconds s."
        }
        Assert-NoDialog "Closing the last tab of $name, after OK,"
        if ($process.ExitCode -ne 0) {
            throw "$exe ended with exit code $($process.ExitCode) instead of 0."
        }
        $process.Dispose()
        Start-Meiga $appdata
        $one = Wait-NewShell @() 'The first tab, in a third start,'
        Send-Line ($first + 'exit 0')
        Wait-For { $process.HasExited -or @($api::DialogsOf($thread)).Count -gt 0 } {
            "The program of the last tab of $name ended with exit code 0, but $exe was still running $TimeoutSeconds s later."
        }
        Assert-NoDialog "The end of the program of the last tab of $name"
        if ($process.ExitCode -ne 0) {
            throw "$exe ended with exit code $($process.ExitCode) instead of 0."
        }
        Write-Host "OK: the last tab of $name closes the window without asking again: when Ctrl+Shift+W closes it while a command runs, after OK, and when its program ends with exit code 0, after exit; $exe ends with exit code 0 both times."
    }
    finally {
        Stop-Meiga
    }
}

# Starts meiga.exe with $AppData as its APPDATA, whose config.toml makes the
# shell the default profile, and the LOCALAPPDATA of the check, and waits
# for its window, whose input this thread shares from then on (Join-Input).
function Start-Meiga([string]$AppData) {
    # Without the session that the last start saved, which meiga would
    # restore (ADR 0050).
    Remove-Item -LiteralPath (Join-Path $local 'meiga\session.toml') -ErrorAction SilentlyContinue
    $info = [Diagnostics.ProcessStartInfo]::new($Path)
    $info.UseShellExecute = $false
    $info.WorkingDirectory = $work
    $info.Environment['APPDATA'] = $AppData
    $info.Environment['LOCALAPPDATA'] = $local
    $null = $info.Environment.Remove('PROMPT')
    # No history for bash, in its environment too.
    $info.Environment['HISTFILE'] = '/dev/null'
    $info.Environment['WSLENV'] = 'HISTFILE/u'
    $script:started = Get-Date
    $script:process = [Diagnostics.Process]::Start($info)
    $idle = try { $process.WaitForInputIdle($TimeoutSeconds * 1000) } catch { $false }
    if (-not $idle) {
        if ($process.HasExited) {
            throw "$exe ended with exit code $($process.ExitCode) before it opened its window."
        }
        throw "$exe did not open its window within $TimeoutSeconds s."
    }
    $process.Refresh()
    $script:window = $process.MainWindowHandle
    $owner = 0
    $script:thread = $api::GetWindowThreadProcessId($window, [ref]$owner)
    $script:layout = $api::GetKeyboardLayout($thread)
    Join-Input
}

# Stops sharing the input with meiga.exe, and ends it, with what it left, if
# it is still running.
function Stop-Meiga {
    Split-Input
    if ($process) {
        try {
            if (-not $process.HasExited) { $process.Kill($true) }
        }
        catch [InvalidOperationException] {
            # Disposed already: it had ended.
        }
        $process.Dispose()
    }
}

$passed = $false
$process = $null
$started = $null
$window = [IntPtr]::Zero
$thread = 0
$layout = [IntPtr]::Zero
$attached = $false
$shell = $null
$linuxWork = $null
$linuxFolder = $null
# With WSL, they change for wsl.exe: they come back at the end.
$savedWslUtf8 = $env:WSL_UTF8
$savedOutputEncoding = [Console]::OutputEncoding
$changedForWsl = $false
try {
    $shells = @(
        [pscustomobject]@{ Run = '7'; Name = 'PowerShell 7'; Profile = 'PowerShell'; Program = 'pwsh.exe'; Kind = 'PowerShell' }
        [pscustomobject]@{ Run = '5'; Name = 'Windows PowerShell'; Profile = 'Windows PowerShell'; Program = 'powershell.exe'; Kind = 'PowerShell' }
        [pscustomobject]@{ Run = 'cmd'; Name = 'cmd'; Profile = 'Command Prompt'; Program = 'cmd.exe'; Kind = 'cmd' }
    )
    $loginShell = $null
    if ($distribution) {
        # wsl.exe and Linux write UTF-8.
        $env:WSL_UTF8 = '1'
        [Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
        $changedForWsl = $true
        $loginShell = "$(& wsl.exe -d $distribution -e sh -c 'getent passwd $(id -un) | cut -d: -f7' 2>$null)".Trim()
        $bashVersion = "$(& wsl.exe -d $distribution -e bash -c 'echo $((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1]))' 2>$null)".Trim()
        if ($loginShell -notlike '*/bash' -or $bashVersion -notmatch '^\d+$' -or [int]$bashVersion -lt 501) {
            Write-Host "The login shell of $distribution is not bash 5.1 or newer ($loginShell, $bashVersion): the check leaves it out."
            $distribution = $null
        }
    }
    if ($distribution) {
        $linuxWork = "$(& wsl.exe -d $distribution -e wslpath -a $work)".Trim()
        $linuxFolder = "$linuxWork/$folderName"
        $bashHistory = { & wsl.exe -d $distribution -e sh -c 'sha256sum "$HOME/.bash_history" 2>/dev/null || echo none' }
        $bashHistoryBefore = & $bashHistory
        $shells += [pscustomobject]@{ Run = 'wsl'; Name = $distribution; Profile = $distribution; Program = 'wsl.exe'; Kind = 'bash' }
    }
    elseif ($null -eq $loginShell) {
        Write-Host 'Without a distribution of WSL, the check leaves out bash.'
    }

    foreach ($shell in $shells) {
        Test-Shell
    }

    if ($distribution) {
        $bashHistoryAfter = & $bashHistory
        if ("$bashHistoryAfter" -cne "$bashHistoryBefore") {
            throw "The history of bash in $distribution changed: $bashHistoryBefore before the check, $bashHistoryAfter after it."
        }
        Write-Host "OK: the history of bash in $distribution did not change."
    }
    $historyAfter = Get-HistoryState
    if ($historyAfter -ne $historyBefore) {
        throw "The history file of PSReadLine of the user changed: $historyBefore before the check, $historyAfter after it."
    }
    Write-Host 'OK: the history file of PSReadLine of the user did not change.'
    $passed = $true
}
finally {
    if ($changedForWsl) {
        $env:WSL_UTF8 = $savedWslUtf8
        [Console]::OutputEncoding = $savedOutputEncoding
    }
    if ($passed) {
        Remove-Item -LiteralPath $work -Recurse -Force -ErrorAction SilentlyContinue
    }
    else {
        Write-Host "The files of the check are in $work"
    }
}
