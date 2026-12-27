use crate::modern_log::status;
use arboard::Clipboard;
use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use std::fs::OpenOptions;
use std::io::{ErrorKind, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::{env, fs, io};

pub fn is_directory<P: AsRef<Path>>(path: &P) -> bool {
    if let Ok(meta) = fs::metadata(path)
        && meta.is_dir()
    {
        true
    } else {
        false
    }
}

fn touch(path: impl AsRef<Path>) -> io::Result<()> {
    OpenOptions::new().write(true).create(true).open(path)?;

    Ok(())
}

pub fn touch_files_relative(base: PathBuf, files: Vec<PathBuf>, callback: impl Fn(&PathBuf)) {
    for f in files {
        let path = base.join(f);
        if path.has_root()
            && let Some(parent) = &path.parent()
            && !parent.exists()
        {
            fs::create_dir_all(parent).ok();
        }
        touch(&path).expect("failed to touch file");
        callback(&path);
    }
}

const OSC52_MAX_RAW_BYTES: usize = 125 * 1024;

pub fn copy_to_clipboard(text: &str) -> anyhow::Result<()> {
    if supports_osc52() && text.len() <= OSC52_MAX_RAW_BYTES {
        status("Attempting", "copy via osc52");
        if write_osc52(text).is_ok() {
            return Ok(());
        }
    }

    if is_wsl() {
        status("Attempting", "copy via clip.exe");
        if copy_via_clip_exe(text).is_ok() {
            return Ok(());
        }
    }
    status("Attempting", "copy via arboard");

    // 3. 最終フォールバック: arboard
    let mut clip = Clipboard::new()?;
    clip.set_text(text)?;
    Ok(())
}

/// OSC 52 対応端末かどうかを環境変数と TTY から判定
fn supports_osc52() -> bool {
    if !std::io::stdout().is_terminal() {
        return false;
    }

    if env::var_os("NO_OSC52").is_some() {
        return false;
    }
    if env::var_os("FORCE_OSC52").is_some() {
        return true;
    }
    if env::var_os("WT_SESSION").is_some() {
        return true;
    }

    if env::var_os("KITTY_WINDOW_ID").is_some()
        || env::var_os("WEZTERM_PANE").is_some()
        || env::var_os("ALACRITTY_SOCKET").is_some()
        || env::var_os("KONSOLE_VERSION").is_some()
    {
        return true;
    }

    if let Ok(prog) = env::var("TERM_PROGRAM") {
        let p = prog.to_ascii_lowercase();
        if matches!(
            p.as_str(),
            "wezterm" | "iterm.app" | "vscode" | "ghostty" | "alacritty" | "mintty" | "rio"
        ) {
            return true;
        }
    }

    false
}

/// OSC 52 シーケンスを出力（tmux / screen 配下ではパススルーでラップ）
fn write_osc52(text: &str) -> std::io::Result<()> {
    let encoded = STANDARD.encode(text.as_bytes());
    let mut stdout = std::io::stdout().lock();

    if env::var_os("TMUX").is_some() {
        write!(stdout, "\x1bPtmux;\x1b\x1b]52;c;{encoded}\x07\x1b\\")?;
    } else if env::var_os("STY").is_some() {
        // GNU screen パススルー
        write!(stdout, "\x1bP\x1b]52;c;{encoded}\x07\x1b\\")?;
    } else {
        write!(stdout, "\x1b]52;c;{encoded}\x07")?;
    }
    stdout.flush()
}

fn is_wsl() -> bool {
    env::var_os("WSL_DISTRO_NAME").is_some() || env::var_os("WSL_INTEROP").is_some()
}

fn copy_via_clip_exe(text: &str) -> std::io::Result<()> {
    let mut child = match Command::new("clip.exe")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) if e.kind() == ErrorKind::NotFound => {
            Command::new("/mnt/c/Windows/System32/clip.exe")
                .stdin(Stdio::piped())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()?
        }
        Err(e) => return Err(e),
    };

    if let Some(mut stdin) = child.stdin.take() {
        let mut buf = Vec::with_capacity(2 + text.len() * 2);
        buf.extend_from_slice(&[0xFF, 0xFE]); // UTF-16LE BOM
        for u in text.encode_utf16() {
            buf.extend_from_slice(&u.to_le_bytes());
        }
        stdin.write_all(&buf)?;
    }

    child.wait()?;
    Ok(())
}
