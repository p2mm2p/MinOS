//! 编译平台二进制，复制到 build/

#![allow(dead_code)]

use crate::utils;

pub(crate) fn system() -> std::io::Result<()> {
    // TODO: 编译平台二进制 & 复制到 build/

    // 复制其余文件到 build/
    //
    // 1. tg5040:
    //   - plateforms/tg5040/install/boot.sh    ->    .tmp_update/tg5040.sh
    //   - plateforms/tg5040/install/update.sh  ->    .system/tg5040/bin/install.sh
    utils::copy_dir_all("plateforms/tg5040/install", "build/.tmp_update/tg5040")?;
    std::fs::rename(
        "build/.tmp_update/tg5040/boot.sh",
        "buld/.tmp_update/tg5040.sh",
    )?;
    std::fs::rename(
        "build/.tmp_update/tg5040/update.sh",
        "build/SYSTEM/tg5040/bin/install.sh",
    )?;
    utils::copy_dir_all("build/.tmp_update/tg5040", "build/.tmp_update/")?;
    Ok(())
}
