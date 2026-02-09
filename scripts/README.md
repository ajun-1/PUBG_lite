# 视频收藏量批量抓取脚本

用途：读取包含抖音/快手视频链接的文本文件，抓取每条视频的收藏量（若能解析），输出为 Excel。

## 环境准备
- Python 3.9+
- 安装依赖（在本目录）：

```powershell
python -m pip install -r requirements.txt
```

## 使用方法
1. 准备一个文本文件，例如 `input.txt`，每行一个视频链接，支持抖音、快手混合。
2. 可选：如页面需登录才能看到收藏量，可设置环境变量提供已登录账号的 Cookie：
   - 抖音：`$env:DY_COOKIE = "paste-your-cookie"`
   - 快手：`$env:KS_COOKIE = "paste-your-cookie"`
3. 运行脚本（在本目录）：

```powershell
python scrape_favorites.py --input input.txt --output favorites.xlsx --concurrency 8 --timeout 20
```

参数说明：
- `--input/-i`：输入链接文件路径（必填）
- `--output/-o`：输出 Excel 文件路径，默认 `favorites.xlsx`
- `--concurrency/-c`：并发请求数，默认 8，建议 5-10 以降低被风控风险
- `--timeout`：单请求超时（秒），默认 20

## 输出
生成的 Excel 包含列：
- `url`：视频链接
- `platform`：平台（douyin/kuaishou/unknown）
- `favorite_count`：解析到的收藏量，未解析到则为空
- `status`：ok / not_found / error / unsupported
- `error`：失败或未找到时的原因

## 注意事项
- 请确保遵守平台的服务条款与当地法律法规，避免高频或未授权抓取。
- 页面结构可能变动，若解析不到收藏量，可调整正则或改为使用官方数据接口（如有）。
- 建议合理控制并发与请求频率，必要时加入代理或重试策略。
