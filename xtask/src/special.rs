//! 处理通用启动 build/BOOT/

#![allow(dead_code)]

pub(crate) fn special() -> std::io::Result<()> {
    std::fs::rename("build/BOOT/common", "build/BOOT/.tmp_update")?;
    std::fs::rename("build/BOOT/trimui", "build/BASE/trimui")?;
    Ok(())
}
