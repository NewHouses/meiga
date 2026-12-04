//! The paths of Windows that the explorer goes through (ADR 0037): where the
//! root of each one ends, its folder, and the path of an entry of a folder.
//!
//! A path of the explorer is absolute, with `\` between its parts, and ends
//! with one only if it is a root: a drive, as `C:\`; a share of the
//! network, as `\\server\share\`, which is also how the folders of WSL are
//! reached, as `\\wsl.localhost\Ubuntu\`; or the same with `\\?\` or `\\.\`
//! before them, as `\\?\C:\` or `\\?\UNC\server\share\`. Upper and lower
//! case stay as they come: whether they make a difference is up to each
//! folder.
//!
//! Above the roots there is [`THIS_PC`], which lists the drives, as This PC
//! in the Explorer, and the distributions of WSL (ADR 0042): its entries are
//! their roots, as `C:\` and `\\wsl.localhost\Ubuntu\`.

/// The folder above the roots, which lists the drives and the distributions
/// of WSL: an empty path, which no other folder of the explorer is.
pub const THIS_PC: &str = "";

/// The name of the entry of [`THIS_PC`] for `root`, the root of a path of
/// the explorer: of a drive, its root, whose letter This PC has in upper
/// case, as `C:\`; and of a distribution of WSL, also through `\\wsl$`, its
/// root as This PC lists it, `\\wsl.localhost\Ubuntu\`. Another one, as a
/// share of the network, which This PC does not list, in upper case too.
pub fn this_pc_name(root: &str) -> String {
    match crate::wsl::distribution(root) {
        Some(name) => crate::wsl::root(name),
        None => root.to_ascii_uppercase(),
    }
}

/// The length of the root of `path`: 0 if it has none, as a relative path.
/// A root that is cut short, as `\\server` without its share, is the whole
/// path.
pub fn root_len(path: &str) -> usize {
    if let Some(rest) = path
        .strip_prefix(r"\\?\")
        .or_else(|| path.strip_prefix(r"\\.\"))
    {
        // `get` gives nothing if the fourth byte is in the middle of a
        // character.
        if rest
            .get(..4)
            .is_some_and(|unc| unc.eq_ignore_ascii_case(r"UNC\"))
        {
            return 8 + share_len(&rest[4..]);
        }
        // A drive, as `\\?\C:\`, or a volume, as `\\?\Volume{…}\`.
        return 4 + part_len(rest);
    }
    if let Some(rest) = path.strip_prefix(r"\\") {
        return 2 + share_len(rest);
    }
    let bytes = path.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return if bytes.get(2) == Some(&b'\\') { 3 } else { 2 };
    }
    // The root of the drive of the process.
    usize::from(path.starts_with('\\'))
}

/// Whether `path` is a root and nothing else, as `C:\` or `\\server\share\`.
pub fn is_root(path: &str) -> bool {
    let root = root_len(path);
    root > 0 && root == path.len()
}

/// The length of the first part of `path`, with the `\` after it, if any.
fn part_len(path: &str) -> usize {
    path.find('\\').map_or(path.len(), |at| at + 1)
}

/// The length of the server and the share at the start of `path`, as
/// `server\share\`, with the `\` after the share, if any.
fn share_len(path: &str) -> usize {
    let server = part_len(path);
    server + part_len(&path[server..])
}

/// `path` as the explorer keeps it: with `\` between its parts, which `/`
/// also separates, without empty parts, nor `.`, nor `..`, which takes the
/// part before it away; and with a `\` at the end only if it is a root,
/// which always has one: a drive alone, as `C:`, is its root, `C:\`, also
/// before a name, as `C:a`, which Windows would take from the current
/// folder of the drive. A relative path, which the explorer does not go
/// to, stays as it is, with `\` for `/`: without its root, `.\C:` would
/// become a drive.
pub fn normalize(path: &str) -> String {
    let path = path.replace('/', "\\");
    let root = root_len(&path);
    if root == 0 {
        return path;
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in path[root..].split('\\') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            _ => parts.push(part),
        }
    }
    let mut normal = String::with_capacity(path.len() + 1);
    normal.push_str(&path[..root]);
    if !normal.ends_with('\\') {
        normal.push('\\');
    }
    for (index, part) in parts.iter().enumerate() {
        if index > 0 {
            normal.push('\\');
        }
        normal.push_str(part);
    }
    normal
}

/// The folder of `path`, a path of the explorer ([`normalize`]), and the
/// name of `path` in it; `None` for a root, or a relative path, which have
/// none.
pub fn parent(path: &str) -> Option<(&str, &str)> {
    let root = root_len(path);
    if root == 0 || path.len() <= root {
        return None;
    }
    let rest = &path[root..];
    Some(match rest.rfind('\\') {
        Some(at) => (&path[..root + at], &rest[at + 1..]),
        None => (&path[..root], rest),
    })
}

/// The path of the entry `name` of `folder`, a path of the explorer: in
/// [`THIS_PC`], the name, which is the root of a drive.
pub fn join(folder: &str, name: &str) -> String {
    if folder == THIS_PC {
        return name.to_owned();
    }
    let mut path = String::with_capacity(folder.len() + 1 + name.len());
    path.push_str(folder);
    if !path.ends_with('\\') {
        path.push('\\');
    }
    path.push_str(name);
    path
}
