//! 工具类

/// 将 `from` 中的普通文件和子目录递归复制到 `to`。
///
/// 目标目录及其父目录不存在时创建，同名文件会被覆盖。
///
/// # Errors
///
/// 创建目标目录、读取源目录或复制文件失败时返回 I/O 错误。
pub(crate) fn copy_dir_all(from: &Path, to: &Path) -> Result<()> {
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
