use arboard::Clipboard;
use std::fs::OpenOptions;
use std::io::{ErrorKind, Write};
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

pub fn copy_to_clipboard(text: &str) -> anyhow::Result<()> {
    if is_wsl() {
        if copy_via_clip_exe(text).is_ok() {
            return Ok(());
        }
    }

    // 3. 最終フォールバック: arboard
    let mut clip = Clipboard::new()?;
    clip.set_text(text)?;
    Ok(())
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
        child.wait()?;
    }
    Ok(())
}
