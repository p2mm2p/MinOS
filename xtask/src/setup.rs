//! 准备构建目录和发布目录。

#![allow(dead_code)]

use std::fs;
use std::io::Result;
use std::path::Path;

/// 在编译前重建 `build/`，并准备 `releases/`。
///
/// 1. 删除旧的 `build/`，避免旧文件混入新产物
/// 2. 将 `skeleton/` 复制到 `build/`，作为本次构建的基础
/// 3. 删除 `build/` 中的 `.keep` 文件，避免占位文件进入产物
/// 4. 确保 `releases/` 存在
///
/// # Errors
///
/// 删除 `build/`、复制 `skeleton/`、删除 `.keep` 文件或创建 `releases/` 失败时返回 I/O 错误。
pub(crate) fn setup() -> Result<()> {
    let build_dir = Path::new("build");

    if build_dir.is_dir() {
        fs::remove_dir_all(build_dir)?;
    }

    let skeleton_dir = Path::new("skeleton");
    copy_dir_all(skeleton_dir, build_dir)?;

    remove_keep_files(build_dir)?;

    fs::create_dir_all(Path::new("releases"))?;

    Ok(())
}

/// 将 `from` 中的普通文件和子目录递归复制到 `to`。
///
/// 目标目录及其父目录不存在时创建，同名文件会被覆盖。
///
/// # Errors
///
/// 创建目标目录、读取源目录或复制文件失败时返回 I/O 错误。
fn copy_dir_all(from: &Path, to: &Path) -> Result<()> {
    fs::create_dir_all(to)?;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let src = entry.path();
        let file_type = entry.file_type()?;

        let dest = to.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_all(&src, &dest)?;
        } else if file_type.is_file() {
            fs::copy(src, &dest)?;
        }
    }
    Ok(())
}

/// 递归删除 `dir` 中的 `.keep` 文件。
///
/// `.keep` 用于在版本控制中保留空目录，不应进入构建产物。
///
/// # Errors
///
/// 读取目录或删除文件失败时返回 I/O 错误。
fn remove_keep_files(dir: &Path) -> Result<()> {
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry.file_type()?;

        if file_type.is_dir() {
            remove_keep_files(&path)?;
        } else if file_type.is_file() && entry.file_name() == std::ffi::OsStr::new(".keep") {
            fs::remove_file(&path)?;
        }
    }
    Ok(())
}
