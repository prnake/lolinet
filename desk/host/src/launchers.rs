//! 「新建」菜单：主机上装了哪些 coding agent。
//! 登录 shell 的 PATH 要看，用户自己的安装目录也要看（`~/.local/bin`、nvm、bun 这些）。
//! 只问 shell 的话，agent 装在 local 路径、而 rc 没被这次 shell 读到时，菜单会当成没装。
//! 找到的命令用绝对路径启动，这样会话里的 shell 即使 PATH 不全也能跑起来。
//! 结果缓存一分钟。

use std::{
    ffi::OsString,
    fs,
    io::Read,
    path::{Path, PathBuf},
    process::{Command, Stdio},
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

use lolidesk_proto::Launcher;

use crate::terminal::user_shell;

/// (命令, 显示名)。顺序就是菜单顺序。
const KNOWN: &[(&str, &str)] = &[
    ("claude", "Claude Code"),
    ("codex", "Codex"),
    ("gemini", "Gemini CLI"),
    ("opencode", "OpenCode"),
    ("cursor-agent", "Cursor Agent"),
    ("amp", "Amp"),
    ("qwen", "Qwen Code"),
    ("kimi", "Kimi CLI"),
    ("droid", "Droid"),
    ("crush", "Crush"),
    ("pi", "Pi"),
    ("herdr", "herdr"),
];

static CACHE: Mutex<Option<(Instant, Vec<Launcher>)>> = Mutex::new(None);

pub fn list() -> Vec<Launcher> {
    let mut cache = CACHE.lock().unwrap();
    if let Some((at, list)) = cache.as_ref() {
        if at.elapsed() < Duration::from_secs(60) {
            return list.clone();
        }
    }
    let list = detect();
    *cache = Some((Instant::now(), list.clone()));
    list
}

fn detect() -> Vec<Launcher> {
    let mut out = vec![Launcher {
        id: "shell".into(),
        name: "终端".into(),
        command: String::new(),
    }];
    let dirs = search_dirs();
    for (cmd, name) in KNOWN {
        if let Some(path) = find_in(&dirs, cmd) {
            out.push(Launcher {
                id: (*cmd).into(),
                name: (*name).into(),
                command: path.display().to_string(),
            });
        }
    }
    out
}

/// 先放登录 shell 报的 PATH，再补常见的用户目录。同一目录只留一次。
fn search_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Some(path) = shell_path() {
        dirs.extend(std::env::split_paths(&path));
    }
    if let Some(path) = std::env::var_os("PATH") {
        dirs.extend(std::env::split_paths(&path));
    }
    if let Some(home) = dirs::home_dir() {
        dirs.extend(user_bins(&home));
    }
    dirs.push(PathBuf::from("/opt/homebrew/bin"));
    dirs.push(PathBuf::from("/usr/local/bin"));
    let mut seen = Vec::new();
    dirs.retain(|d| {
        if d.as_os_str().is_empty() || seen.iter().any(|s| s == d) {
            false
        } else {
            seen.push(d.clone());
            true
        }
    });
    dirs
}

/// 安装器常把 agent 放在这些目录，而登录 shell 不一定读得到写 PATH 的那份 rc。
fn user_bins(home: &Path) -> Vec<PathBuf> {
    let mut dirs = vec![
        home.join(".local/bin"),
        home.join("bin"),
        home.join(".claude/local"),
        home.join(".bun/bin"),
        home.join(".cargo/bin"),
        home.join(".npm-global/bin"),
        home.join(".volta/bin"),
        home.join(".deno/bin"),
        home.join(".asdf/shims"),
    ];
    dirs.extend(versioned_bins(&home.join(".nvm/versions/node")));
    dirs.extend(fnm_bins(home));
    dirs
}

fn versioned_bins(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    let mut dirs: Vec<PathBuf> = entries.flatten().map(|e| e.path().join("bin")).collect();
    dirs.sort();
    dirs.reverse();
    dirs
}

fn fnm_bins(home: &Path) -> Vec<PathBuf> {
    let root = home.join(".local/share/fnm/node-versions");
    let Ok(entries) = fs::read_dir(root) else {
        return Vec::new();
    };
    entries
        .flatten()
        .map(|e| e.path().join("installation/bin"))
        .collect()
}

fn find_in(dirs: &[PathBuf], cmd: &str) -> Option<PathBuf> {
    dirs.iter().map(|d| d.join(cmd)).find(|p| is_exec(p))
}

fn is_exec(path: &Path) -> bool {
    use std::os::unix::fs::PermissionsExt;
    path.is_file()
        && path
            .metadata()
            .map(|m| m.permissions().mode() & 0o111 != 0)
            .unwrap_or(false)
}

/// 登录 shell 的 PATH。交互是为了读到 nvm 这类只在 rc 里加的目录。失败就当没问到。
fn shell_path() -> Option<OsString> {
    let shell = user_shell();
    let script = if shell.ends_with("fish") {
        "printf 'LOLIDESK_PATH=%s\\n' (string join : $PATH)"
    } else {
        "printf 'LOLIDESK_PATH=%s\\n' \"$PATH\""
    };
    let text = run_with_timeout(&shell, script, Duration::from_secs(8))?;
    text.lines().rev().find_map(|line| {
        line.trim()
            .strip_prefix("LOLIDESK_PATH=")
            .filter(|p| !p.is_empty())
            .map(OsString::from)
    })
}

/// 跑一段脚本，取 stdout。超时或起不来就返回已经读到的内容；一个字都没有才是 None。
fn run_with_timeout(shell: &str, script: &str, timeout: Duration) -> Option<String> {
    let mut child = Command::new(shell)
        .args(["-l", "-i", "-c", script])
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let mut stdout = child.stdout.take()?;
    // rc 往 stdout 打很多字时，管道满了 shell 会卡住。一边等一边读。
    let reader = thread::spawn(move || {
        let mut s = String::new();
        let _ = stdout.read_to_string(&mut s);
        s
    });
    let start = Instant::now();
    let mut timed_out = false;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if start.elapsed() < timeout => thread::sleep(Duration::from_millis(50)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                tracing::warn!("问登录 shell 的 PATH 超时");
                timed_out = true;
                break;
            }
        }
    }
    let text = reader.join().unwrap_or_default();
    if timed_out && text.is_empty() {
        None
    } else {
        Some(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::os::unix::fs::PermissionsExt;

    #[test]
    fn finds_agent_in_local_bin() {
        let root = std::env::temp_dir().join(format!("lolidesk-launch-{}", std::process::id()));
        let bin = root.join(".local/bin");
        fs::create_dir_all(&bin).unwrap();
        let prog = bin.join("claude");
        fs::write(&prog, "#!/bin/sh\n").unwrap();
        fs::set_permissions(&prog, fs::Permissions::from_mode(0o755)).unwrap();
        let found = find_in(&user_bins(&root), "claude").unwrap();
        assert_eq!(found, prog);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ignores_file_that_is_not_executable() {
        let root =
            std::env::temp_dir().join(format!("lolidesk-launch-noexec-{}", std::process::id()));
        let bin = root.join(".local/bin");
        fs::create_dir_all(&bin).unwrap();
        fs::write(bin.join("claude"), "not a program").unwrap();
        assert!(find_in(&user_bins(&root), "claude").is_none());
        let _ = fs::remove_dir_all(&root);
    }
}
