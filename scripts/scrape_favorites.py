import asyncio
import argparse
import re
from pathlib import Path
from typing import Optional, Dict, Any, List

import aiohttp
import pandas as pd


DOUYIN_PATTERNS = [
    re.compile(r"\"collect_count\"\s*:\s*(\d+)", re.IGNORECASE),
    re.compile(r"\"collectCount\"\s*:\s*(\d+)", re.IGNORECASE),
    re.compile(r"\"favoriteCount\"\s*:\s*(\d+)", re.IGNORECASE),
]

KUAISHOU_PATTERNS = [
    re.compile(r"\"collects\"\s*:\s*(\d+)", re.IGNORECASE),
    re.compile(r"\"collectCount\"\s*:\s*(\d+)", re.IGNORECASE),
    re.compile(r"\"favoriteCount\"\s*:\s*(\d+)", re.IGNORECASE),
]


def detect_platform(url: str) -> str:
    url_lower = url.lower()
    if "douyin.com" in url_lower:
        return "douyin"
    if "kuaishou.com" in url_lower or "gifshow.com" in url_lower:
        return "kuaishou"
    return "unknown"


def parse_count(html: str, platform: str) -> Optional[int]:
    patterns = DOUYIN_PATTERNS if platform == "douyin" else KUAISHOU_PATTERNS
    for pat in patterns:
        m = pat.search(html)
        if m:
            try:
                return int(m.group(1))
            except ValueError:
                continue
    return None


async def fetch(session: aiohttp.ClientSession, url: str, platform: str, timeout: int) -> str:
    headers = {
        "User-Agent": (
            "Mozilla/5.0 (Windows NT 10.0; Win64; x64) "
            "AppleWebKit/537.36 (KHTML, like Gecko) "
            "Chrome/119.0.0.0 Safari/537.36"
        ),
        "Accept-Language": "zh-CN,zh;q=0.9",
    }

    # Optional: user can set platform-specific cookies via env for authenticated requests
    # This may help if the page requires login to reveal collect counts
    import os

    cookie_env = "DY_COOKIE" if platform == "douyin" else "KS_COOKIE"
    cookie_val = os.environ.get(cookie_env)
    if cookie_val:
        headers["Cookie"] = cookie_val

    async with session.get(url, headers=headers, timeout=timeout, allow_redirects=True) as resp:
        resp.raise_for_status()
        return await resp.text(errors="ignore")


async def process_one(
    sem: asyncio.Semaphore, session: aiohttp.ClientSession, url: str, timeout: int
) -> Dict[str, Any]:
    platform = detect_platform(url)
    result: Dict[str, Any] = {
        "url": url,
        "platform": platform,
        "favorite_count": None,
        "status": "pending",
        "error": None,
    }

    if platform == "unknown":
        result["status"] = "unsupported"
        result["error"] = "未知平台"
        return result

    async with sem:
        try:
            html = await fetch(session, url, platform, timeout)
            count = parse_count(html, platform)
            if count is not None:
                result["favorite_count"] = count
                result["status"] = "ok"
            else:
                result["status"] = "not_found"
                result["error"] = "未找到收藏量字段"
        except Exception as e:  # noqa: BLE001
            result["status"] = "error"
            result["error"] = str(e)
    return result


async def run(urls: List[str], concurrency: int, timeout: int) -> List[Dict[str, Any]]:
    sem = asyncio.Semaphore(concurrency)
    connector = aiohttp.TCPConnector(limit=concurrency)
    async with aiohttp.ClientSession(connector=connector) as session:
        tasks = [process_one(sem, session, url, timeout) for url in urls]
        return await asyncio.gather(*tasks)


def read_urls(path: Path) -> List[str]:
    content = path.read_text(encoding="utf-8")
    # split by newline, strip whitespace, ignore empty lines
    urls = [line.strip() for line in content.splitlines() if line.strip()]
    return urls


def save_excel(rows: List[Dict[str, Any]], output: Path) -> None:
    df = pd.DataFrame(rows)
    df.to_excel(output, index=False)


def main():
    parser = argparse.ArgumentParser(
        description="批量抓取抖音/快手视频收藏量，输出Excel"
    )
    parser.add_argument("--input", "-i", type=Path, required=True, help="包含视频链接的文本文件，每行一个")
    parser.add_argument(
        "--output",
        "-o",
        type=Path,
        default=Path("favorites.xlsx"),
        help="输出的Excel文件路径",
    )
    parser.add_argument(
        "--concurrency", "-c", type=int, default=8, help="并发请求数（建议 5-10）"
    )
    parser.add_argument(
        "--timeout", type=int, default=20, help="单个请求超时时间（秒）"
    )

    args = parser.parse_args()

    urls = read_urls(args.input)
    if not urls:
        print("输入文件为空，未发现链接")
        return

    print(f"即将处理 {len(urls)} 条链接，平台自动判别，输出文件: {args.output}")
    results = asyncio.run(run(urls, concurrency=args.concurrency, timeout=args.timeout))

    save_excel(results, args.output)
    print("完成。状态统计：")
    from collections import Counter

    status_counts = Counter(r["status"] for r in results)
    for k, v in status_counts.items():
        print(f"  {k}: {v}")


if __name__ == "__main__":
    main()
