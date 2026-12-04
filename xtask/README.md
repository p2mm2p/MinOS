<div align="center">
  <h1>Xtask 编译打包工具</h1>
</div>

## 功能

1. setup:   新建编译发布目录 build/ & releases/
2. special: 目录重命名 .tmp_update
3. build:   编译通用二进制，复制到 build/
4. system:  编译平台二进制，复制到 build/
5. cores:   打通用补丁 & 专用补丁，编译核心，复制核心到 build/
6. package: 版本信息 & 打包
7. clean:   删除 build/
