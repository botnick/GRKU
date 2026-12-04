# GRKU

仅适用于 RICOH GR III 和 GR III HDF 固件 2.10。

GRKU 是实验性软件，不提供任何担保。如果 GRKU 出错，相机可能在启动时停止响应。请在安装前阅读[恢复指南](https://grku.app/en/recovery/)。安装 GRKU 即表示你接受[使用条款](https://grku.app/terms/)。

## 安装

在电脑上的 Chrome 或 Edge 中，[grku.app](https://grku.app/) 可以通过读卡器把 GRKU 写入存储卡。它可以代替第 2 步。

1. 关闭相机。
2. 把 `SD_ROOT` 中的内容（不是这个文件夹本身）复制到存储卡根目录。复制后，存储卡根目录中应有 `SCRIPT` 文件夹。
3. 插入存储卡。仅在这台相机上首次使用时：按住 MENU 按钮开机，等待相机自动关机。如果这台相机之前运行过 GRKU 或 GRKit，SD 脚本功能已经打开：跳过此步骤，如果按住 MENU 没有任何反应也不必担心。
4. 正常开机。

![SD_ROOT → SD CARD: SCRIPT, DEVELOP.MOD, 00078350.588](images/card.png)

第 3 步会打开相机的 SD 脚本功能：相机显示 Mode Set Command 和 Complete，然后自动关机。如果 SD 脚本功能已经打开，跳过第 3 步。

![Mode Set Command 画面显示 Script - Enable 和 Complete。](images/camera-menu.png)

![ADJ → GRKU](images/camera-adj.png)

安装后，可以从存储卡根目录删除 `00078350.588` 和 `DEVELOP.MOD`。

## 使用

开机数秒后，拍摄屏幕顶部会显示 **GRKU**：这表示 GRKU 已加载完成。安装或更新后的首次启动需要更长时间，通常为 15 到 20 秒，最长约 1 分钟：在显示 **GRKU** 之前，请勿关闭相机电源。在 GRKU 加载完成前拍摄的照片不会带有 GRKU 效果。在拍摄模式下，按下 ADJ 拨杆并选择第六项：GRKU。

![GRKU 页面列出了各个模块并显示当前效果。](images/grku-root.jpg)

照片：[MIKI Yoshihito](https://www.flickr.com/photos/mujitra/53311001084/)，[CC BY 2.0](https://creativecommons.org/licenses/by/2.0/)。

- **Film Look:** 高亮选中某种效果即可在实时取景中预览，按下 OK 保存该设置。按下 Fn 可调整该效果。它不会改变相机的 Image Control 设置。
- **Framing:** XPan、2.35:1、16:9 以及其他比例。它会裁切 JPEG 照片，而 DNG 文件保持 3:2。按下 Fn 可将画框仅用于取景构图，或设置遮罩。
- **Guides:** 仅在屏幕上显示辅助线，不会出现在照片中。
- **Date Imprint:** 在照片右下角进行日期打印。按下 Fn 可选择日期样式与字体。
- **Glow:** Bloom 与 Halation，仅适用于 JPEG 照片，在实时取景中无法预览。
- **Light Leak:** 暗角、灰尘、漏光与划痕，仅适用于 JPEG 照片，在实时取景中无法预览。按下 Fn 可分别设置各项强度。
- **Diffusion:** 黑柔滤镜（Black Pro-Mist）的光晕柔化效果，仅适用于 JPEG 照片，在实时取景中无法预览。按下 Fn 可添加 Black Mist（暗部薄雾效果）或 Streak（变形镜头的水平拉丝眩光）。
- **Grain:** 照片上的胶片颗粒。按下 Fn 可选择颗粒大小。
- **Border:** 为照片添加白色或黑色边框，宽度为照片宽度的 3% 或 6%，仅适用于 JPEG 照片。

所有设置也可以在 MENU 中 Customize 选项卡（C）末尾的 **GRKU** 部分找到。每个模块对应一行。可以在此处开启或关闭模块，在 **Options** 中勾选 ADJ 显示的效果、比例或样式，在 **Order** 中按您的喜好调整顺序，并在 **ADJ Order** 中设置各模块的显示顺序。关机后，GRKU 会保留您的设置。

每一项功能与设置的图文详解，均可在 GRKU 用户手册中查阅：https://grku.app/en/docs/

## 更新

在电脑上的 Chrome 或 Edge 中打开 [grku.app](https://grku.app/)，可以通过读卡器直接更新存储卡，代替第 2、3 步。

1. 关闭相机。
2. 从存储卡删除 `SCRIPT` 文件夹。
3. 把新安装包 `SD_ROOT` 中的 `SCRIPT` 文件夹复制到存储卡根目录。
4. 正常开机，不需要按住 MENU。

GRKU 把你的设置和效果保存在 `GRKU` 文件夹中，所以更新后仍在。

## 故障排除

### 按住 MENU 开机时，相机开始更新固件

存储卡根目录中有固件文件。关闭相机，删除根目录中所有 `.bin` 文件，然后重新执行安装第 3 步。

### 相机没有显示 Mode Set Command

- 先按住 MENU 按钮，再开机。
- 把 `SD_ROOT` 中的内容复制到存储卡根目录，不要复制到 `DCIM` 或其他文件夹中。

### ADJ 中没有 GRKU

1. 开机后等待几秒，直到拍摄画面顶部显示 **GRKU**。
2. 确认存储卡根目录中有 `SCRIPT` 文件夹。
3. 如果存储卡中有 `SCRIPT/GRKU/INSTALL.ERR`，打开相机菜单，确认安装包与相机的固件版本对应。如果版本对应，请提交[设备报告](mailto:support@grku.app)，并附上 `INSTALL.ERR`、`GRKU/REPORT.TXT` 和 `GRKU/BOOT.TXT`（如果存储卡中有）。
4. GRKU 只能在 Ricoh 官方固件上运行。

### 格式化存储卡后 GRKU 不工作

格式化会删除 GRKU 和它的设置。格式化之前，把 `GRKU` 文件夹复制到电脑。格式化之后，重新复制 `SD_ROOT` 中的内容，再把 `GRKU` 文件夹复制回存储卡根目录。

## 移除 GRKU

在电脑上的 Chrome 或 Edge 中打开 [grku.app](https://grku.app/)，可以通过读卡器直接移除存储卡中的 GRKU，并可同时关闭 SD 脚本功能。

关闭相机，然后从存储卡删除 `SCRIPT` 和 `GRKU` 文件夹。

SD 脚本功能会保持打开。要关闭它：

1. 在 https://grku.app 下载你的相机对应的关闭 SD 脚本的文件。
2. 把 `SD_ROOT` 中的内容复制到存储卡根目录。
3. 插入存储卡。按住 MENU 按钮开机。等待相机自动关机。
4. 从存储卡根目录删除 `00078350.588` 和 `DEVELOP.MOD`。

如果相机在启动时停止响应，请参阅[恢复指南](https://grku.app/en/recovery/)。

GRKU 与 Ricoh 无关。

Photo in the camera screens: Mobnoboka, CC BY-SA 4.0.
