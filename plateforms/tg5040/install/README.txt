Trimui 启动/更新
================

boot.sh 由 skeleton/BOOT/common/updater 调用。


对应关系
========

- skeleton/BOOT/common/updater         ->    .tmp_update/updater
- plateforms/tg5040/install/boot.sh    ->    .tmp_update/tg5040.sh
- plateforms/tg5040/install/update.sh  ->    .system/tg5040/bin/install.sh

分开存放是因为 skeleton/ 目录下的文件非必要不需要维护。


功能
========

1. boot.sh
  - 显示更新/安装状态
  - 将 MinUI.zip 解包至 .system/
  - 执行 .system/tg5040/bin/install.sh（负责真正的安装/迁移工作）
  - 执行 MinUI.pak/launch.sh

2. update.sh
  - 修补过时的启动脚本（runtrimui.sh）
  - 清理/迁移旧的 brick 系统数据（tg3040 -> tg5040）


启动流程
========

1. boot.sh
     └─ 重挂载 rw + 拉满 CPU 2GHz
         └─ 有 MinUI.zip?
                ├─ 否 ─────────────────────────────┐
                └─ 是                              │
                    ├─ 检测机型、关 LED            │
                    ├─ 判断 installing / updating  │
                    ├─ 显示提示图                  │
                    ├─ 解压 → 删 zip → sync        │
                    ├─ 执行新系统 install.sh       │
                    └─ installing? → reboot        │
                                                   ▼
                                         执行 MinUI.pak/launch.sh

2. update.sh
     │
     ├─ 修补 runtrimui.sh
     │  新文件在 .system/tg5040/dat/
     │  旧文件 /usr/trimui/bin/ 若无 "exec" → 覆盖
     │
     ├─ 旧 .system/tg3040 存在?
     │   ├─ 否 → 跳过
     │   └─ 是 → 删除 .system/tg3040
     │          └─ 旧 .userdata/tg3040 存在?
     │              ├─ 否 → 跳过
     │              └─ 是 → 遍历子目录 + *.cfg
     │                      复制到 .userdata/tg5040/ 并加 -brick 后缀
     │                      删除 .userdata/tg3040/
     │                      删除 .tmp_update/tg3040.sh
     │                      删除 .tmp_update/tg3040/
     │                      reboot + 无限 sleep 等待重启
     │
     └─ 结束（无重启时返回引导脚本继续 MinUI.pak/launch.sh）
