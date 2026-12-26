---
title: Linux 常用运维命令与环境配置速查
date: 2026-12-26
tags: [Linux, Docker, Conda, WSL, 运维]
description: 汇总日常 Linux 运维与环境配置高频操作：输出重定向、tar/unzip 解压、Tmux 录屏、conda-pack 离线迁移、Docker 基础与 Compose、WSL 磁盘迁移、PyTorch 环境打包及 GitHub 镜像加速。
cover_color: sand
cover_quote: 重定向、tar/tmux、conda-pack 离线迁移、Docker、WSL 转移与 GitHub 镜像加速，一份常用的 Linux 运维速查手册。
draft: false
---

## 输出重定向

重定向用于将终端命令的输出保存到目标文件（输出不再显示在终端中）：

| 命令 | 说明 |
| :--- | :--- |
| `>` | 覆盖写入目标文件（类似文件操作 `w` 模式） |
| `>>` | 追加写入到目标文件末尾（类似文件操作 `a` 模式） |

## 解压缩操作

### 使用 `tar` 解压 `.tar.gz`

```shell
tar -xzvf origin.tar.gz -C /path/to/target/
```

参数说明：

- `-x`：解压（extract）
- `-z`：使用 gzip 算法处理 `.gz`
- `-v`：显示详细过程（verbose）
- `-f`：指定压缩文件路径（必须放在最后）

> 注意：`-C` 指定的目标目录必须提前存在；省略 `-C` 则解压到当前目录。

### 使用 `unzip` 解压 `.zip`

```shell
# 解压到当前目录
unzip filename.zip

# 解压到指定目录
unzip filename.zip -d /path/to/directory
```

## Tmux 导出与录制终端历史

### 导出当前 pane 历史输出

```shell
tmux capture-pane -p -S -10000 > tmux_output.txt
```

- `-p`：打印到标准输出
- `-S -10000`：向前追溯 10000 行

### 使用 `script` 录制完整会话

```shell
# 开始录制
script -f ~/tmux_full_session.log

# 结束录制
exit
```

### 使用 `pipe-pane` 实时记录

```shell
# 开始记录
tmux pipe-pane -o 'cat >> ~/clean_output.log'

# 停止记录
tmux pipe-pane
```

## Conda 环境打包与离线迁移（`conda-pack`）

1. 在 `base` 环境安装 `conda-pack` 并打包目标环境：

```shell
conda install -c conda-forge conda-pack
conda-pack -n uni-conda -o uni-conda.tar.gz
```

2. 在目标机器解压并激活，**首次进入后务必执行 `conda-unpack` 修复绝对路径**：

```shell
mkdir -p ~/conda-packs/uni-conda
tar -xzvf uni-conda.tar.gz -C ~/conda-packs/uni-conda
source ~/conda-packs/uni-conda/bin/activate
conda-unpack
```

### 补充：修复激活后无法使用基础 bash 命令

如果 `conda-unpack` 后在新环境中找不到 `clear` 等系统命令，可在环境激活钩子中补回系统 `PATH`：

```shell
cd ~/conda-packs/env_name/etc/conda/activate.d/
vim env_vars.sh
```

写入：

```shell
#!/bin/sh
export PATH=$PATH:/bin:/usr/bin:/usr/local/bin
```

## Linux Docker 基础与进阶

Docker 通过容器化技术为应用提供独立运行环境，多个容器共享宿主机内核，比传统虚拟机更轻量、启动更快。核心概念：

- **镜像（Image）**：容器的只读模板，类似软件安装包；
- **容器（Container）**：镜像的运行实例；
- **仓库（Registry）**：存放与分发镜像的地方，官方仓库为 [Docker Hub](https://hub.docker.com/)。

### 安装 Docker

可直接使用官方安装脚本（[get.docker.com](https://get.docker.com/)）：

```shell
# 1. 下载脚本
curl -fsSL https://get.docker.com -o install-docker.sh

# 2. 可选：查看脚本或 dry-run 校验
cat install-docker.sh
sh install-docker.sh --dry-run

# 3. 执行安装
sudo sh install-docker.sh
```

### 镜像与容器基本命令

- **拉取镜像**：`docker pull docker.io/library/nginx:latest`
  - `docker.io` 为官方仓库地址，`library` 为官方命名空间，`:latest` 为默认标签，三者均可省略，简写为 `docker pull nginx`。
  - 指定架构：`docker pull --platform=linux/arm64 nginx`（适用于 ARM 开发板等场景）。
- **查看 / 删除镜像**：`docker images` / `docker rmi <镜像名或ID>`
- **运行容器**：`docker run -d -p 80:80 nginx`
  - `-d`：后台运行（detached）
  - `-p 主机端口:容器端口`：端口映射
  - 如果本地没有镜像，`docker run` 会自动拉取再启动。
- **查看容器**：`docker ps`（运行中）、`docker ps -a`（全部容器）
- **启停与删除**：`docker start / stop <ID或名称>`、`docker rm <ID>`（运行中需加 `-f`）
- **查看配置与日志**：`docker inspect <ID>`、`docker logs -f <ID>`
- **进入容器调试**：`docker exec -it <ID> /bin/sh`

### 挂载卷与常用 `docker run` 参数

- **绑定挂载**：`docker run -v 宿主机目录:容器内目录 nginx`（宿主机目录会覆盖容器内原目录）
- **命名卷**：

```shell
docker volume create nginx_html
docker run -v nginx_html:/usr/share/nginx/html nginx
docker volume inspect nginx_html
docker volume list
docker volume rm nginx_html
docker volume prune -a
```

- **其他高频参数**：
  - `-e KEY=VAL`：传递环境变量
  - `--name <名称>`：指定全局唯一的容器名称
  - `-it`：交互式终端
  - `--rm`：容器停止后自动删除
  - `--restart always` / `--restart unless-stopped`：自动重启策略

### 技术原理简述

Docker 依赖 Linux 两项内核能力：

- **Cgroups**：限制与隔离进程的 CPU、内存、网络带宽等资源上限；
- **Namespaces**：隔离进程的 PID、网络、文件系统等视图，使容器内部看起来像独立的 Linux 系统。

### Dockerfile 与 Docker Compose

典型 Dockerfile 结构：

```dockerfile
FROM python:3.10
WORKDIR /app
COPY . .
RUN pip install -r requirements.txt
EXPOSE 8000
CMD ["python3", "main.py"]
```

构建镜像：`docker build -t image_name:version .`（`EXPOSE` 仅作声明，实际端口映射以 `-p` 为准；`ENTRYPOINT` 优先级高于 `CMD`）。

对于前端 + 后端 + 数据库等多服务应用，使用 **Docker Compose** 通过 `docker-compose.yml` 统一编排：每个 `services` 条目对应一个容器，通过 `image`、`environment`、`volumes`、`ports` 与 `depends_on` 管理配置和启动顺序，同一份 Compose 内的容器默认处于同一个子网中。

## Windows WSL 迁移到其他磁盘

核心思路：**先导出为 tar 包，注销原发行版，再导入到目标磁盘**。

### 1. 查看与安装发行版

```powershell
wsl --list --online
wsl --install Debian
```

### 2. 关闭并导出

```powershell
wsl --list --verbose
wsl --shutdown
wsl --export Debian D:\WSL\Debian.tar
```

### 3. 注销旧发行版并导入新路径

```powershell
wsl --unregister Debian
wsl --import Debian D:\WSL\Debian D:\WSL\Debian.tar
```

### 4. 恢复默认登录用户

新导入的 WSL 默认以 `root` 登录，需要重新指定默认用户：

```powershell
Debian.exe config --default-user <用户名>
```

## PyTorch + CUDA 12.1 深度学习环境打包与迁移

环境验证脚本：

```python
import torch

print(f"PyTorch version: {torch.__version__}")
cuda_available = torch.cuda.is_available()
print(f"CUDA Available: {cuda_available}")

if cuda_available:
    print(f"CUDA Version: {torch.version.cuda}")
    print(f"GPU Name: {torch.cuda.get_device_name(0)}")
    print(f"Current Device Index: {torch.cuda.current_device()}")
    print(f"Device Capability: {torch.cuda.get_device_capability(0)}")
```

### 本地构建可打包环境（`env4090_cu121`）

> 注意：涉及 C++ 扩展且强依赖系统 glibc 版本的包（如 `fast-slic`、`pydensecrf`），不要在本地提前安装，等迁移到目标服务器后再编译安装。

```shell
# 1. 创建环境并安装 PyTorch (CUDA 12.1)
conda create -n env4090_cu121 python=3.10 -y
conda activate env4090_cu121
conda install pytorch=2.5.1 torchvision torchaudio pytorch-cuda=12.1 -c pytorch -c nvidia -y

# 2. 安装科学计算栈
conda install -c conda-forge -y numpy pandas scikit-learn scikit-image matplotlib tensorboard

# 3. 安装纯 Python 包与 headless OpenCV
pip install timm einops gdown loguru opencv-python-headless

# 4. 安装适配 cp310 + cu121 的 torch-scatter（加 --no-deps 避免改动 conda 中的 torch）
pip install torch_scatter-2.1.2+pt25cu121-cp310-cp310-linux_x86_64.whl --no-deps
```

### 打包、迁移与服务器补装

```shell
# 本地打包
conda-pack -n env4090_cu121 -o env4090_cu121.tar.gz

# 服务器解压并修复路径
mkdir -p ~/env4090_cu121 && tar -xzf env4090_cu121.tar.gz -C ~/env4090_cu121
source ~/env4090_cu121/bin/activate
conda-unpack

# 服务器安装编译工具并补装 C++ 扩展
sudo apt-get update && sudo apt-get install -y build-essential
pip install --no-binary fast-slic fast-slic
pip install --no-binary pydensecrf pydensecrf
```

### 常见报错处理

1. **`GLIBCXX_3.4.32 not found`**：Conda 环境内 `libstdc++` 版本过低，升级即可：

```shell
conda install -c conda-forge libstdcxx-ng
```

2. **`GLIBC_2.38 not found`（`fast_slic` 预编译包不兼容）**：卸载后强制源码编译：

```shell
pip uninstall fast-slic -y
pip install --no-binary :all: fast-slic
```

## 使用镜像站加速克隆 GitHub 仓库

> 支持克隆公开与私有仓库（仅限 `clone`，不支持 `push`）。

```shell
# 克隆公开仓库（将完整 https:// URL 拼接在镜像域名后）
git clone https://ghfast.top/https://github.com/gohugoio/hugo

# 克隆私有仓库（需使用 Personal Access Token）
git clone https://user:your_token@ghfast.top/https://github.com/your_name/your_private_repo
```

## 创建新用户并授予 sudo 权限

```shell
sudo adduser <用户名>
sudo usermod -aG sudo <用户名>
```
