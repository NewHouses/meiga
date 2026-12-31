# The shell integration of meiga for bash in WSL (ADR 0035). meiga writes
# this file to %LOCALAPPDATA%\meiga, and gives the programs of its tabs its
# path in MEIGA_BASH, which WSL translates to a path of Linux. This line at
# the end of ~/.bashrc loads it in the tabs of meiga, and does nothing
# elsewhere, nor when the configuration of meiga turns the shell integration
# off:
#
#   if [ -r "${MEIGA_BASH-}" ]; then . "$MEIGA_BASH"; fi # meiga
#
# Run instead, as `bash "$MEIGA_BASH"`, it shows that line, and adds it if
# the user accepts.
#
# Loaded, it tells the terminal what the shell does, at each prompt:
#
#   ESC [ = 0 u                      the keys go as bash reads them, if a
#                                    program left the kitty keyboard protocol on
#                                    (ADR 0065)
#   ESC ] 133 ; D ; <code> ESC \     the last command ended, with this exit code
#   ESC ] 7 ; file://<host><path> ESC \  the folder, percent-encoded, without
#                                    the links of Linux in it (ADR 0042)
#   ESC ] 133 ; A BEL                the prompt starts
#   ESC ] 133 ; B ; meiga=bash BEL   the prompt ends, and the command is typed:
#                                    bash reads it, as the explorer of meiga
#                                    writes to it (ADR 0041); in WSL, with
#                                    ;wsl=<distribution>;mnt=<folder> after
#                                    it, percent-encoded: the distribution,
#                                    and where it mounts the drives of
#                                    Windows, if it mounts them (ADR 0042)
#   ESC ] 133 ; C BEL                the command runs, and its output starts
#   ESC ] 133 ; D ESC \              bash ended, also with Ctrl+D
#
# It needs bash 5.1, whose PROMPT_COMMAND can be an array: bash gives each of
# its elements the real $?, PIPESTATUS and $_, so the one of meiga goes last,
# after the ones of the user and of the themes, and wraps PS1 even if they
# rewrite it at each prompt. It starts no process at a prompt, but one in a
# folder below a link of Linux, for its folder without the link. In Git
# Bash, which gives folders of its own, it does nothing yet.

# Only bash reads the rest. Loaded by another shell, it does nothing; run by
# one, as sh, it says to run it with bash. But zsh, which has the name of the
# file in $0 also when it loads it, does nothing either way.
if [ -z "${BASH_VERSION-}" ]; then
    if [ -z "${ZSH_VERSION-}" ]; then
        case $0 in
        *meiga.bash)
            # shellcheck disable=SC2016 # The variable, as the user types it.
            echo 'Run it with bash: bash "$MEIGA_BASH"' >&2
            exit 1
            ;;
        esac
    fi
    # shellcheck disable=SC2317 # Run under another name, return can fail.
    return 0 2>/dev/null || exit 0
fi

# Run, not loaded: the installer.
if [[ ${BASH_SOURCE[0]} == "$0" ]]; then
    # shellcheck disable=SC2016 # The line expands it when bash reads ~/.bashrc.
    line='if [ -r "${MEIGA_BASH-}" ]; then . "$MEIGA_BASH"; fi # meiga'
    bashrc=~/.bashrc
    if [[ $OSTYPE == msys* || $OSTYPE == cygwin* ]]; then
        echo 'meiga does not integrate Git Bash yet: nothing changed.'
        exit 1
    fi
    if [[ -f $bashrc ]] && grep -qxF -- "$line" "$bashrc"; then
        echo 'Your ~/.bashrc already loads the shell integration of meiga.'
        exit 0
    fi
    echo 'With this line at the end of ~/.bashrc, bash tells meiga its folder, and'
    echo 'where its prompt and its commands are. Outside meiga, it does nothing.'
    echo
    echo "  $line"
    echo
    if ((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] < 501)); then
        echo "This bash is $BASH_VERSION: the line does nothing until bash 5.1."
        echo
    fi
    # A login shell, as the one of a tab of WSL, reads only the first of
    # ~/.bash_profile, ~/.bash_login and ~/.profile; the ~/.profile of Ubuntu
    # reads ~/.bashrc. Any mention of bashrc counts, also in a comment.
    for login in .bash_profile .bash_login; do
        if [[ -f ~/$login ]]; then
            if ! grep -q bashrc ~/"$login"; then
                echo "The tabs of WSL start with ~/$login, which does not read ~/.bashrc:"
                echo 'the line does nothing there until it does.'
                echo
            fi
            break
        fi
    done
    printf 'Add it? [y/N] '
    read -r answer || answer=
    if [[ $answer != [yY]* ]]; then
        echo 'Nothing changed.'
        exit 1
    fi
    # On a line of its own, also after a last line without its end.
    if [[ -s $bashrc && -n $(tail -c 1 -- "$bashrc") ]]; then
        echo >>"$bashrc" || exit 1
    fi
    echo "$line" >>"$bashrc" || exit 1
    echo 'Added: the new tabs of meiga load it. To undo it, delete that line.'
    exit 0
fi

# Loaded: only in an interactive bash 5.1 or newer, of Linux, and once.
if [[ $- != *i* || -n ${__meiga_loaded-} || $OSTYPE == msys* || $OSTYPE == cygwin* ]] ||
    ((BASH_VERSINFO[0] * 100 + BASH_VERSINFO[1] < 501)); then
    return 0
fi
__meiga_loaded=1
# The number of the command that bash would run next, at the last prompt: it
# only goes up when bash runs a command, right after it shows PS0.
__meiga_number=
# PS1 as meiga left it.
__meiga_wrapped=

# Percent-encodes $1, byte by byte, into __meiga_url: all but the letters
# and the digits of ASCII and / . _ ~ -, which a path of a URL can have as
# they are.
__meiga_encode() {
    local LC_ALL=C text=$1 safe encoded=
    while [[ -n $text ]]; do
        safe=${text%%[!a-zA-Z0-9/._~-]*}
        encoded+=$safe
        text=${text:${#safe}}
        if [[ -n $text ]]; then
            # The value of its first byte. musl gives the ones from 0x80 in
            # its C locale as 0xDF80 to 0xDFFF.
            printf -v safe %d "'$text"
            printf -v safe %%%02X "$((safe & 255))"
            encoded+=$safe
            text=${text:1}
        fi
    done
    __meiga_url=$encoded
}

__meiga_encode "$HOSTNAME"
__meiga_host=$__meiga_url

# The letters of the drives, as WSL names the folders where it mounts them,
# and as meiga takes them: to go between brackets in a pattern, one by one,
# without ranges, which bash could read with other letters, as the
# collation of the locale orders them, without globasciiranges.
__meiga_letters=abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ

# Where WSL mounts the drives of Windows, as /mnt/, the root of [automount]
# in /etc/wsl.conf, into __meiga_drives: the folder of the first mount of
# DrvFs in the mounts of the file $1, as /proc/self/mounts, that is in a
# folder named as its letter, as WSL mounts them: `C:\134 /mnt/c 9p
# rw,...,aname=drvfs;...` in WSL 2, or `C: /mnt/c drvfs ...` in WSL 1. Empty if
# there is none, as when wsl.conf turns automount off. It starts no
# process, and splits the lines as the mounts do, also if the user changed
# IFS.
__meiga_find_drives() {
    local device folder type options rest letter IFS=$' \t\n'
    __meiga_drives=
    if [[ ! -r $1 ]]; then
        return 0
    fi
    while read -r device folder type options rest; do
        if [[ $device != [$__meiga_letters]:* ]] ||
            [[ $type != drvfs && ($type != 9p || $options != *aname=drvfs*) ]]; then
            continue
        fi
        # The mounts write a space, a tab, a new line and a backslash in
        # octal.
        folder=${folder//\\040/ }
        folder=${folder//\\011/$'\t'}
        folder=${folder//\\012/$'\n'}
        folder=${folder//\\134/\\}
        letter=${device:0:1}
        if [[ ${folder##*/} == "${letter,,}" ]]; then
            __meiga_drives=${folder%/*}/
            return 0
        fi
    done <"$1"
}
__meiga_find_drives /proc/self/mounts

# What the mark B says after its letter: the shell (ADR 0041) and, in WSL,
# its distribution and where it mounts the drives of Windows,
# percent-encoded, with which the explorer of meiga turns the paths of
# Linux into the ones of Windows, and back (ADR 0042).
__meiga_b='133;B;meiga=bash'
if [[ -n ${WSL_DISTRO_NAME-} ]]; then
    __meiga_encode "$WSL_DISTRO_NAME"
    __meiga_b+=";wsl=$__meiga_url"
    if [[ -n $__meiga_drives ]]; then
        __meiga_encode "$__meiga_drives"
        __meiga_b+=";mnt=$__meiga_url"
    fi
fi

# The folder of the shell for OSC 7, into __meiga_folder: $PWD without the
# links of Linux in it, as pwd -P gives it, which Windows cannot follow
# through the share of WSL, as ~/code to /mnt/c/Users/ana/code (ADR 0042).
# It looks at each folder of $PWD, without a process, down to where WSL
# mounts a drive, a letter in the folder of the drives, below which Windows
# follows its own links; and only below a link, it asks pwd -P, in a
# subshell.
__meiga_physical() {
    local rest=${PWD#/} folder=
    __meiga_folder=$PWD
    while [[ -n $rest ]]; do
        folder+=/${rest%%/*}
        if [[ -n $__meiga_drives && $folder == "$__meiga_drives"[$__meiga_letters] ]]; then
            return 0
        fi
        if [[ -L $folder ]]; then
            __meiga_folder=$(builtin pwd -P 2>/dev/null) || __meiga_folder=
            if [[ -z $__meiga_folder ]]; then
                __meiga_folder=$PWD
            fi
            return 0
        fi
        if [[ $rest != */* ]]; then
            return 0
        fi
        rest=${rest#*/}
    done
}

# The last element of PROMPT_COMMAND.
__meiga_prompt() {
    local code=$? number='\#'
    number=${number@P}
    printf '\e[=0u'
    # Only after a command, which made the number go up: not after an empty
    # line, a comment, Ctrl+C or a line with a syntax error.
    if [[ -n $__meiga_number && $number != "$__meiga_number" ]]; then
        # shellcheck disable=SC1003 # \e\\ is ESC \, which ends the sequence.
        printf '\e]133;D;%s\e\\' "$code"
    fi
    __meiga_number=$number
    if [[ -n ${PWD-} ]]; then
        __meiga_physical
        __meiga_encode "$__meiga_folder"
        # shellcheck disable=SC1003
        printf '\e]7;file://%s%s\e\\' "$__meiga_host" "$__meiga_url"
    fi
    # The prompt between A and B, unless it already writes them, again if a
    # theme rewrote it: then its B says no shell, and the explorer of meiga
    # does not write to it. \[ and \] tell readline that they take no room.
    # The marks that go in PS1 and PS0 end with BEL: bash expands these
    # strings after it decodes them, and the backslash of ESC \ would quote
    # what follows. In PS1, without line editing, where \[ and \] give
    # nothing, the start of the prompt of the user: with \W, the $ that bash
    # quoted in the name of a folder, which would run as a command.
    if [[ ${PS1-} != "$__meiga_wrapped" ]]; then
        local start='\[\e]133;A\a\]' end='\[\e]'"$__meiga_b"'\a\]'
        if [[ ${PS1-} == *']133;A'* ]]; then
            start=
        fi
        if [[ ${PS1-} == *']133;B'* ]]; then
            end=
        fi
        PS1=$start${PS1-}$end
        __meiga_wrapped=$PS1
    fi
    # C after PS0, which bash writes before it runs a command, also when a
    # theme set it. Not with \[ and \], which bash would write. With ESC \,
    # the backslash at the end of PS0 would quote the $ of what another tool
    # adds after it, as the hook of bash-preexec.
    if [[ ${PS0-} != *']133;C'* ]]; then
        PS0=${PS0-}'\e]133;C\a'
    fi
}

PROMPT_COMMAND+=(__meiga_prompt)

# D when bash ends, without a code, as a command that ended: the B of its
# last prompt no longer says that bash reads what is typed, also when it
# leaves with Ctrl+D, which runs no command, nor PS0 (ADR 0041). Only once
# it showed a prompt: not a bash that runs a command and ends, as bash -ic,
# whose output may be captured. Then the trap of EXIT that bash already
# had, which still gets the real $?: as the condition of an if, where
# neither errexit nor a trap of ERR acts on the code that it gives back.
__meiga_exit() {
    local code=$?
    if [[ -n $__meiga_number ]]; then
        # shellcheck disable=SC1003 # \e\\ is ESC \, which ends the sequence.
        printf '\e]133;D\e\\'
    fi
    return "$code"
}
__meiga_trap=$(trap -p EXIT)
if [[ -n $__meiga_trap ]]; then
    # As trap -p quotes it: trap -- '<the command>' EXIT.
    __meiga_trap=${__meiga_trap#'trap -- '}
    eval "__meiga_trap=${__meiga_trap%' EXIT'}"
fi
trap 'if __meiga_exit; then eval "$__meiga_trap"; else eval "$__meiga_trap"; fi' EXIT
